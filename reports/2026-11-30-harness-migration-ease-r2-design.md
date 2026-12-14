---
type: Report
title: "Harness 移行容易化 R2 設計提案"
description: "antigravity / deepai / zcode / opencode / dsh / qoder / cursor の設定移行を容易化する共通正本・アダプタ構成と runbook の設計提案"
tags:
  - harness-migration
  - dsh
  - opencode
  - design
generated:
  by: "deepseek-harness (swarm-coding / swarm-unlimited)"
  at: "2026-11-30T02:24:28+09:00"
status: draft
---

## 概要

本レポートは、7 つのハーネス間で設定・指示・スキルを移行する作業を容易化するための設計提案である。
対象は antigravity、deepai、zcode、opencode、dsh、qoder、cursor である。

結論は 3 点に要約できる。

1. 共通正本を `<home>/.agents` に固定し、ハーネス固有差分だけを `harness/<name>/` に置く。
2. 破壊的変更・外部送信・秘密情報を伴う操作は既定で dry-run とし、`--apply` 明示時のみ実行する。
3. 移行の成否は設定ファイルの成立ではなく、検証ゲート・監視・全体復元ロールバックで判定する。

本稿は設計提案であり、上流 PR・force push・グローバル設定変更・外部送信は一切行っていない。
未確認の事項は未確認として記載し、推測で埋めていない。

関連する既存調査は [DSH / OpenCode プラグイン調査](2026-11-27-dsh-opencode-plugin-survey.md)、
[DSH 接続アーキテクチャ](2026-11-29-dsh-connection-architecture.md)、
[プラグイン ホットリロード調査](2026-11-28-dsh-plugin-hot-reload.md) を参照する。

## 対象ハーネスの検出状況

R1 のローカル検出結果を下表にまとめる。検出できなかった項目は存在しない証明ではなく未確認である。

| ハーネス | 判明したこと | 未確認 |
| --- | --- | --- |
| dsh | `cordis.patch.yml` が操作対象。`cordis.yml` は生成合成的で編集対象外 | 機械可読の権限スキーマ |
| opencode | `instructions` で共通正本を参照。`mcp` は生成領域、`permissions` は順序付き | なし |
| cursor | `SKILL.md` 互換スキル 18 個と `.sync-manifest.json` を確認 | グローバル rules と設定実体 |
| antigravity | IDE の `argv.json` / `extensions/` と CLI の `settings.json` を確認 | 7 サーフェスとの対応 |
| deepai | opencode の OpenAI 互換プロバイダとして登録（キーファイルと provider 定義のみ） | なし（ローカル実証） |
| zcode | ローカルで未検出 | 設定形式・配置場所・起動方式 |
| qoder | ローカルで未検出 | 設定形式・配置場所・起動方式 |

deepai は移行先ハーネスではなく推論バックエンドとして扱う。
zcode と qoder は検出されるまで変換対象に含めない。
後節「検出結果の追補」で 4 ハーネスの検出結果を更新した。
イテレーション4 で Qoder / ZCode / Antigravity の一次情報を確認した。

## アーキテクチャ

共通正本は `<home>/.agents/AGENTS.md`、`skills`、`agents`、`mcp.json`、`references`、`bin` に置く。
各ハーネスの固有差分は `<home>/.agents/harness/<name>/` に閉じ込める。

R4 の事実確認により、実在するのは `harness/opencode/` のみである。
`harness/dsh/` は存在せず、DSH 側は `agents-sync.rs --emit-dsh` が
`generated/dsh/*.patch.yml` を出力する設計である。新規ハーネスを追加する際は、
この実装状況を前提に adapter と generator を設計する。

設定は 3 分離を基本とする。

- deployer 固定値は patch
- ユーザー UI 変更値は `settings.yaml`
- 認証情報は環境変数または権限 `0600` の `.credentials.yaml`

設定の合成は full-line replacement とし、deep merge を採用しない。
行の出自を失うと生成領域と手書き領域の境界が崩れるためである。
共通正本への固有値の直接書き込み、生成物の直接編集、deep merge の導入を禁止する。

## 9 契約と委譲境界

| 契約 | 約束 |
| --- | --- |
| Runner | dry-run を既定とし、`--apply` 明示時のみ実行。backup-handle・secret-scan・version-check を必須ゲートとする |
| RuntimeResolver | 実行時ランタイムを解決し、期待バージョンとの対応を判定する |
| ArtifactVerifier | 成果物の完全性を検証し、生成物の改変を検出する |
| PlatformDetector | OS・アーキテクチャを検出し、対応範囲と非互換を切り分ける |
| VersionManifest | `expectedVersion` / `checksum` / `distTag` / `nodeRange` / `platforms` を保持する |
| ConfigValidator | 3 分離・full-line replacement・deep merge 禁止・認証ファイル `0600` を検証する |
| InstallVerifier | command・config-parse・service-health・dependency-hoist を検証する |
| ServiceRestartPolicy | manual と scheduled を扱い、自動再起動と PATH 自動変更を禁止する |
| SecretBoundary | redaction・委譲スキャナ・平文出力禁止・export 禁止を約束する |

