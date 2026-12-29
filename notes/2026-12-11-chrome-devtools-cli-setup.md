---
type: Note
title: "DSH 引き継ぎ: Chrome DevTools CLI 導入・安全検証とクロスハーネス PR マージ"
description: "エージェント向け Chrome DevTools CLI の調査結果、`<private-repo-agents>` 追加スキルの安全規約、policy-guard ルール案、およびローカル dsh での導入・検証・PR マージ手順をまとめる"
tags:
  - chrome-devtools
  - cli
  - mcp
  - security
  - dsh-handoff
resource: "https://developer.chrome.com/docs/devtools/agents/cli?hl=ja"
generated:
  by: "gemini"
  at: "2026-12-11T14:43:00+09:00"
status: "draft"
---

## 概要

Chrome 公式の「エージェント向け Chrome DevTools（`chrome-devtools-mcp` / `chrome-devtools` CLI）」を
現行ハーネス（Kubuntu / `dsh` / OpenCode / `<private-repo-agents>`）へ安全に組み込むための調査結果と、
ローカル `dsh` での実機導入・検証・PR レビュー／マージ手順を整理する。

## 採用判断（MCP 常時接続ではなく CLI + 薄いラッパースキル）

| 観点 | MCP サーバー常時接続 | `chrome-devtools` CLI + `SKILL.md`（採用） |
| :--- | :--- | :--- |
| コンテキスト消費 | 全ツール定義・JSON スキーマを毎ターン注入 | 該当タスク時のみ `SKILL.md` をオンデマンド読込 |
| 再利用性・CI 連携 | アクティブな LLM セッション＋MCP クライアント必須 | シェルスクリプト化し LLM なし・CI コンテナでも再実行可 |
| 探索的デバッグ | 原因不明の調査に強い（Antigravity 2.0 内蔵 `/browser` で代替可） | 手順確定後の回帰・画面キャプチャ・コンソールエラー検知に強い |

## セキュリティ・プライバシー上の一次知見（事実）

1. **ファイルアクセス制限は `--workspace` を必須化**
   - CLI はデフォルトでファイルシステム全体へのアクセスが有効。
   - 公式ウェブ記事の `--allowUnrestrictedPaths=false` は v1.10.1 等で制限が効かない不具合が報告されている
     （[Issue #2909](https://github.com/ChromeDevTools/chrome-devtools-mcp/issues/2909)）。
   - `docs/cli.md` 推奨の **`--workspace=<dir>`**（複数指定可）は範囲外パスへの書き込みを
     `Access denied` で遮断することが確認されている。
2. **Google 送信データのオプトアウト**
   - デフォルトで使用統計とパフォーマンストレース URL（CrUX API 宛）が Google へ送信される。
   - `CHROME_DEVTOOLS_MCP_NO_USAGE_STATISTICS=1` と
     `--no-usage-statistics --no-performance-crux` で無効化する。
3. **`--autoConnect`（個人ブラウザ自動接続）の原則禁止**
   - 開いているタブ・Cookie・Storage 全体がエージェントに露出する。
   - CLI の `start --autoConnect` は自動付与される `--isolated` と競合する報告もある
     （[Issue #2458](https://github.com/ChromeDevTools/chrome-devtools-mcp/issues/2458)）。
   - 通常運用はデフォルトの `--headless` + `--isolated` 一時プロファイルを維持する。
4. **残留プロセス対策**
   - 異常終了時に一時プロファイルの Chrome プロセスが残る報告がある
     （[Issue #2621](https://github.com/ChromeDevTools/chrome-devtools-mcp/issues/2621)）。
   - `--idleTimeout 15m` 指定と、作業終了時の `chrome-devtools stop` を標準化する。

## `policy-guard` 向けルール候補（次段階）

`Seduce0068/policy-guard` で `chrome-devtools` コマンドを検証する場合の推奨ルール案:

- **`deny`**: `chrome-devtools` 実行時に `--autoConnect` または `--auto-connect` を含む場合（個人プロファイル露出防止）。
- **`forceAsk`**: `chrome-devtools start` で `--workspace` が未指定、または `--userDataDir` / `--user-data-dir` を指定した場合。
- **`forceAsk`（または警告）**: `--no-usage-statistics` / `--no-performance-crux` が欠落している場合（環境変数設定済み環境を除く）。

## ローカル `dsh` 実行タスク（引き継ぎ手順）

### 1. クロスハーネス PR レビュー・マージ

Gemini 側で作成した以下 2 本の PR をローカル `dsh`（別ハーネス）で内容確認・CI 通過確認のうえ、承認・マージする。

- `<private-repo-agents>`: `skills/chrome-devtools-cli/SKILL.md` 追加 PR
- `Seduce0068/public-notes`: 本ノート追加 PR

### 2. ローカル導入と `--workspace` 遮断の実機検証（PC）

```bash
# [PC] 1. CLI グローバル導入とヘルプ確認
npm i chrome-devtools-mcp@latest -g
chrome-devtools status
chrome-devtools start --help

# [PC] 2. 安全設定で起動
export CHROME_DEVTOOLS_MCP_NO_USAGE_STATISTICS=1
mkdir -p /tmp/chrome-devtools-out
chrome-devtools start \
  --workspace=/tmp/chrome-devtools-out \
  --no-usage-statistics \
  --no-performance-crux \
  --idleTimeout 15m

# [PC] 3. スモークテスト + 範囲外パス遮断の検証
chrome-devtools new_page "https://example.com"
chrome-devtools list_pages --output-format=json
chrome-devtools take_screenshot 1 --filePath "/tmp/chrome-devtools-out/ok.png"
# 範囲外パスへの保存が Access denied で拒否されることを確認
chrome-devtools take_screenshot 1 --filePath "/tmp/chrome-devtools-outside-test.png" || true

# [PC] 4. 正常終了と残留プロセス確認
chrome-devtools stop
pgrep -af "puppeteer_dev_chrome_profile" || true
```

### 3. 完了条件

- `<private-repo-agents>` の PR マージ後、`~/.agents` を `git pull --ff-only` で同期し、`chrome-devtools-cli` スキルが認識されること。
- `/tmp/chrome-devtools-out/ok.png` が生成され、範囲外パス `/tmp/chrome-devtools-outside-test.png` が拒否されること。
- `chrome-devtools stop` 後に一時プロファイルの Chrome プロセスが残留しないこと。
- 必要に応じて `Seduce0068/policy-guard` へ禁止フラグ判定 Issue を起票すること。

## 参照

- [エージェント向けの Chrome DevTools を使ってみる](https://developer.chrome.com/docs/devtools/agents/get-started?hl=ja)
- [Chrome DevTools CLI で繰り返し可能なブラウザ ワークフローを自動化する](https://developer.chrome.com/docs/devtools/agents/cli?hl=ja)
- [自動接続で AI エージェントを個人用ブラウザに接続する](https://developer.chrome.com/docs/devtools/agents/use-cases/auto-connect?hl=ja)
- [chrome-devtools-mcp/docs/cli.md](https://github.com/ChromeDevTools/chrome-devtools-mcp/blob/main/docs/cli.md)
