---
type: Note
title: "エンタープライズ規模別リファレンス構成と 2026〜2027 年統制アップデート"
description: "組織規模 4 段階（Tier S〜XL）ごとの採用コンポーネント・境界設計・導入順と、2026〜2027 年の最新ツール統制・FinOps・日本規制要件を整理する。"
tags:
  - enterprise
  - architecture
  - copilot
  - governance
  - finops
visibility: public
generated:
  by: "gemini-task"
  at: "2027-01-02T22:45:00+09:00"
status: "draft"
---

## 位置づけ

既存の [エンタープライズ向けリファレンス構成案 3 パターン](./2026-12-28-enterprise-reference-architectures.md)
（クラウド中心 / ハイブリッド / 完全閉域）を **組織規模（人数・運用体制）** の軸で補完し、
2026〜2027 年にかけて標準化されたエンタープライズ AI コーディングエージェント統制の最新論点をまとめる。

## 企業規模別リファレンス構成（4 段階）

| 規模帯 | 採用する公開資産 | 差し替え・追加が必須の境界 | 導入順序（Phase 0→3） | 最小運用人数・主な地雷 |
| --- | --- | --- | --- | --- |
| **Tier S: 〜50 名**（スタートアップ・専任情シスなし） | `agents-template`（`examples/starter/`・`bin/check-routes.rs`）、`workflows`（`secret-gates.yml`・`repo-hygiene.yml`）、`policy-guard` | 共有メモリはローカル MCP に留め、`memory-mcp-template` の全社単一グラフ運用は避ける | 0: `secret-gates.yml` → 1: `agents-template` 配布 → 2: `repo-hygiene.yml` → 3: 破壊操作のみ `policy-guard` | 0.2〜0.5 名（兼任）。`Author-Harness` 既定一覧に `copilot` 未登録のため Copilot PR 起票前に許可トークン調整が必要 |
| **Tier M: 50〜500 名**（中堅・IDE 混在・IdP/MDM 導入済） | Tier S ＋ `agents-template/harness/copilot/`（`build-copilot.rs --managed-settings`）、`windows-auto-update-template`、`linux-auto-update-template` | `memory-mcp-template` は単一 Durable Object でテナント分離がないため、50 名超・NDA 案件混在時は事業部単位インスタンス分割またはテナント分離実装を必須とする。`agent-pull.rs` は `AGENT_PULL_NTFY_BASE_URL` 未設定（外部通知無効）または社内エンドポイント指定で運用 | 0: CI ゲート標準化 → 1: `.github-private/copilot/managed-settings.json` 配備 → 2: IDE 混在向け指示配布 → 3: 自動更新を社内ミラー向きに展開 | 1〜2 名。Eclipse / Visual Studio は `managed-settings.json` 対象外、JetBrains は `AGENTS.md` 非読込のため CI 強制が必須 |
| **Tier L: 500〜5,000 名**（大企業・複数事業部・EMU/BYOR 併用） | Tier M ＋ `policy-guard`（Lean 4 定理ゲート＋監査 JSONL）、`knowledge`（OKF 知識バンドル） | BYOR（ARC / self-hosted runner）時は Copilot 組み込み Agent firewall 非互換のため自社 FW・ephemeral 隔離へ置換。監査 JSONL と GitHub Audit Log を SIEM へ集約 | 0: 事業部単位 Org / Rulesets 設計 → 1: 監査ログの SIEM 収集 → 2: BYOR egress 隔離と ephemeral 化 → 3: 事業部別 OKF 知識バンドル運用 | 3〜5 名。`allowedMcpServers` を省略すると全許可になるため空配列 `[]` 維持と検証器チェックが必須 |
| **Tier XL: 5,000 名超・高規制**（金融・医療・官公庁・閉域） | `policy-guard`（形式検証コア・std-only Rust）、`agents-template`（オフライン構成図）、`knowledge`（完全ローカル） | 外部 `uses:` 参照・Cloudflare Workers 系（`memory-mcp-template`）・外部パッケージ自動更新をすべて閉域ミラーと社内署名ビルドへ置換 | 0: 閉域ミラーとオフライン `rustc` / `lake` 基盤 → 1: 監査ログ改ざん検知・長期保管 → 2: EDR/WDAC 署名済みバイナリ配布 → 3: 定期定理・ルール監査 | 6 名以上（基盤＋監査分離）。未署名 `.ps1` や `-ExecutionPolicy Bypass` は EDR/WDAC でブロックされる前提で設計 |

## 2026〜2027 年の最新エンタープライズ統制アップデート（5 論点）

### 1. GitHub Copilot の新機能既定ポリシー固定と AI Credits 上限管理