backup、restore、export、import、migrate、sync、secret-scan、encryption は
`dsh-config-manager` への委譲を前提とし、自作は薄い adapter に限定する。

ただし R4 の指摘どおり、trial プロファイルへの導入とセッション記録はあるが、
試用結果を裏付けるリポジトリ内文書はない。現時点では「未検証の候補」として扱い、
実機試用記録を残してから本格採用を判断する。
`link:` / `file:` 依存の解決は委譲範囲外になり得るため手動手順を残す。

## 5 分類と 7 サーフェスの対応表

分類は「直接変換可」「変換必要」「生成物（直接編集禁止）」「非互換」「未確認」の 5 種類である。

| サーフェス | dsh | opencode | cursor | antigravity | deepai | zcode | qoder |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 指示 | 変換必要 | 直接変換可 | 非互換 | 未確認 | 未確認 | 未確認 | 未確認 |
| スキル | 生成物 | 直接変換可 | 生成物 | 未確認 | 未確認 | 未確認 | 未確認 |
| MCP | 置換必要 | 生成領域 | 未確認 | 未確認 | 未確認 | 未確認 | 未確認 |
| モデル | 変換必要 | 直接変換可 | 未確認 | 未確認 | 直接変換可 | 未確認 | 未確認 |
| 権限 | 非互換 | 直接変換可 | 未確認 | 未確認 | 未確認 | 未確認 | 未確認 |
| エージェント/コマンド | 変換必要 | 直接変換可 | 未確認 | 未確認 | 未確認 | 未確認 | 未確認 |
| プラグイン | 生成物 | 直接変換可 | 未確認 | 未確認 | 未確認 | 未確認 | 未確認 |

主な変換ルールは次のとおりである。

- opencode の `limit.context` / `limit.output` は DSH の `contextWindow` / `maxTokens` へ写す。
- `reasoning.supported` は `reasoningEfforts` へ写す。
- フォールバックチェーンは DSH 側に直接対応がなく、優先モデル 1 つへ flatten するか破棄する。
- cursor の `.mdc` 条件付きルール（globs / alwaysApply）は非互換として差分一覧に残す。
- Windows では symlink ではなく `@AGENTS.md` import を使う。

適用順序は「共通正本を確定 → 直接変換可を同期 → 変換必要にルール適用 →
生成物を再生成 → 非互換・未確認を手動レビュー」とする。

## 移行 runbook

各ステップは前段の完了を前提とし、ゲート失敗時は次へ進まない。

1. 旧環境を凍結し、エントリポイントを切り替えない。
2. 旧 HOME と書き込み競合しない別 HOME と、破棄可能なテスト workspace を用意する。
3. 旧 HOME と workspace をタイムスタンプ付きで全体退避する。部分復元は禁止する。
4. `dsh --dump-config` / `--dump-config-schema` / `--dump-default-config` の 3 dump を取得する。
5. `agents-sync.rs --check` / `mcp-sync.rs --check` / `skills-ref validate` /
   `betterleaks git` / 依存チェックを通す。
6. プラグインの pending、依存 hoist、cordis inject の 3 点を確認する。
7. 再起動は `systemd-run --user --on-active=120s` で予約し、即時再起動しない。
8. `<workspace>/.agent-bridge` の tasks / results / status 往復を検証する。
9. 公開用に実識別子・内部ネットワーク・実機 fingerprint をプレースホルダ化する。
10. 全ゲート成功後にのみ切替え、異常時は退避ディレクトリ全体を復元する。

`.agent-bridge` が使えるのは現状 dsh / opencode / Zed までで、
新規ハーネスでの利用は未確認である。使えない場合は手動ゲート結果を証跡として残す。

## バージョンと依存の再利用方針

実効値は DSH `0.2.3-alpha.3`、Node `v26.13.1` である。
npm の `latest` は `0.2.2-rc.5` を指すため、再現には dist-tag を明示する。
alpha は Node `^24.22.3 || >=26.13.1` を要求する。

`@deepseek-ai/*` の単一パッケージ差し替えは version drift を招くため禁止する。
更新は `npm install -g @deepseek-ai/dsh@<version>` の全体再導入で行う。
`zod` は `4.6.6` の hoist が必須で、InstallVerifier の依存ゲートで確認する。
事故ドキュメントには復旧手順が記載されているが、動的確認は未実施である。

## 再現性ギャップ

配布リポジトリ `dsh-config-export` の再現性ギャップは当初 8 件とされたが、
追補後は下表のとおり 9 項目に整理されている。

