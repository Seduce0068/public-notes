---
type: Note
title: "Warp Open Factory Spec (OFS) 精査と現行ハーネス構成との差分分析"
description: "Warp が MIT ライセンスで公開した Open Factory Spec (OFS) v0.1 の仕様・スキーマ・全 21 サンプル・第三者実装有無を精査し、`<private-repo-agents>`・dsh-config・policy-guard への取り込み優先度を整理する"
tags:
  - warp
  - open-factory-spec
  - software-factory
  - agent-harness
  - dsh-handoff
resource: "https://x.com/warpdotdev/status/2131089309084029166"
generated:
  by: "gemini"
  at: "2026-12-11T14:39:00+09:00"
status: "draft"
---

## 概要

Warp（`@warpdotdev`）が 2026-12-10（日本時間 2026-12-11 03:10）に、ソフトウェアファクトリをコードで宣言的に定義する
オープン仕様 **Open Factory Spec（OFS）** を MIT ライセンスで公開した。本ノートでは一次資料（X 記事・公式ページ・
`SPEC.md` v0.1・JSON Schema 2020-12・`warp-factory-examples` 全 21 サンプル）と現行リポジトリ（`<private-repo-agents>`・
`Seduce0068/dsh-config`・`Seduce0068/policy-guard`）を突き合わせ、取り込むべき設計要素とローカル `dsh` 向けの
次のアクションを整理する。

## 結論

OFS を丸ごと採用する必要はなく、以下の 3 領域だけを選択的に取り込むのが最も費用対効果が高い。

1. **P1（最優先）**: `benchmarks/`（40 桁コミット SHA 固定＋モデル／ハーネス比較マトリクス）と
   `scorers/`（ルーブリック付き LLM-as-a-judge）を `<private-repo-agents>` の評価層へ新設する。
2. **P2（次点）**: JSON Schema 2020-12（`additionalProperties: false`＋`^x-` 拡張名前空間）と
   クロスファイル不変条件を `<private-repo-agents>/bin/check.rs` へ反映する。
3. **P3（補完）**: `gates`（必須 `outputs` を持つ Fail-Closed 人間承認契約）と `networkPolicy`
   （`{}` で全 egress 拒否）の語彙を `dsh-config/docs/approval-matrix.md` および `policy-guard` へ接続する。

一方、クラウド実行前提の `runners/`・`webhooks/`・Blueprint 実行エンジン自作はローカル `dsh` 主体の運用には過剰なため見送る。

## 一次資料から確認した事実

### 公開情報と参照元

