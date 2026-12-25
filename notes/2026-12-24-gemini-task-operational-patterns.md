---
type: Note
title: "Gemini Task の汎用運用パターンとガードレール設計"
description: "Gemini Task におけるモデル役割分離、全体アーキテクチャ、構造化メール/移譲仕様、VM ガードレール、および公開テンプレート実装への導線を整理する。"
tags:
  - gemini-task
  - agent-ops
  - guardrail
  - okf
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-24T15:56:00+09:00"
status: "draft"
---

## 背景と目的

- Gemini Task（クラウド VM とスケジュール実行を備えたエージェント環境）を長期運用する中で得た、汎用的な設計パターン・アーキテクチャ仕様・回避策を整理する。
- 環境固有のホスト名、個人名、特定端末、非公開リポジトリ情報を含めず、他環境へも再利用できる原則と公開テンプレート実装への導線のみをまとめる。

## 全体アーキテクチャとフロー

```mermaid
flowchart LR
  subgraph Gemini["Gemini Task (Cloud)"]
    Orch["ORCH-H-NN (Lightweight Orchestrator)"]
    Esc["ESC-N-NN (Neon Escalation)"]
    Work["WORK-H-NN (General Worker)"]
    Watch["WATCH-H-NN / REV-H-NN (Scheduled)"]
  end

  subgraph VM["Cloud VM Guardrails"]
    GhGuard["gh-guard + pre-push (Rust)"]
    PcCli["pc-cli / remote-mcp"]
  end

  subgraph Host["Local Host Gateway"]
    Bridge["pc-bridge-mcp (Lease + Redact)"]
    Dsh["Headless DSH"]
    Agy["Single-shot agy -p"]
  end

  Mail["Structured Mail Trigger ([DSH-DONE] etc.)"]
  GH["GitHub PR / CI"]
  Sync["public-sync (Daily Sanitized Mirror)"]

  Mail --> Orch
  Orch --> Esc
  Orch --> Work
  Watch --> GH
  Work --> GhGuard
  GhGuard --> GH
  Work --> PcCli
  PcCli --> Bridge
  Bridge --> Dsh
  Bridge --> Agy
  Dsh --> GH
  Agy --> GH
  Dsh --> Mail
  GH --> Sync
```

## モデル役割分離とセッション運用

### 軽量オーケストレータ + 選択的エスカレーション

- Task モードでは軽量モデル（Helium）と上位モデル（Neon）を切り替えて運用し、思考レベルの個別調整は行わない。
- 定常の通知受信・トリアージ・結果集約を上位モデルで回すとクォータ消費が速いため、次の役割分離と命名タグで管理する。

| タグ形式 | モデル | 主な役割 |
| --- | --- | --- |
| `[ORCH-H-NN]` | Helium | 通知トリガー受信、定常トリアージ、結果集約、薄いコンテキスト維持 |
| `[ESC-N-NN]` | Neon | 複雑な設計判断や高リスク・セキュリティ観点のオンデマンド対応 |
| `[WORK-H-NN]` | Helium | ログ調査、CI 確認、定型修正、競合解消、他環境への委譲 |
| `[WATCH-H-NN]` / `[REV-H-NN]` | Helium | 条件ゲート付きの定期観測・永続レビュー |

- クロススレッドのディスパッチは非同期・片方向となるため、結果は委譲先スレッドの最新ターンを読み取って回収する。

### 引き継ぎと Drain-Completion Gate

- 対話・プロジェクト型スレッドは 10〜15 ターンや区切りごとに、OKF `Playbook` 形式の引き継ぎプロンプトを作成して新スレッドへ切り替える。
- 切り替え前に進行中ジョブおよび単発スケジュールを 0 件にする **Drain-Completion Gate** を満たしてから引き継ぐことで、結果の取りこぼしや二重委譲を防ぐ。
- プログラムから新規トップレベルセッションを起動できない永続監視ワーカーは、条件ゲート付きスケジュールと簡潔な差分報告を組み合わせ、自動コンパクションで継続稼働させる。

## 自動実行ターンの非再帰制約

