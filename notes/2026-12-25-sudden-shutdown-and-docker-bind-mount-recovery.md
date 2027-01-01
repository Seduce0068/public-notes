---
type: Note
title: "突然断の USB 連鎖切断シグナルと移行後 Docker/バックアップ復旧パターン"
description: "OS 痕跡のない突然断を複数コントローラ間の USB 連鎖切断から切り分ける手順と、ワークスペース移行後に再起動で顕在化する Docker バインドマウント・バックアップ欠落の復旧・予防策を整理する。"
tags:
  - linux
  - troubleshooting
  - docker
  - backup
  - power-supply
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-25T21:36:47+09:00"
status: "draft"
---

## 突然断（異常断）の切り分けパターン

### 異常断と OS クラッシュの識別

- 前回ブート末尾（`journalctl -b -1 -n 100`）にシャットダウン処理の記録がなく途切れ、今回ブートの
  `systemd-fsck` で `Dirty bit is set` や journal recovery が記録されている場合は異常断と判断する。
- `/sys/fs/pstore/` が空で、カーネルログに Panic・Oops・MCE・Thermal Throttling・NVMe I/O error が
  見当たらず温度センサーも正常範囲なら、OS クラッシュではなく OS 外の給電・ハードウェア要因を疑う。

### 複数コントローラ間の USB 連鎖切断シグナル

- 単なる外部の完全瞬断ではログは即座に途切れるが、電源断の直前 1〜2 分に
  **異なる USB コントローラ配下のポートが立て続けに切断** され、特に無線 LAN ドングル等で
  `status: -71`（`-EPROTO`）が多発する場合は、次の要因を優先的に疑う。
  1. PSU（電源ユニット）または 5V/12V レールの電圧低下・保護動作
  2. 電源タップ・AC コンセント側の接触不良や電圧降下
  3. バスパワー／セルフパワー USB 機器・ハブの過電流やマザーボード給電系異常
- 再現を切り分ける際は、電源タップの差し替え（または壁コンセント直挿し）と、問題が出た USB 機器の
  接続ポート変更（USB 2.0 → 3.0 等）で経過観察し、再発する場合は PSU・給電系の点検へ進む。

## ワークスペース移行後に再起動で顕在化する障害

### Docker バインドマウントの旧パス参照と `Exited (127)`

- リポジトリや作業ディレクトリを移動した後も、稼働中の Docker コンテナは起動時のバインドマウント元
  （`Mounts[].Source`）や `com.docker.compose.project.working_dir` を保持したまま動く。
  そのため移動直後は正常でも、PC 再起動やコンテナ再作成のタイミングで初めて `Exited (127)` が
  顕在化することがある。旧パスへ空ディレクトリを作ってごまかすとデータ喪失に見えるため禁止する。
- 欠損したバインドマウント元が `create_host_path` 無効（既定）のままだと、Docker が再起動時に
  `root:root` 所有の空ディレクトリを自動作成する。単一ファイルマウントでは
  `read /etc/oauth2-proxy/allowed-users.txt: is a directory` のように許可リストが空扱いとなり、
  HTTP `403 Forbidden` を引き起こす。
- **復旧時の落とし穴**: ホスト側の空ディレクトリを消して実ファイルへ置換しても、**`docker restart` では
  コンテナ内のディレクトリ属性のマウント先が残る** ため `not a directory` で起動失敗する。
  実ファイルへ置換（読取権限を確認）したうえで、必ず `docker compose up -d --force-recreate` で再作成する。
- リバースプロキシ（例: Cloudflare Tunnel）が前段にある環境では、バックエンドコンテナが 1 つ落ちるだけで
  オリジンへの接続が `connection refused` になり、外部から `502` として観測される。

### Compose 定義と実稼働イメージの乖離・`read_only: true` のキャッシュ領域

- 退避済み旧コンテナの DB を復元して `compose.yaml`（例: `v2.19.3` 固定）で起動した際、実稼働していた
  イメージ（例: `v3.1.0`）よりバージョンが古いと `Dirty database version` でクラッシュループになる。
- また、実稼働バージョンへ合わせた直後でも `read_only: true` 下では v2→v3 アップグレード処理が
  `mkdir cache/...: read-only file system` で失敗する。実イメージのダイジェストを `docker inspect` で
  確認して定義を一致させ、必要な書き込み先（例: `./cache:/app/cache`）を明示マウントする。

### バックアップスクリプトのサイレント欠落

- リポジトリ移動後に `systemd` ユニットや稼働スクリプトを更新しても、クラウドバックアップ側の収集スクリプトに
  旧パスがハードコードされたまま残ると、エラーが出ないまま特定ファイルだけがスナップショットから脱落する。
- 復旧時にはローカルバックアップ（外付けディスク等）と複数クラウド先（例: Google Drive・R2 等の
  暗号化 `restic`）のタイムスタンプを比較し、最新ファイルを復元すると同時にバックアップ対象パス自体を
  正本へ修正して二重化を維持する。

### 移行後・再起動後・復元時の点検チェックリスト

- 全コンテナの `Mounts[].Source` と `com.docker.compose.project.working_dir` に旧パスが 0 件か
  `docker inspect` で監査する（単一ファイルマウントは `bind: {create_host_path: false}` を推奨）。
- リポジトリ内の Compose 定義と実稼働イメージタグ／マウント構成（例: `read_only: true` コンテナで必要な
  `./cache` 等）がドリフトしていないか確認し、差分は `compose.override.yaml` 等で明示管理する。
- 退避対象の旧コンテナはすぐ `rm` せず `docker rename <name> <name>.old` で残せば、`ENCRYPTION_KEY` 等の
  環境変数を画面出力せずに `docker inspect` から `0600` の `.env` へ復元できる。
- ユーザーへコピペさせる対話シェル向け復旧手順には `set -euo pipefail` を含めない
  （1 コマンドの権限エラー等でシェル全体が閉じるのを防ぐため）。
- 全バックアップジョブ（ローカル・クラウド）の収集対象パスに旧パスが残っていないか検索し、重要 DB や
  `.env`（秘密値は出力しない）・認可リスト（`[ -f ]`）が最新スナップショットに含まれることを確認する。
- 再起動後の自動生成で残った旧パスの `root:root` 空ディレクトリは、中身がファイル 0 件であることを
  確認してから削除する。

## 参照

- `notes/2026-12-25-pc-harness-workspace-unification.md`