- [X 公開ポスト / X 記事（2026-12-10T18:10:59+00:00）](https://x.com/warpdotdev/status/2131089309084029166)
- [Open Factory Spec (OFS) 公式ページ](https://www.warp.dev/open-source/open-factory-spec)
- [Factories as Code 設定ドキュメント](https://www.warp.dev/factories/configuration)
- [warpdotdev/open-factory-spec（MIT / 取得時点 259〜260 stars）](https://github.com/warpdotdev/open-factory-spec)
- [warpdotdev/warp-factory-examples（全 21 サンプル・189 ファイル）](https://github.com/warpdotdev/warp-factory-examples)

### `SPEC.md` v0.1 および `schemas/` の要点

- **ディレクトリ構造**: `factory.yaml` をエントリポイントに、`stages/<name>.md`、`workers/<name>/worker.md`、
  `workers/<name>/skills/**`、`skills/**`（`SKILL.md`）、`automations/<name>/automation.md`、`runners/<name>.yaml`、
  `webhooks/<name>.yaml`、`scorers/<slug>/scorer.md`、
  `benchmarks/<suite-slug>/{suite.yaml,tasks/<task-slug>.yaml}` で構成される。
- **厳格コア＋オープン拡張**: 全 JSON Schema で `additionalProperties: false` を強制しつつ、
  `patternProperties: { "^x-": {} }` のみをランタイム固有拡張として許可している。
- **パス由来 ID と継承規則**:
  - `workers`・`automations`・`runners`・`webhooks` はファイル／ディレクトリ名を正規 ID とする。
  - 継承は `factory.yaml`（`workerDefaults`）→ `worker.md` → `automation.md`、および
    `scorerDefaults` → `scorer.md` の 2 系統に分離される。
  - `model` と `harness` は排他（XOR）、`secrets` / `mcpServers` はマージせず下位層で完全置換（`[]` / `{}` でクリア）。
  - `null` は `model` / `runner` / `networkPolicy` / `harness.type` では「親を継承」、
    `harness.reasoningLevel` / `harness.auth` では「明示クリア」として区別される。
- **承認ゲート（`blueprintGate`）**: 必須は `prompt`・`outputs`、任意で `when`（自然言語条件）。
  `outputs` に期待する応答語彙を定義し、ステージの `to[].when` からゲート名で分岐参照する。
- **ワーカー役割とハーネス認証（`common.schema.json`）**:
  - `workerRole`: `foreman` / `triage` / `spec` / `implement` / `review` / `verify` / `custom` / `null`
  - `harness.type` の例示: `oz`、`claude-code`、`codex`、`gemini`、`pi`
  - `harness.auth`: `source: "secret"`（`secretName` 必須）または `source: "environment"`（`secretName` 禁止）
- **Scorer / Benchmark スキーマ**:
  - `scorer.schema.json`: 必須は `name`・`labels`（2 件以上）・`passingScore`。対象は `workers` / `stages` /
    `scopeMode: task` の排他選択で、`output` は現状 `classification` のみ。
  - `benchmark-suite.schema.json` / `benchmark-task.schema.json`: Suite 必須は `name`、Task 必須は
    `title`・`prompt`・`successCriteria`。`startingRepoRefs` で 40 桁 Git コミット SHA を固定する。

### 仕様（`0.1`）と公式サンプル（`v1alpha1`）の乖離

- `open-factory-spec/schemas/factory.schema.json` は `schemaVersion: "0.1"` を `const` で要求しているが、
  `warp-factory-examples` は全件 `schemaVersion: v1alpha1`、`warp.dev/factories/configuration` の記載は
  `v1alpha2` となっており、Warp 内部仕様からオープン仕様 `0.1` への移行途上にある。
- `warp-factory-examples/.github/workflows/validate.yml` は `open-factory-spec/schemas/` ではなく
  Warp 本体のライブ API（`https://app.warp.dev/api/v1/factory-files/schemas`）に対して検証している。
- 実例ファイル内には `0.1` スキーマと不一致の記述（`auth.source: managedSecret`、`scorer.md` の
  `selfImprovement: true` や必須 `name` 欠落）が残っている。

### `warp-factory-examples` 全 21 サンプルの内訳と第三者実装

- **21 サンプル分類**:
  - Blueprint 基礎（4 件）: `blueprint-linear`、`blueprint-human-gate`、`blueprint-revision-loop`、`warp-default-blueprint`
  - トラッカー／チャット連携（5 件）: `github-assigned-issue`、`jira-to-pr`、`linear-to-pr`、`slack-to-pr`、`common-automations`
  - 開発・レビュー・マルチハーネス（10 件）: `single-repo-quickstart`、`code-review-only`、`sdlc-issue-to-pr`、
    `product-change-implementation`、`monorepo-product`、`related-services`、`ui-verification`、`multi-harness`、
    `self-hosted-worker`、`github-skill`
  - セキュリティ特化（2 件）: `cve-remediation`（唯一の `webhooks/` 実例あり）、`pqc-migration`
- **Scorer 実例（2 サンプル・計 8 本）**: `sdlc-issue-to-pr`（`review-quality`、`task-compliance`）と
  `warp-default-blueprint`（`Code Quality` 等 6 本）。
- **Benchmark 実例（0 件）**: 21 サンプルすべてに `benchmarks/` の実例は含まれておらず、スキーマ定義のみ先行している。
- **第三者実装の有無（2026-12-11 時点）**: GitHub リポジトリ検索および `workerDefaults filename:factory.yaml`
  コード検索では、`warpdotdev` 公式 2 リポジトリ以外に OFS 準拠の第三者ランタイム実装は確認できなかった。
  AlphaSignal 記事の要約欄に第三者ランタイム存在の記述があるものの、記事本文に具体名・URL の裏付けはなく未確認である。

## 現行構成との差分マトリクス

| 領域 | OFS（`open-factory-spec`） | 現行構成（`agents` / `dsh-config` / `policy-guard`） | 差分・ギャップ |
| --- | --- | --- | --- |
| 共通指示・スキル | `skills/`（共通）＋ `workers/<name>/skills/`（個別優先） | `<private-repo-agents>` に `AGENTS.md`・`skills/<name>/SKILL.md`・`skills-archive/` | 3 層アーカイブ運用は現行側が先進的。ワーカー限定スキルの上書き規則は未定義 |
| サブエージェント定義 | `workers/<name>/worker.md`（パス由来 ID、`workerRole`、`spawnableBy`、`harness` XOR `model`） | `agents/<name>.md`（`name` / `description` / `access`）＋ `harness/<name>/`＋ `bin/agents-sync.rs` | `spawnableBy`（呼び出し許可グラフ）や `reasoningLevel` 継承／クリア規約が未整備 |
| スキーマ検証・CI | JSON Schema 2020-12（`schemas/`）＋ `^x-` 拡張＋ `SPEC.md` 不変条件 | `bin/check.rs`（ドリフト検査）＋ `.markdownlint.jsonc`＋ `docs.yml` | フロントマターの機械的 JSON Schema 検証と `x-*` 拡張境界が未整備 |
| クロスハーネス分離 | `examples/multi-harness/` で実装とレビュー分離・自己承認禁止・サイレント代替禁止を宣言 | `.github/workflows/pr-harness-guard.yml`（`Author-Harness:` 検査）＋運用ルール | PR 作成側チェックは現行が CI 強制済み。認証欠損時のサイレント代替禁止宣言は OFS が明快 |
| ガバナンス・承認 | `networkPolicy`（`{}` で全遮断）、`secrets` 名のみ、`gates` | `dsh-config/docs/approval-matrix.md`＋ `policy-guard`（Lean 4＋ Rust＋ `betterleaks`） | 実行時フックと形式検証は現行が圧倒的に強い。egress 語彙と構造化 `gates` 契約は未表現 |
| 評価・ベンチマーク | `scorers/<slug>/scorer.md`＋ `benchmarks/<suite-slug>/`（SHA 固定＋比較マトリクス） | `notes/2026-12-05-harness-behavioral-evals.md`（5 ケース手動定義）のみ | **最大のギャップ**。SHA 固定タスク＋モデル比較マトリクス＋自動採点ループが未構築 |

## 取り込み設計とローカル `dsh` 引き継ぎタスク

### P1: `<private-repo-agents>` への評価・ベンチマーク層追加

- 既存の行動回帰テスト（`notes/2026-12-05-harness-behavioral-evals.md`）を土台に、OFS 準拠の最小サブセットとして
  `benchmarks/`（40 桁 SHA 固定＋ `configurations` 比較マトリクス）と `scorers/`（`labels`・`passingScore`・ルーブリック）
  のテンプレートを追加する。
- `agents/arch-reviewer.md` 等のレビュー観点を `scorers/` の分類基準へ接続し、モデル・ハーネス変更時の劣化を定量比較できるようにする。

### P2: `<private-repo-agents>/bin/check.rs` のスキーマ・不変条件強化

- `agents/*.md` フロントマター用の JSON Schema を追加し、`additionalProperties: false` と `x-dsh` / `x-opencode` / `x-agy`
  拡張名前空間を分離する。
- パス由来 ID の一致、`secrets` 配列に秘密名のみ許可、`spawnableBy` の実在参照チェック、`mcpServers` / `secrets` の
  下位層完全置換ルールを `bin/check.rs` で静的に検証する。

### P3: `dsh-config`・`policy-guard` への契約語彙接続

- `dsh-config/docs/approval-matrix.md` の区分 B（1 回確認）に、OFS `gates` の「必須 `outputs` を満たさない曖昧応答では
  通過させない（Fail-Closed）」原則を明記する。
- `examples/multi-harness/` の「認証欠損時に別ハーネスへサイレント代替しない」原則を、Gemini Task のサイレント Hydrogen
  切替対策と合わせてハーネス運用規約へ組み込む。
- `policy-guard` 将来拡張で `networkPolicy`（`{}` = 全拒否、`allowedHosts` / `deniedHosts` 明示）の語彙を参照する。