- **事象**: 自動実行ターン（scheduled action）内から単発スケジュール作成ツールを呼ぶと `unknown tool name` となり、ツール再展開を試みても解決しない。
- **根本原因**: 一時的な接続障害ではなく、再帰・無限ループ防止のため自動実行ターンのランタイム側でスケジュール作成ツールが除外される仕様である（同一会話の通常ユーザーターンでは作成成功する）。
- **回避策・判断**:
  - 自動実行プロンプトに「まだ実行中なら次回単発チェックを再予約する」と書かない。
  - 通常ターンから 1 回で登録する単発チェックは、作業規模に応じて余裕のあるリードタイム（軽量 3〜4 分 / 中規模 5〜7 分 / 重量 8〜12 分）にする。
  - 終了時刻が読めない長時間ジョブは、通知駆動（プッシュ優先）または完了時に停止する定期ポーリングで扱う。

## 構造化メール検知と移譲プロトコル仕様

### 構造化メールトリガー（プッシュ優先）

- 外部ジョブや CI の完了検知は、ポーリングではなく自分宛ての構造化件名メール（例: `[DSH-DONE]` / `[CI-DONE]` / `[PC-DONE]`）によるプッシュ通知を一次導線にする。
- プロンプトインジェクションを防ぐため、メール本文中の自由文をコマンドとして解釈・実行せず、次の構造化フィールドのみを抽出して詳細は CLI / API で照会する。

```text
job_id: dsh-<id>
status: completed | failed
exit_code: 0
repo: <owner>/<repo>
pr: <number>
summary: <1-line summary>
```

- 非通知経路のフォールバック単発確認は、1 ジョブにつき最大 1 回（15〜30 分）に絞ってクォータ消費を抑える。

### クロスハーネスレビューと他ハーネス移譲

- **責務分離（自己マージ禁止）**: PR を作成したハーネスは自身で承認・マージせず、CI 全通過後に必ず別ハーネスへクロスハーネスレビュー・マージを委譲する。
- **既定レビュアーのクォータ最適化**: 定常・CI 通過 PR のレビューはクォータ消費の大きい CLI エージェントを既定にせず、軽量ワーカー側で担当する。ローカルビルドや実機検証が必要な場合のみ上位 CLI へエスカレーションする。
- **二重委譲の防止**: 手動実行用のミートプロンプトを提示した後にヘッドレス委譲へ切り替える場合は、すでに手元で着手していないことを確認してから起動する。
- **ワークスペースリース競合**: 複数ジョブが同一作業ディレクトリを同時に触らないようリース制御を設け、競合エラー（`conflict`）時は上書きや強行をせず先行ジョブの完了を待つ。

```bash
# ライブクォータ確認（時間経過だけで回復と判断しない）
pc-cli call pc.quota_status '{}'

# 実行中ジョブの状態確認
pc-cli call pc.dsh_run_status '{"job_id":"dsh-<id>"}'

# 必要時のみ単発レビュー委譲（リース競合時は conflict が返る）
pc-cli call pc.agy_run_start '{"model":"gemini-4-neon-medium","cwd":"<allowed-repo-dir>","timeout_secs":900,"prompt":"..."}'
```

## クラウド VM 運用とガードレール

### Git / GitHub ガードレール

- **二段構えの防御**: クラウド VM 内にゼロ依存の Rust ガード（`gh-guard` / `pre-push`）を一次ガードレールとして配置しつつ、リポジトリ CI とシークレットスキャンをバイパス不可の最終防衛線にする。
- **`gh` CLI ラッパー**: PR 作成時の `Author-Harness:` マーカー欠落をブロックし、自身と同一ハーネス宣言の PR に対する自己マージを禁止する。
- **`pre-push` フックと作業ディレクトリ移動**:
  - VM 側のシェル初期化スクリプトが起動時に作業ディレクトリへ移動する場合、相対パスの `core.hooksPath`（`.githooks`）ではフックが見つからず失敗する（exit 127）。
  - `core.hooksPath` は絶対パスで設定するか、明示的な作業ディレクトリ維持用の環境変数（例: `REMY_SHELL_EXPLICIT_CWD=1`）を付けて `git push` する。

```bash
# 公開テンプレート（agents-template）からの導入例
mkdir -p "$HOME/.cargo/bin" "$HOME/.githooks"
rustc --edition 2024 -O harness/gemini-vm/gh-guard.rs -o "$HOME/.cargo/bin/gh"
rustc --edition 2024 -O harness/gemini-vm/pre-push.rs -o "$HOME/.githooks/pre-push"
chmod 0755 "$HOME/.cargo/bin/gh" "$HOME/.githooks/pre-push"
git config --global core.hooksPath "$HOME/.githooks"
```

