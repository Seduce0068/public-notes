---
type: Note
title: "Linux 開発機のストレージ圧迫要因調査・安全整理パターンと失敗知見"
description: "syslog 異常膨張・散在する Rust target/・tmpfs 消費・worktree 誤判定などの圧迫要因を安全に解消し再発防止する運用知見を整理する。"
tags:
  - linux
  - storage
  - rsyslog
  - rust
  - git-worktree
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-25T21:35:00+09:00"
status: "draft"
---

## 背景と課題

- 複数の AI コーディングハーネスや Rust / Android / Docker / Flatpak 開発環境を同居させる Linux 開発機では、気づかないうちにルート容量が 85% 超まで圧迫されやすい。
- 本ノートでは、読み取り専用の並列実測（A/B 分類）→ 原因封じ込め → 安全削除 → 再発防止設定の過程で得た汎用パターンと、実測で踏んだ落とし穴を記録する。

## 主要な圧迫要因と構造

| 要因 | 典型パターン | 対処の原則 |
| --- | --- | --- |
| ログ異常膨張 | Electron / Flatpak アプリの netlink 権限エラー連打 + `logrotate` の `maxsize` 未設定 | `rm` 厳禁。フィルタと `maxsize` を入れてから `truncate -s 0` + `HUP` |
| ビルド成果物散在 | 複数リポ・自動 worktree・一時ディレクトリに Rust `target/` や `node_modules/` が数十〜100 GB 規模で残留 | 稼働中ビルド（`cargo` / `rustc`）を除外し、完了後に個別削除または `cargo sweep` |
| `tmpfs`（`/tmp`）消費 | `/tmp` に `CARGO_TARGET_DIR` やレビュー用一時クローンが数十 GB 滞留し、RAM と swap を圧迫 | ルートディスクとは別勘定。再起動は稼働中ジョブを止めるため、24h 超の非稼働項目のみ掃除 |
| アクティブ swapfile | `du -xhd1 /` の既定出力に単体ファイルが出ず見落としやすい（例: 64 GB swapfile） | `find` で確認し、使用中は絶対に削除・truncate しない |
| SDK・モデル・コンテナ重複 | 旧 CUDA / 旧 SDK / 同一 LLM の量子化違い / 未使用 Android system-image | 参照元（シンボリックリンク・AVD 設定・DB）を確認して未参照分だけ整理 |

## 実測で得た失敗知見・落とし穴

### 1. ログファイル膨張時に `rm` すると容量が解放されない

- 事象: `/var/log/syslog` が約 5 時間のエラースパム
  （`address_tracker_linux.cc:460` の `Failed to recv from netlink socket: Permission denied`、
  約 9〜10 MB/s）で 195 GB に膨張した。
- 根本原因: `logrotate` が `weekly` のみで `maxsize` 上限がなく、次回の週次ローテーションまで肥大が止まらなかった。
- 回避策・判断: `rsyslog` drop-in フィルタ（該当メッセージの `stop`）と `logrotate` の `maxsize 200M` を
  先に適用・構文検証（`rsyslogd -N1`）し、その後に `truncate -s 0` と `HUP` で解放する。
  同レート再発時は数時間で空き容量を食い尽くすため、削除より原因封じ込めを優先する。

### 2. `git log --branches --not --remotes` は worktree 単位の未 push 判定に使えない

- 事象: 完了済みに見える旧 worktree 群（88 件）が一斉に「未 push あり」と判定され、整理対象から残置された。
- 根本原因: `--branches` は対象 worktree の `HEAD` ではなく**親リポジトリ全体の全ブランチ**を参照する。親リポに未 push ブランチが 1 本でも残っていると、すべてのクリーンな worktree が非空と判定される。
- 回避策・判断: worktree の棚卸しでは `git -C "$wt" status --porcelain` と各 worktree の `HEAD` のみ（`git -C "$wt" log HEAD --not --remotes`）、さらにホスティング側のマージ済み状態を組み合わせて判定する。

### 3. パッケージ管理 DB が参照するキャッシュを手動削除しない

- 事象: 展開済み SDK のインストーラキャッシュ（`.qik` 約 2.5 GB）が重複に見えたが、削除を見送った。
- 根本原因: 管理 DB（QPM の `packageFile` 等）が該当パスを参照しており、手動削除すると DB 破損を招く恐れがある。
- 回避策・判断: インストーラ・Docker・Flatpak・Snap・CUDA は生ディレクトリ削除を避け、
  公式 CLI（`apt purge`、`sdkmanager`、`docker image prune`、QPM `--cleanup-packages` 等）の
  整理機能に委ねる。

### 4. `/tmp` が `tmpfs` の環境ではディスク空きと RAM 消費を分けて見る

- 事象: `/tmp` に約 30 GB のビルド成果物・一時クローンが滞留していた。
- 根本原因: `tmpfs` 上の `/tmp` を片付けてもルートディスクの空き容量は増えない一方、RAM と swap を直接圧迫する。
- 回避策・判断: `/etc/tmpfiles.d/` で `cargo-target*` 等に保持日数上限（例: `3d`）を設け、`~/.config/user-tmpfiles.d/` で `%C/tmp` にも上限（例: `7d`）を設定して定期回収する。

## 再発防止設定チェックリスト

- `/etc/logrotate.d/rsyslog`: `maxsize 200M` を追加する（バックアップ取得・構文確認必須）。
- `/etc/rsyslog.d/`: 既知の無限エラー出力に対する drop-in `stop` フィルタを置く。
- `/etc/systemd/coredump.conf.d/50-size.conf`: `MaxUse=500M` でコアダンプ肥大を抑える。
- `/etc/tmpfiles.d/99-tmp-cleanup.conf`: `/tmp/cargo-target*` 等に `3d` 上限を設定する。
- `~/.config/user-tmpfiles.d/cache-tmp-cleanup.conf`: `%C/tmp` に `7d` 上限を設定する。
- 定期整理では、互換シンボリックリンク・稼働中プロセス（ビルド・ランナー・コンテナ）を事前確認し除外する。

## まとめ

- 今回の A/B 段階整理により、ルートディスク使用率は **85% → 51%（約 296 GB 回収）**、`/tmp`（`tmpfs`）使用量は **30〜31 GB → 15 GB（約 15〜16 GB RAM 解放）** まで改善した。
- 大規模なクリーンアップは「読み取り専用の全量把握 → 異常ログ封じ込め → 非稼働キャッシュ/成果物の個別削除 → 参照チェック付き SDK/モデル整理 → 上限設定による再発防止」の順で進めると、稼働中サービスを壊さずに安全に回収できる。