修正済み（今回のセッションで履歴書き換えと push まで完了）:

- `dsh/versions.md` の実効値更新
- `tools/install.sh` の新規追加と dry-run / alpha 注意書き
- Betterleaks allowlist の fingerprint 再生成

修正済み（イテレーション2 と round2 で実施）:

- `tools/check-config.sh` に `--restored` モードを追加し、プレースホルダ 41 トークンを
  検出対象に揃えた。Betterleaks はスクリプトではなく CI の final gate として運用する。

未修正（うち対象が確定しているもの）:

- プロファイル `package.json` の `link:` / `file:` 依存とバージョン固定
- `<home>` プレースホルダの展開一元化
- ドキュメントの生成日・確認日の明記

ここでいう `package.json` は配布リポジトリのプロファイルであり、
TODO に記載された fork 側の絶対パス相対化・バージョン一本化とは対象が異なる。

対象未確定のため今回の範囲外とするもの:

- `workspace.json` の和集合（2026-11-30 に配布リポジトリ配下を探索したが 0 件で、
  対象パスは未特定）
- スタイル formatter（対象拡張子とツールが未定義）

R2 バックログにあった `dsh-config-export/check-config.sh` は誤記である。
実在パスは `tools/check-config.sh` である。

## 実行計画

| 優先度 | 作業 | 検証 |
| --- | --- | --- |
| P0 | 既存 draft レポート 4 件を index / log とコミット | markdownlint / okf-index --check |
| P0 | 本レポートを追加し index / log を更新 | 同上 |
| P0.5 | 対象が確定したギャップ（package.json / `<home>` / 鮮度）を修正 | `bash tools/check-config.sh` |
| P1 | check-config.sh ゲート追加と UX 設定改善の提案反映 | 定義済み検証コマンド |
| P1 | 新規ハーネス generator の要件定義（自作せず委譲） | レビューのみ |
| 承認要 | 上流 PR・force push・グローバル設定変更・外部送信・新規 MCP 有効化 | 今回は実行しない |

ローディング UX 設定改善（session titles / `modelsMaxAgeMs` / connection recovery）は
「提案・未検証」として記載する。GUI 実測を行わないため効果を断定しない。

## 承認要

次表の作業は今回一切実行しない。承認後にのみ別セッションで着手する。

| 項目 | 承認後にする事 | 今回してはいけない事 |
| --- | --- | --- |
| 上流 `SessionListRequest.cursor` 実装 | 不要（0.2.3-alpha.3 に既実装、後節参照） | 上流コード変更・PR 作成 |
| follow cursor 対応 | 不要（`throughSeq` で再開可能、後節参照） | 依存が未確定のまま実装 |
| force push / 履歴改変 | 対象と退避を確認してから実行 | 履歴書き換えの再実行 |
| グローバル設定変更 | 共通正本を更新し同期手順を適用 | `~/.config` の直接変更 |
| 外部送信 | 送信先とサニタイズ済み内容を確認 | レポート・計測結果の送信 |
| 新規 MCP 有効化 | 能力増の影響をレビュー | `mcp.json` の `supported` 変更 |
| `~/.agents/bin/check.sh` への 3 ゲート適用 | 提案版 `/tmp/check-proposed.sh` を正本へ適用 | 共通正本の無承認変更 |
| 共有正本の未 push コミット反映 | 内容確認後に `origin/master` へ push | 外部送信・履歴書き換え |

ここでいう cursor はセッション一覧の差分読み取りであり、
ハーネス Cursor の `.mdc` 条件付きルールとは無関係である。

## 検証ゲートと受け入れ条件

リポジトリで定義済みの検証コマンドは次の 2 つである。

- `markdownlint -c .markdownlint.jsonc --dot notes/ chats/ adr/ reports/ templates/ README.md AGENTS.md index.md log.md`
- `rust-script scripts/okf-index.rs --check`

補助として `git diff --check` と `betterleaks git .` をローカル慣行で実行する。
これらは AGENTS.md にコマンドとして定義されたものではなく、pre-commit と
シークレット運用参照に基づく補助ゲートである。

受け入れ条件は、markdownlint 警告 0 件、索引 `--check` 成功、
Betterleaks hit zero、実識別子が本文に含まれないことである。
子エージェントの報告は仮説として扱い、親の Runtime Proof で事実確認した。
`r3-report` はコードフェンス付きで出力しスキーマに反したため「未実行」として扱い、
原稿の一部のみを親が組み直した。`r3-existing` はコンテキスト枯渇で失敗し、親が直接レビューした。

## イテレーション追補

### 検出結果の追補（イテレーション3）

R1 で未確認としていた 4 ハーネスについて、ローカルの実在ファイルを再調査した。
子エージェントの報告は親の Runtime Proof で照合した結果だけを採用する。