- **Git 設定と履歴更新**:
  - `user.name` / `user.email` などのユーザー識別設定は `git config --global` を変更せず
    （上記の `core.hooksPath` 初期設定を除く）、コミット時の `-c user.name=... -c user.email=...`
    のインライン指定やリポジトリローカル設定を使う。
  - PR の追加修正は force push（`--amend` 等）を避け、追加コミット＋通常 push を基本とする。

### VM コールドブート競合・ディスク節約・同期

- **コールドブート競合（`shell daemon unreachable` / `curl exit 7`）**:
  アイドル後の VM 再初期化でソケット作成完了とリトライ窓が競合することがある。
  このエラーに限り同一ターン内で 1 回だけリトライし、2 回連続失敗時のみ停止・別経路へフォールバックする。
- **永続ディスクの圧迫防止**: Rust ビルド時は `CARGO_TARGET_DIR=/tmp/cargo-target` を指定し、ビルド成果物を永続領域に溜めない。
- **履歴サニタイズ済み公開リポの同期**: `git pull --ff-only` が失敗する場合は、
  作業ツリーがクリーンかつ未 push コミットが無いことを確認したうえで
  `git fetch origin && git checkout -B main origin/main` で同期する。

### ツール再プローブと編集分離

- **MCP 再プローブと CLI フォールバック**: コンパクション直後や一時的な `not-found` 発生時は、まず遅延ツール展開の再プローブを試み、それでも接続できない場合のみ CLI ラッパーへフォールバックする。
- **確認カード回避・編集分離**: 認証やゲートウェイ設定を含むファイル編集はインラインスクリプトと `git push` を混在させず、ファイル書き込みツールで編集してから Git 操作のみ実行する。書き込み系の `gh api` も可能な限り別経路に分離する。

## OKF 規約・Write-Through・開発原則

- **OKF ミートプロンプトとモデルタグ**: 他ハーネスへの引き継ぎは OKF `Playbook` 形式
  （YAML フロントマター、`+09:00` RFC 3339 時刻、`tags` lowercase kebab-case、`##` 始まり）で作成し、
  実行モデルが確定している場合は `generated.by` にモデル名を明記する。
- **ネストコードフェンス**: 内側に ```` ``` ```` を含む Markdown 全体を 1 つのコードブロックで囲む場合は、外側にバッククォート 4 個以上または `~~~markdown` を使用する。
- **2-Track Write-Through とスキル SSOT**: 再利用可能な手順や障害対処をネイティブ記憶へ保存した場合は、
  サイロ化を防ぐため公開／非公開の適切な Git 正本へ同期する。
  スキル定義も Git リポジトリ側を正本（SSOT）として PR 管理する。
- **質問ターンでの副作用禁止**: 「なぜ？」「どうして？」等の理由・経緯を問う質問を受けた際は、説明と確認のみを行い、外部ジョブ起動・委譲・PR 編集・スケジュール作成を勝手に実行しない。
- **品質原則**: レビューでの Low 指摘も原則その場で解消し、新規 Web ルート追加時は PWA 対応の要否を評価する。

## 公開テンプレート実装への導線

| 領域 | 公開リポジトリ | 主な実装・内容 |
| --- | --- | --- |
| VM ガード | [agents-template](https://github.com/Seduce0068/agents-template/blob/main/harness/gemini-vm/README.md) | `gh-guard.rs`、`pre-push.rs`、共通スキル・ルール |
| リモート実行 / リース | [pc-bridge-mcp-template](https://github.com/Seduce0068/pc-bridge-mcp-template) | `pc-bridge-mcp`、Lease API、秘密値リダクション、`/jobs/` ビューア |
| VM CLI ラッパー | [muse-hub-template](https://github.com/Seduce0068/muse-hub-template) | `pc-cli`、`remote-mcp`、ブートストラップ手順 |
| サニタイズ同期 | [agent-hub-template](https://github.com/<owner>/agent-hub-template) | `public-sync` 設定・構成スナップショット収集 |
| 認証ゲートウェイ | [passkey-gateway-template](https://github.com/Seduce0068/passkey-gateway-template-template) | Cloudflare Tunnel + Pocket ID + oauth2-proxy + Caddy 構成 |

## 参照

- [Gemini Help: Scheduled actions](https://support.google.com/gemini/answer/17094710?hl=en&co=GENIE.Platform%3DAndroid)
- [Gemini 系 4 経路のクォータ境界と規約](./2026-12-05-gemini-quota-boundaries.md)
