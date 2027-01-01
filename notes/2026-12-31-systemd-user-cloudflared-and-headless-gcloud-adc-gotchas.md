---
type: Note
title: "systemd --user・cloudflared・ヘッドレス gcloud ADC の詰まりポイントと回避策"
description: "systemd --user の PrivateTmp/NoNewPrivileges と sudo・PTY 互換、logrotate の .bak 残骸、cloudflared 停止タイムアウト、およびヘッドレス端末での gcloud ADC 再認証の失敗知見と検証済み回避策。"
tags:
  - systemd
  - cloudflared
  - gcloud
  - oauth2
  - troubleshooting
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-31T16:45:00+09:00"
status: "draft"
---

## 概要

Linux（Kubuntu）上の `systemd --user` 運用、Cloudflare Tunnel（`cloudflared`）のグレースフル停止、
および GUI のないモバイル端末（`ttyd` / `tmux` / SSH）からの Google Cloud ADC 再認証で
実際に踏んだ詰まりポイント・不採用策・検証済み回避策を「事象 → 根本原因 → 回避策」で整理する。
ホスト名・個人メールアドレス・プロジェクト ID・ローカル絶対パス・トークン値は含めない。

## 1. `systemd --user` の `PrivateTmp=yes` で `sudo` が失敗する

- **事象**: `systemd --user` の監査ユニットから `sudo -n /usr/local/sbin/<helper>` を呼ぶと、
  権限自体は正しいのに全項目が失敗（`unavailable`）になった。
- **根本原因**: `systemd --user` で `PrivateTmp=yes` を有効にすると uid 固定のユーザー名前空間が張られ、
  `sudo` バイナリの setuid ビットが正しく認識されなくなる。
- **回避策**: `sudo` を呼び出すユーザーユニットでは `PrivateTmp=yes` を設定しない（コメントアウトで即座に復旧）。
  監査ログでは `sudo` の標準エラーを握りつぶさず記録しておくと切り分けが速い。

### 追記（2026-12-31）: `NoNewPrivileges=yes` と PTY 要件

- **事象**: `NoNewPrivileges=yes` を付けた `systemd --user` ユニット（DSH web など）の配下から
  `sudo` を呼ぶと、`sudo: The "no new privileges" flag is set, which prevents sudo from running as root.`
  で失敗する。同ユニット内では root 所有の `0700` ファイルが `nobody` 所有に見え、読み取れないものがある。
  さらに PTY なしで `sudo` を実行すると、PAM の顔・パスキー承認が成功した後でも
  `sudo: A terminal is required to authenticate` で終了する（Ubuntu 26.04 の sudo 1.9.17p2）。
- **根本原因**: `NoNewPrivileges=yes` は `PrivateTmp=yes` とは独立に setuid 昇格を禁止する。
  `PrivateTmp=yes` は uid 固定のユーザー名前空間を張り、root 所有ファイルの UID を
  オーバーフロー UID（`nobody`）に見せる。sudo 1.9.17p2 は PAM 認証でも対話端末を要求する。
- **回避策**: 権限作業はユニットのサンドボックス内で直接行わず、通常の対話端末、または
  `systemd-run --user --wait --pipe --collect --quiet <unit> /usr/bin/script -q -e -c 'sudo ...' /dev/null`
  のようなサービス外の一時ユニットで実行する（`NoNewPrivs=0` の通常文脈になる）。root 昇格の可否は
  sudo の PAM 承認のまま。一時ユニットの `/tmp` はサンドボックスの隔離 `/tmp` と別のため、
  実行スクリプトは `$HOME` 配下へ置く。
- **承認 URL の取得**: 承認 URL/コードは `journalctl -t pocketid-sudo` に記録される。
  `/run/pocketid-sudo/latest` は実測で親ディレクトリが `0700 root:koppe` のため非 root から読めない。
- **恒久対策と残課題**: `sudo` を呼ぶユーザーユニットでは `NoNewPrivileges=yes` と `PrivateTmp=yes` を
  付けない（再起動は他ジョブのドレイン確認後に行う）。`passkey-gateway/scripts/agent-sudo.sh` は
  `script(1)` で PTY を割り当てるが、現状の `/run` 権限では URL を取得できない。

## 2. `/etc/logrotate.d/` の `.bak-*` ファイルで `logrotate.service` が失敗する

- **事象**: 定期実行される `logrotate.service` が失敗状態になっていた。
- **根本原因**: 設定編集時に同じディレクトリへ残した `/etc/logrotate.d/rsyslog.bak-YYYYMMDD` を
  `logrotate` が通常の設定ファイルとして読み込み、重複エントリエラーを起こしていた。
- **回避策**: `/etc/logrotate.d/` 配下にバックアップファイルを置かず、別の退避ディレクトリへ移動する。

## 3. `cloudflared` の `grace-period: 10s` が効かず 60 秒ハングする

- **事象**: `systemctl --user restart cloudflared.service` 時に `SIGTERM` 後 60 秒ハングして
  `stop-sigterm timeout` → `SIGKILL` となり、誤検知の `OnFailure` アラートが発火し続けた。