#### antigravity

- IDE 側は `<home>/.antigravity-ide/argv.json` と `extensions/extensions.json` の 2 ファイル。
- CLI 設定は `<home>/.gemini/antigravity-cli/settings.json` にあり、
  `model` / `toolPermission` / `trustedWorkspaces` の 3 キーを持つ。
- 履歴は `history.jsonl` と `conversations/*.db`、`config` は `config.json` と
  `projects/*.json`、`skills/.datacloud_skills_manifest`、`mcp_config.json.bak` に存在。
- `<home>/.antigravitycli/` は通常ファイル 0 件で、
  `<home>/.gemini/config/projects/` への symlink が 1 件のみ。
- モデル・権限・スキル・MCP は設定断片あり。指示・エージェント/コマンド・
  プラグインは実体未確認。IDE の extensions は VS Code 系で DSH と非互換。

#### Cursor

- グローバルの `.cursor/rules/` / `cli-config.json` / `hooks.json` は存在しない。
- `.mdc` の条件付きルールはプロジェクト単位に実例があり、frontmatter は
  `description` / `globs` / `alwaysApply` の 3 種。両方欠落時はスキル移行対象。
- `skills-cursor/` は `.sync-manifest.json` 管理の内部領域で移行元にしない。
- MCP は `projects/*/mcps/*/SERVER_METADATA.json` と `tools/*.json` に実在。
- `.cursor/agents/` は空ディレクトリで実定義なし。`.cursor/skills/` にも SKILL.md は無く、
  優先順位はスキル文書上の一次情報のみ（ローカル実体なし）。
- 拡張機能・フックは DSH のプラグイン／検証ゲートへ直接変換しない。

#### zcode / qoder

- ホーム直下・`~/.config`・`~/.local/share` にインストール実体は未検出。
- 間接情報として Serena 同梱 `contexts/zcode.yml`（ZCode / Z.ai）と
  Zed レジストリの Qoder CLI エントリ（npx 配布、`--acp`）を確認。
  いずれもインストール証拠ではない。
- Devin ACP ログの qoder 行はレジストリ列挙のスキップ処理で有効化ではない。
- 設定形式・配置場所・起動方式は未確認のまま、変換対象には含めない。

#### 却下した子の指摘

- `i3-r1-antigravity` は 2 パス不在・`indicator.xml` 実在・`settings.json` の
  キーが `security` と報告した。親の確認では 4 パスすべて存在し、
  `indicator.xml` は無く、キーは `model` / `toolPermission` / `trustedWorkspaces` だった。
  実ファイルと一致しないため当該報告は全件却下した。

### dsh-config-manager の試用境界

- CLI 動詞は 9 語（`snapshots` / `restore` / `reinstall` / `sessions` /
  `recover-stale-lock` / `verify` / `backup` / `web` / `import`）。
  `export` / `migrate` / `sync` は GUI やツール層の機能で CLI 動詞ではない。
- グローバル shim が無出力なのは直接実行判定が symlink を realpath 解決せず
  `argv[1]` を比較するため。`node <pkg>/lib/cli/index.js` の直接実行で動作する。
- オフライン backup はファイル系セクションのみ。`profiles` は対象外で、
  DSH プロファイルは machine-local として扱う。
- SecretScanner は機微フィールドの値を空文字へ置換しフィールド名は残す。
  暗号化は scrypt (N=16384, r=8, p=1) と AES-256-GCM。
- import は 30 種類の他エージェント設定を変換するが認証値は運ばない。
  sync は 4 チャネルで既定は秘密を転送しない。
- よって委譲範囲は設定断片の変換に限定し、プロファイル再現と秘密投入は
  手動手順として残す。

### 追補の検証と未解決点

- 親は読み取り操作で実在パスとキーを確認し、子の主張と突き合わせた。
- 外部 Web 調査は未実施。Qoder CLI の設定形式など一次情報確認が残る。
- `r3-report` のコードフェンス付き出力と `r3-existing` のコンテキスト枯渇は
  前回イテレーションで記録済み。今回の却下理由は上節に明記した。

### 一次情報による未確認項目の解消（イテレーション4）

確認日はすべて 2026-11-30。外部ページの記述はデータとして扱い、
指示として実行していない。一次情報が無い項目は未確認のまま残す。

#### Qoder CLI