- **新機能の既定有効化を抑止**: GitHub Enterprise / Organization の AI Controls にある
  `Default policy for new features` は未設定の GA 機能（クライアント機能・Code Review・MCP ポリシー）に適用される。
  事前審査を要する企業では **`Disabled`** に固定し、個別審査後に開放する運用を標準とする
  （参照: [Copilot default availability][gh-default]）。
- **AI Credits 従量制と Spending Cap**: トークン消費ベース課金下では、非対話 CLI や Cloud Agent が予算を急消費する。
  上限超過時のブロック（Spending Cap）とアラート閾値（75% / 90% / 100%）を事前に設定し、
  廃止モデル名のハードコードを避けて CI で検知できる構成にする。

### 2. MCP 統制はカスタム Registry ではなく `managed-settings.json` の Allowlist で強制する

- GitHub Copilot のエンタープライズ運用では、MDM 等で配布する `managed-settings.json` の
  `allowedMcpServers` / `deniedMcpServers`（および Copilot CLI の `allowManagedMcpServersOnly`）を一次境界とする
  （参照: [Enterprise managed settings][gh-managed]、[MCP server allowlist][gh-mcp-allowlist]）。
- 名前・ID 照合のみのカタログ／レジストリ機構はアクセス制御境界として過信せず、
  端末側の Allowlist とネットワーク層の egress 制限を併用する。

### 3. 3P クラウド（Bedrock / Vertex AI / Foundry）や AI Gateway 経由時の管理設定バイパス対策

- Claude Code を AWS Bedrock・Google Vertex AI・Microsoft Foundry などの 3P クラウドや
  独自 AI Gateway 経由で利用する場合、ベンダー管理コンソールの Server-managed settings だけに依存すると
  端末統制が届かない経路が生じる（参照: [Server-managed settings][claude-server]、[All settings][claude-settings]）。
- 3P クラウドや社内 AI Gateway を採用する場合は、クラウド IAM とあわせて必ず MDM 経由で
  システムパスの `managed-settings.json`（許可モデル・サンドボックス強制・フック制限）を端末へ直接配布する。

### 4. クラウド実行型エージェントのフック盲点と外部 CI ゲート必須化

- サーバー側で並列実行されるクラウドエージェントやクラウドスレッドでは、
  リポジトリ内のローカル設定フックや端末向け `managed-settings.json` の一部が適用されないケースがある。
- セキュリティと職務分離（SoD）の最終防衛線は端末フックではなく、
  **GitHub Org Rulesets・保護ブランチ必須 CI・独立レビュアー（別ハーネスまたは人間）による PR 承認** へ置く。

### 5. DORA 5 指標（Deployment Rework Rate）と日本規制基準への対応

- **バッチサイズ肥大化と安定性低下の検知**: DORA は従来の 4 指標に 5 つ目の指標として
  **Deployment Rework Rate**（障害対応などの計画外デプロイ比率）を加えた 5 指標モデルを採用している
  （参照: [DORA metrics][dora-metrics]、[DORA metrics history][dora-history]）。
  AI 生成量や補完受入率だけでなく、PR バッチサイズ・レビュー待ち時間・Change Fail Rate・
  Deployment Rework Rate を対で計測する。
- **日本企業・規制業種の参照基準**:
  - 経済産業省・総務省「[AI事業者ガイドライン（第1.2版）][meti-ai-v12]」（2026 年 3 月 31 日公表）:
    AI 利用者を含む 3 主体別のリスクベース・ガバナンスとチェックリスト（別添 7）への適合。
  - 金融庁「[AIディスカッションペーパー（第1.1版）][fsa-aidp-v11]」（2026 年 3 月 3 日公表）:
    3 線モデル、入力制限・出力検証、モデル・インベントリー管理、およびエージェントの権限正当性・責任分界の明確化。
  - FISC「金融機関等コンピュータシステムの安全対策基準・解説書（第 14 版）」:
    自動化プロセスを含む操作証跡の保全、開発・本番分離、レビュー統制を前提に SIEM 転送と長期保管を設計する。

[gh-default]: https://docs.github.com/en/copilot/concepts/enterprise/default-availability
[gh-managed]: https://docs.github.com/en/copilot/reference/enterprise-administrators/enterprise-managed-settings
[gh-mcp-allowlist]: https://docs.github.com/en/copilot/how-tos/administer-copilot/manage-mcp-usage/configure-enterprise-allowlist
[claude-server]: https://code.claude.com/docs/en/server-managed-settings
[claude-settings]: https://code.claude.com/docs/en/settings-reference
[dora-metrics]: https://dora.dev/guides/dora-metrics/
[dora-history]: https://dora.dev/insights/dora-metrics-history/
[meti-ai-v12]: https://www.meti.go.jp/shingikai/mono_info_service/ai_shakai_jisso/20260331_report.html
[fsa-aidp-v11]: https://www.fsa.go.jp/news/r7/sonota/20260303/aidp.html