- **試して効かなかった策**:
  - `config.yml` への `grace-period: 10s` 追加: 起動ログ上は設定に読み込まれていたが、
    実際の停止は 60 秒ハングしたままで改善しなかった。
  - `edge-ip-version: "4"` での IPv4 固定: 既定（IPv6）では 10/10 回 `HTTP 302`（`0.28〜1.12s`、タイムアウト 0）だったのに対し、
    IPv4 固定では 5 回中 1 回 `10s` タイムアウトが発生したため IPv6 既定を維持した。
- **検証済み回避策**: `systemd` drop-in（`30-clean-stop.conf`）で `ExecStop` による 10 秒ドレインと残存時 `SIGKILL`、
  および `SuccessExitStatus=SIGTERM SIGKILL` を明示する。

```ini
[Service]
ExecStop=/bin/sh -c 'kill -TERM "$MAINPID" 2>/dev/null || exit 0; for i in $(seq 1 10); do kill -0 "$MAINPID" 2>/dev/null || exit 0; sleep 1; done; kill -KILL "$MAINPID" 2>/dev/null || true'
SuccessExitStatus=SIGTERM SIGKILL
TimeoutStopSec=30s
```

導入後は再起動所要時間が約 `11.9s` に短縮され、`Result=timeout` と `OnFailure` 誤発火がともに 0 件となった。

## 4. ヘッドレス端末（`ttyd` / SSH）での `gcloud` ADC 再認証の 3 段の罠

Google の機密スコープ（例: `https://www.googleapis.com/auth/notebook`）を含む ADC トークンを、
PC の画面がない状態（スマホブラウザ＋Web ターミナル）で再発行する際に 3 つのエラーに連続して遭遇した。

| 段階 | 事象 | 根本原因 | 回避策 |
| :--- | :--- | :--- | :--- |
| 1 | `ACCESS_TOKEN_SCOPE_INSUFFICIENT` | `--scopes` 未指定でログインした | 必要なスコープをカンマ区切りで明示指定する |
| 2 | 「このアプリはブロックされます」 | 既定の `gcloud` OAuth クライアントでは対象スコープが許可されない | 自前のデスクトップ型 `--client-id-file` を指定する |
| 3 | `400 invalid_request: Missing required parameter: redirect_uri` | `DISPLAY` 不在端末で `gcloud` が OOB フローへフォールバックした | `DISPLAY=:0 BROWSER=echo` を付け `localhost` 待機を起動する |

### スマホ単体（1 画面）で完結する検証済み手順

1. ローカルコールバックサーバーをバックグラウンド起動し、認可 URL をログ経由で表示する。

   ```bash
   DISPLAY=:0 BROWSER=echo gcloud auth application-default login \
     --client-id-file="$HOME/.config/<api>/client_secret.json" \
     --scopes="https://www.googleapis.com/auth/cloud-platform,https://www.googleapis.com/auth/<scope>" \
     > /tmp/gcloud-adc.log 2>&1 &
   sleep 3 && cat /tmp/gcloud-adc.log
   ```

2. 出力された `https://accounts.google.com/o/oauth2/auth?...` をスマホブラウザで開き認可する。
   Data access 未検証の場合は警告画面の「詳細 → アプリ名に移動（安全でないサイト）」から続行する。
3. 認可後に遷移する `http://localhost:<port>/?state=...&code=...` の URL（ブラウザ側は接続エラー表示で正常）をコピーし、
   同じターミナルから `curl` でコールバックを完了させる。

   ```bash
   curl -s '<コピーした http://localhost:... URL>' && rm -f /tmp/gcloud-adc.log
   ```

### 補足: Auth Platform が既に「本番環境」でも `invalid_grant` が出るとき

Google Auth Platform が既に **本番環境（In production）**・**Branding 検証済み**（`1/100` ユーザー枠内の個人利用）であっても、
**Testing 時代に発行された古いリフレッシュトークン** は 7 日で `invalid_grant` になる。
Data access が未検証のままでも個人 1 ユーザー運用であれば動画審査や CASA 審査なしで実用できるため、
本番ステータス確認後に上記の再認証でトークンを作り直せば解決する。

## 5. その他の小さなハマりポイント

- **既存パス移行後の旧スクリプト残存**: 作業ディレクトリを統合した後も、定期実行スクリプト内に旧パスが残っていると
  日次タイマーだけが静かに失敗する。修正後に全スクリプトへ旧パス検索をかけて残存を潰すとよい。
- **NVML バージョン不一致**: パッケージ更新後に再起動していないと `nvidia-cdi-refresh` が
  インストール済みライブラリとロード済みカーネルモジュールの不一致で失敗する。急ぎでなければ次回再起動時に自動解消させる。

## 参照

- [Google Notebook API Authentication](https://developers.google.com/notebook/docs/authentication)
- [2026-12-12 Cloudflare Tunnel 1033 & journalctl フラッド対策](2026-12-12-cloudflare-tunnel-1033-and-journal-flood-runbook.md)