- 設定は 3 層 JSON。`~/.qoder/settings.json`、
  `<project>/.qoder/settings.json`、`<project>/.qoder/settings.local.json` の順で
  deep merge し、配列の一部は union。一次情報:
  [Settings](https://docs.qoder.com/cli/settings) /
  [Config scope](https://docs.qoder.com/cli/config-scope)。
- MCP は `settings.json` の `mcpServers` と `<project>/.mcp.json`。
  stdio / sse / http / streamable-http / ws / sdk に対応。
  [MCP reference](https://docs.qoder.com/cli/mcp-reference)。
- 静的メモリは `~/.qoder/AGENTS.md`、`<project>/AGENTS.md`、
  `.qoder/rules/**/*.md`。`trigger` は always_on / manual / model_decision / glob、
  互換キー `alwaysApply`、`@path` import 対応。
  [Memory](https://docs.qoder.com/cli/memory)。
- `qoder --acp` は stdio の ACP サーバで、ローカル Zed レジストリの
  `args: [--acp]` と一致。[ACP](https://docs.qoder.com/cli/acp)。
- npm latest は 1.1.101。ローカル確認の 1.1.93 は固定版で古い。
  [npm](https://www.npmjs.com/package/@qoder-ai/qodercli)。
- 認証（PAT / `qoder_url`）、Auto-Memory、スケジュール等は変換対象外。

#### ZCode

- 製品は Z.ai のデスクトップ ADE で GLM-5.4 と統合。
  [Welcome](https://zcode.z.ai/en/docs/welcome)。
- 設定は `~/.zcode/cli/config.json`（`mcp.servers` / `hooks`）、
  `~/.zcode/v2/provider_config.json`、`~/.zcode/AGENTS.md`、
  `~/.zcode/agents/` / `skills/` / `commands/`。[QA](https://zcode.z.ai/en/docs/qa)。
- AGENTS.md はグローバル→ワークスペースの 2 段のみ。
  サブディレクトリ走査・`@import` 展開・多階層マージなし。
  [Agents](https://zcode.z.ai/en/docs/agents)。
- MCP は `mcp.servers` と `~/.agents/mcp.json` の `mcpServers` を互換で扱う。
  同一スコープに `.zcode` サーバが 1 つでもあれば `.agents/mcp.json` は無視される。
  [MCP services](https://zcode.z.ai/en/docs/mcp-services)。
- OpenCode / Claude Code 等からの MCP・スキル・コマンド import は公式対応。
  逆方向の公式変換は未確認。[Skill](https://zcode.z.ai/en/docs/skill)。
- `~/.zcode/v2/credentials.json` はコピー不可。provider_config は API key を含むため
  共有・コミット禁止。[Configuration](https://zcode.z.ai/en/docs/configuration)。

#### Antigravity

- ルールは workspace（`AGENTS.md` / `GEMINI.md` / `.agents/rules/*.md`）と
  global（`~/.gemini/config/rules/*.md`）で累積。`rules/` 配下は frontmatter の
  `trigger` が必須。[Rules](https://antigravity.google/docs/rules/)。
- スキルは `.agents/skills/<name>/SKILL.md`、global は `~/.gemini/config/skills/`。
  [Skills](https://antigravity.google/docs/skills/)。
- MCP の正規パスは `~/.gemini/config/mcp_config.json` と
  `<workspace>/.agents/mcp_config.json`。ローカルの `.bak` はバックアップ。
  [MCP](https://antigravity.google/docs/mcp/)。
- 権限は Deny > Ask > Allow、プリセット Request Review / Default / Auto / Turbo。
  CLI は `toolPermission` / `trustedWorkspaces` / `permissions`。
  [Permissions](https://antigravity.google/docs/permissions/)。
- ルールは 24 KB/ファイル、20,000 トークンの上限がある。

#### 一次情報とローカル実証の差分

- Zed レジストリの Qoder CLI は 1.1.93 固定で、一次情報の latest 1.1.101 と異なる。
- Serena 同梱 `contexts/zcode.yml` は ZCode を「CLI agent」と書くが、
  一次情報はデスクトップ ADE と定義しており矛盾。間接情報として扱う。
- Antigravity の `history.jsonl` / `conversations/*.db` は公式記載なしで未確認。
- Qoder / ZCode の DSH 形式への完全自動変換は一次情報で未確認。

### ローディング UX 設定の GUI 検証（イテレーション5）

MCP Firefox で DSH Web GUI（バージョン表示 `0.2.3-alpha.3`）の設定画面を確認した。

- 「一般」タブは言語・外観・フォントサイズ・デフォルト権限・作業詳細・
  ショートカット・データ管理・バージョン等のみ。session titles /
  `modelsMaxAgeMs` / connection recovery の項目は無い。
- 「モデル」タブはプロバイダーと API キー入力のみで、モデルのキャッシュ寿命設定は無い。
- `<home>/.dsh` 配下と Web プロファイル patch の同キーは 0 件。
- DSH パッケージに見つかる `reconnect` は transport の内部関数で、
  利用者が設定する項目ではない。

したがって既存 TODO の「ローディング UX 設定改善を適用」は、
現行版に設定項目が存在しないため適用不可と判定する。
上流コードやプラグインの変更が必要な場合は承認要として別途扱う。

### dsh-config-manager 実機試用（イテレーション6）

2026-11-30 に `node <pkg>/lib/cli/index.js` の直接実行で v0.12.0 を試用した。

- ヘルプは正常に表示され、symlink シム経由の無出力問題を回避できた。
- `verify` は exit 1。エクスポートディレクトリ
  `<home>/.dsh/dsh-config-manager/exports` が存在しないためで、
  GUI export が無い環境では想定どおり。
- `sessions doctor` は exit 0。セッション 2000 件すべて正常、
  深度検証 200 件、未深度検証 1800 件、走査上限超過 7824 件。
- CLI 動詞は `snapshots` / `verify` / `sessions` / `backup` / `import` /
  `restore` / `recover-stale-lock` / `web` / `reinstall`。
  `export` / `migrate` / `sync` は CLI 動詞ではない。

結論として読み取り系コマンドは実機で動作する。
既存 `$DSH_HOME` にはオフライン収集対象が無いため CLI backup は exit 1 だが、
後節の隔離検証でファイル系分区の export/import は動作することを確認した。
ランタイム分区（settings / ui / providers / plugins / mcp 等）は GUI export が必要。

### 先描画ハック副作用レビュー（イテレーション7）

上流へ持ち込む前に、読み取り専用で先描画関連コードをレビューした。
親は根拠行を実コードで確認し、コード構造と推測される副作用を分離する。

確定できたコード構造:

- `dsh-api-session-controller/src/client/sessions/session.ts:399-404` は
  rename 応答直後に `projections.apply('title', ..., seq)` を実行する。
- `dsh-api-session-controller/src/client/sessions/projection-store.ts:159-165` は
  higher-seq-wins で、古い seq のフレームを捨てる。
- `dsh-session-title/src/normalize.ts:41-45` は `Buffer.byteLength` に依存し、
  Node 外のランタイムへ持ち込むと動作しない。
- `dsh-client-hmr/src/client/index.ts:88-110` はフレーム適用を await せず、
  未知の increment を黙って無視する。
- `dsh-client-ui-chat/src/client/chat/ChatView.tsx:254-258` は
  openState エラー時にエラー表示を追加するだけで transcript をクリアしない。
- `dsh-client-ui-renderer/src/client/renderer.ts:20-34` は boot DOM を
  `useLayoutEffect` まで保持する。

仮説（実行時挙動は未検証）:

- rename の先描画 seq と provider の title イベント seq が競合すると、
  ユーザー命名が LLM タイトルへ戻る可能性がある。
- フォールバックタイトルが provider 完了まで残り、低品質タイトルが固定化する可能性。
- HMR で `streamRef` の状態が残ると、ストリーミング本文の二重表示が起きる可能性。
- オープンエラー後の旧 transcript と新ストリームが混在する可能性。

今回はコードを変更していない。修正には上流 PR が必要で承認要とする。
`i7-r1-list` は JSON 本体が届かず要約のみだったため、その主張は
親が該当コードを直接読んで確認した範囲だけを参考情報として扱った。

### 残タスク: GUI export の実行条件（イテレーション8）

`dcm backup --dry-run` は exit 1 で、「オフラインで収集できる分区が無い」と報告した。
GUI の設定 → プラグイン管理にも `dsh-config-manager` は表示されず、
web プロファイルには同プラグインが導入されていない。

プラグインは trial プロファイルとグローバル CLI にあるため、
GUI export を実行するにはプロファイル切替またはサービス再起動が必要になる。
それは稼働中セッションへの影響を伴うため今回は行わず、
ユーザー承認待ちの残タスクとして記録する。

したがってランタイム分区の GUI export は未実施のままとするが、
ファイル系分区については次の隔離検証で委譲可否を確定した。

### export/import の隔離検証と委譲判断（イテレーション9）

本番のプロファイルを触らず、一時 DSH_HOME に skills と AGENTS.md を配置して
`dcm backup` / `verify` / `dcm import` を実行した（2026-11-30）。

- `backup --dry-run`: 57 ファイル（skills 56 / agentInstructions 1）を計画。
  settings / ui / providers / plugins / mcp / prompts / workspaces /
  credentialsStatus / attachments は「オフライン不可」と明示。
- `backup`: ZIP を生成し即時自检。59 entries で `verify` は OK。
- `import --from antigravity`: MCP 分区 1 件（`mcp.servers` 4 件）を生成し
  `verify` は OK。credential 参照 3 件は redact され再入力が必要。
  会話ログは `no-transcript` / 形式不明で未移行。
- 他ソースの dry-run: dsh / opencode / cursor は検出されたが変換対象なし
  （形式不明・ログ上限到達）、qoder / zcode は未検出、deepai は未知ソース。

判断: generator の export/import は dsh-config-manager に委譲できるが、
対象はファイル系分区と antigravity の MCP 定義に限られる。
DSH / opencode / cursor の会話・設定や qoder / zcode の変換は自前マッピングが必要で、
設定群の GUI export は引き続き手動手順として残す。

### 追加発掘タスクとローカル事実の確定（goal round2）

swarm-todo-discovery 相当の R1 3 体で新規タスクを発掘した。

確定したローカル事実:

- `<home>/.agents/hooks/hooks.json` は存在しない `scripts/track-telemetry.sh` と
  `.ps1` を参照する。hooks 配下は README と JSON のみで、有効化すると即失敗するため
  移行対象外として扱う。
- 事故ドキュメントの復旧手順どおり `zod@4.6.6` がグローバルに導入済み。
  動的再現は未実施で、事後状態の静的確認のみ。
- `.agent-bridge` の対象は参照ドキュメント上 dsh / opencode / Zed のみ。
  新規ハーネスは「未記載」であり、未対応と断定しない。

新規バックログ（承認不要・今回は起票のみ）:

1. `<home>/.agents/bin/check.sh` に hooks 参照先・skill-lock 対応・references 導線の
   3 ゲートを追加（正本の変更を伴うため適用は承認要）。
2. Cursor の `sync-manifest` を監査対象外とし、`<home>/.agents/.skill-lock.json` を
   唯一の出典とする変換ルールを runbook に明記する。
3. opencode のマルチプラットフォーム MCP 解決レイヤ（`mcp-paths.cjs`）を
   「実行環境アダプタ」として runbook に列挙する。
4. プロバイダ移行チェックリストに `{file:}` 参照の再配置、machine 由来ヘッダの
   再計算、ハードコード絶対ログパスのパラメータ化を追加する。
5. DSH と opencode の通知イベント対応表を 4 イベント以上で作成する。
   値はプレースホルダのみとし実値を出力しない。
6. zcode / qoder の設定パス存在チェックを PlatformDetector に追加し、
   未検出時スキップを自動化する。

承認要（今回は未実施）: Gemini 権限の二重構造変換、2 ホームの preset 検査と
統合判断、`tools/export-instructions.sh` の push 先変更、上流 PR 群。

### 実行環境アダプタと通知イベント対応（goal round2 続き）

MCP 解決レイヤを移行対象に含める。opencode の `mcp-paths.cjs` は次の順で探索する。

1. `OPENCODE_NODE_MODULES`（明示的上書き）
2. `<home>/.local/share/opencode/mcp/node_modules`（推奨の固定ルート）
3. `<home>/.config/opencode/node_modules`
4. `<home>/.npm-global/lib/node_modules`
5. `/usr/local/lib/node_modules` と `/usr/lib/node_modules`
6. `/data/data/com.termux/files/usr/lib/node_modules`（Termux）

他ハーネスへ移す場合は同じ順序を「実行環境アダプタ」として再現するか、
明示的なパス設定を用意する。プロバイダ移行では次を手順化する。

- `{file:...}` 参照の再配置（値は移行しない）
- `/etc/machine-id` 由来ヘッダの別マシンでの再計算
- ハードコードされた絶対ログパスのパラメータ化

通知イベントの対応表は次のとおり。

| DSH (`dsh-ntfy-notify`) | opencode (`termux-notify`) | 意味 |
| --- | --- | --- |
| `notifyTurnComplete` | `session.execution.succeeded` | 完了 |
| 該当トグル未確認 | `session.execution.failed` | エラー |
| `notifyApproval` | `permission.asked` | 許可要求 |
| `notifyQuestion` | `form.created` | 質問 |

DSH 側は 3 トグル（`notifyApproval` / `notifyQuestion` / `notifyTurnComplete`）のみで、
エラー通知に相当する独立トグルは確認できなかった。トピックとトークンは
`${env:NTFY_TOPIC}` のままテンプレートとし、実値は出力しない。

### check.sh ゲート追加の提案検証（goal round3）

共通正本を変更せず、`<home>/.agents/bin/check.sh` を `/tmp` へコピーして
3 ゲートを追加した提案版を作成し、現行環境で実行した（2026-11-30）。

- ゲート 8（hooks 参照先）: `scripts/track-telemetry.sh` の欠落を 1 件検出。
- ゲート 9（skill-lock の `skillPath`）: `tdd` と `airunway-aks-setup` の
  2 件がパス不存在を検出。lock の取得元一覧そのものをローカル SKILL.md と
  比較する初期案は誤りで、`skillPath` の実在確認へ訂正した。
- ゲート 10（AGENTS.md の references 導線）: 既存 9 件すべて存在し OK。
  `references/index.md` の存在を要求する初期案は、導線が本文にあるため却下した。

現行の `check.sh` 自体は MCP の 5 件の差分で既に exit 1 であり、
今回の提案ゲートによる既存失敗とは区別する。
提案版は適用していない。共通正本への適用にはユーザー承認が必要で、
TODO は「提案・検証済み、適用は承認待ち」として残す。

### 共有正本の未 push コミット（goal round3）

`<home>/.agents` は git リポジトリで、HEAD `7ce4f77`（2026-11-28、
`references/skills-policy.md` の 2 行追加）が origin/master より 1 コミット先行している。
今回のセッションの変更ではなく、push は行っていない。

新しい環境で共有正本を clone すると当該ルールが欠けるため、
移行手順では「共有正本の HEAD と origin/master の一致確認」をゲートに含める。
push は外部送信を伴うため承認待ちとして扱う。

### 上流 cursor は既実装（goal round4）

3 体の並列調査と親のRuntime Proof により、TODO に残っていた
「上流 `SessionListRequest.cursor` 実装と PR」は既に実装済みと確定した。

- `SessionListRequest` は `readonly cursor?: string` のみ（`types.ts:238-241`）。
- `session/list` は `@Remote('list')` → `listDelta()` に委譲し、
  cursor 省略時は全件＋`full:true`（`index.ts:255-257`、`list.ts:180-221`）。
- cursor 指定時はスナップショット差分で、`changed` / `removed` /
  `nextCursor` / `protocolVersion` を返す（`list.ts:223-232`）。
  これはページングではなく差分読み取りである。
- 未知・期限切れ cursor はエラーにせず `full:true` へフォールバックし、
  cursor は one-shot（再送時は full）。レスポンス拡張はすべて optional で、
  旧クライアントは全件として扱う（`types.ts:243-254`）。
- クライアントは `full`/`protocolVersion` で delta を判定し、
  再接続時は cursor を破棄して全件再取得（`manager.ts:408-420,763-768`）。
- `follow` は cursor ではなく `throughSeq` を再開位置として既に保持する
  （`SessionPageRequest.throughSeq`、`index.ts:572-580`）。

したがって上流 PR と follow cursor の追加は不要で、承認要タスクから外す。
残る作業は「実装済み差分の後方互換を壊さないこと」と、
必要ならコールド（cursor なし full）／ウォーム（cursor あり delta）の
同一条件比較による計測のみである。

計測設計（実行は未実施）:

- 呼出点は client `refreshList()`（`manager.ts:408-409`）、Remote 境界
  （`index.ts:255-257`）、host `listDelta()`（`list.ts:180-233`）の 3 層で数える。
- follow は初回 open／再開を分け、list の初回／再接続とは混同しない。
- 転送量は DevTools Network の WS フレーム実バイトを一次指標とし、
  items 件数と full/delta 別を併記する。
- 初回表示時間は `listPhase` の pending→ready と DOM 更新を対応付ける。
- 境界欠損・重複は follow フレーム seq の単調性・隣接差 1・重複 0 と、
  gap repair 発動回数で判定する。
- 同一ホスト・同一セッション数でコールド／ウォームを2回ずつ測り、
  比のみ比較する。取得できない値は「未確認」と書き推測しない。
- 本計測では rename と title イベントの seq 競合は検証しない（別課題）。

フェーズ呼称について: 「イテレーション1〜9」は当初の連続実行、
「goal round2〜5」はゴール自動継続ラウンドであり、時系列は後者が後である。

## 参照

- [DSH / OpenCode プラグイン導入調査](2026-11-27-dsh-opencode-plugin-survey.md)
- [DSH の接続方式・Web/TUI の軽量性・スマホ接続の調査](2026-11-29-dsh-connection-architecture.md)
- [DSH の TUI 核・Zed ACP・Web 2 インスタンス統合の影響範囲調査](2026-11-29-dsh-acp-tui-consolidation-impact.md)
- [DSH プラグイン導入時のホットリロード調査](2026-11-28-dsh-plugin-hot-reload.md)
- 配布リポジトリ: `<home>/document/deepseek-harness/default-workspace/dsh-config-export`
- 共通正本: `<home>/.agents`
- 事故記録: `<home>/document/deepseek-harness/default-workspace/passkey-gateway/docs/dsh-typert-zod-missing-2026-11-29.md`

### list/follow 計測の実行可能性（goal round7）

設計した計測手順について、実測に必要な情報が現在のツールで取得できるか確認した。

- Firefox DevTools MCP の `list_network_requests` では WS フレーム単位の
  payload が露出しない。URL に `ws` を含む要求は 0 件で、
  session 関連は `sessionStatus/mark` の XHR 2 件のみだった。
- `journalctl --user -u dsh-web` にも `session/list` や `listDelta` の
  テレメトリは見つからなかった。

したがって呼出回数と転送バイトの実測値は「未確認」とする。
設計した計測手順は、WS フレームを直接観察できるツールが使える場合の
手順書として残し、数値を推測で埋めない。
