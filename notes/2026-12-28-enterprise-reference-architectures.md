---
type: Note
title: "エンタープライズ向けリファレンス構成案 3 パターン"
description: "小規模クラウド中心・中規模ハイブリッド/閉域VPN・高規制完全閉域/ローカルLLM併用の 3 パターンと、Copilot Enterprise × IDE 混在環境の境界設計を比較する。"
tags:
  - enterprise
  - architecture
  - security
  - hybrid
  - air-gapped
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-28T18:05:00+09:00"
status: "draft"
---

## 選定マトリクス

| 観点 | パターン A: 小規模・クラウド中心 | パターン B: 中規模・ハイブリッド / VPN | パターン C: 高規制・完全閉域 |
| --- | --- | --- | --- |
| 想定組織 | スタートアップ・1〜2 チーム | 事業部単位・情シス統制あり | 金融・医療・官公庁・重要インフラ |
| 情報区分 | Tier 0〜1（非個人情報中心） | Tier 0〜2（社内機密・一部顧客関連） | Tier 2〜厳格規制データ（外部送信不可） |
| IdP / 認証 | SaaS OIDC / パスキー | Entra ID / Okta 等と SAML/OIDC 連携 | オンプレ IdP（OIDC）+ mTLS / 物理鍵 |
| ネットワーク | TLS + ゼロトラストプロキシ | 社内 VPN / Private Link + 許可リスト | エアギャップ / 社内閉域網のみ |
| SCM / CI | GitHub.com + 共通 `workflows` | GHES / GitLab + 閉域自前ランナー | 閉域 Git + 隔離ビルドランナー |
| LLM 実行先 | 商用 API / マネージドエージェント | 契約済みリージョン固定 API + 社内ゲートウェイ | オンプレ推論基盤（ローカル LLM） |
| 強制ゲート | Branch Protection + 秘密スキャン | `policy-guard` + `patch-gate` + SIEM 連携 | 全層 fail-closed + 物理承認・監査証跡固定 |

## パターン A: 小規模・クラウド中心

最速で価値を検証するための最小構成。管理・電源保守を自前で抱えず、SaaS の権限管理と
リポジトリの保護ルールを中心に組み立てる。

```mermaid
flowchart LR
  Dev["開発者 / 管理者"] --> SCM["GitHub.com (Branch Protection)"]
  Agent["AI ハーネス (Author)"] --> PR["Pull Request"]
  PR --> CI["共通 workflows (Lint / Secret / Test)"]
  CI --> Rev["別ハーネス / 人間 (Reviewer)"]
  Rev --> SCM
```

- **向いている場面**: PoC、公開テンプレート検証、社内ツール・少人数チーム。
- **最低限の統制**: 自己マージ禁止、秘密スキャン必須化、API キーの短命化またはプロジェクト分離。
- **主な参照先**: `agents-template` / `workflows` / `policy-guard`。

## パターン B: 中規模・ハイブリッド / VPN

社内機密コード・既存システムと安全に連携する標準的な企業構成。
AI ハーネスへの到達経路をゲートウェイへ一本化し、すべてのツール呼び出しと変更履歴を監査基盤へ集約する。

```mermaid
flowchart LR
  User["開発者 / 承認者"] --> IdP["企業 IdP (Entra ID / Okta)"]
  IdP --> GW["MCP / API ゲートウェイ"]
  GW --> Guard["policy-guard (決定論検証)"]
  Guard --> Runner["閉域自前ランナー / ワークスペース"]
  Runner --> SCM["GHES / GitLab"]
  Runner --> SIEM["監査ログ / SIEM"]
```

- **向いている場面**: 既存 SaaS IdP を活かしつつ、ソースコードや CI 実行を閉域側に置きたい組織。
- **設計ポイント**:
  - 実行権限（`workspace-write` 相当）と承認・マージ権限を物理的・論理的に分離する。
  - 上流アップデート（ハーネス本体・プラグイン）は `patch-gate`（Gate 0–4）で事前検証してから昇格する。
  - リージョン固定 API・データ保持ゼロ設定・秘密情報マスクをゲートウェイ層で強制する。
- **主な参照先**: `passkey-gateway-template`（概念参考）、`pc-bridge-mcp-template`、`agent-hub-template`、`patch-gate`。

## パターン C: 高規制・完全閉域（ローカル LLM 併用）

外部クラウドへのデータ持ち出しが認められない領域向け。
外部インターネットから隔離された環境で、推論基盤・リポジトリ・パッケージミラー・監査保管庫を完結させる。

```mermaid
flowchart TB
  subgraph AirGap["閉域ネットワーク (外部送信なし)"]
    Admin["承認者 (物理セキュリティキー)"] --> LocalIdP["閉域 IdP"]
    LocalIdP --> LocalGW["ポリシー検証ゲートウェイ"]
    LocalGW --> LocalLLM["オンプレ推論サーバ"]
    LocalGW --> LocalRunner["隔離ビルド / テストランナー"]
    LocalRunner --> Mirror["内部ミラー / patch-gate 審査済み資産"]
    LocalRunner --> Audit["改ざん防止監査ストレージ"]
  end
```

- **向いている場面**: 個人情報・防衛・医療・基幹系など、契約上・法令上外部送信が禁止される業務。
- **設計ポイント**:
  - 外部更新資産はオフライン媒体または一方向ゲート経由で持ち込み、署名検証と `patch-gate` を必須とする。
  - モデル精度が商用最上位より落ちる前提で、形式検証・テスト・決定論的静的解析（`policy-guard`）の比重を高める。
  - 障害・暴走時の即時遮断（Kill Switch）はネットワーク層とプロセス層の両方に用意する。

## IDE 混在環境（Copilot Enterprise × VS Code / JetBrains / Eclipse / Visual Studio）の適用ポイント

パターン B（ハイブリッド）およびパターン C（閉域・Java 等のレガシー現場）で IDE が混在する場合は、
クライアント差分を前提に以下の境界を固定する。

- **共通指示の一本化**: 全 IDE で共通読込される `.github/copilot-instructions.md` を最小ベースラインとし、
  `agents-template` の `bin/build-copilot.rs` で決定論生成する
  （Eclipse 非対応の `applyTo` や `SKILL.md` へ必須ガードを逃がさない）。
- **BYOR（Self-Hosted Runner / ARC）と Cloud Agent の境界**: ARC 等の self-hosted runner（Ubuntu x64 / Windows 64-bit）は
  GitHub Actions モード専用かつ Copilot 組み込み Agent firewall と非互換のため、リポジトリ側で組み込み firewall を無効化したうえで、
  egress 制御・ephemeral 隔離・監査ログ保全を自社 FW および ARC 基盤側で代替する。
- **Eclipse / Visual Studio の補完**: `managed-settings.json` の強制対象外のため、
  Checkstyle / Spotless / Maven・Gradle 等のビルドツール検証、社内プロキシ、および PR 時の共通 `workflows`（秘密スキャン・職務分離）を必須化する。

## パターン移行の判断基準

最初からパターン C を目指すと導入コストと保守負荷が過大になる。
データ区分ごとに **非機密は A、社内機密は B、外部送信不可のみ C** とハイブリッド配置する構成が現実的。

組織規模（〜50 / 50〜500 / 500〜5,000 / 5,000 名超）ごとの具体的な採用コンポーネントと
2026〜2027 年の最新統制論点（AI Credits・MCP Allowlist・3P クラウド MDM・DORA 5 指標・日本規制）は
[エンタープライズ規模別リファレンス構成と 2026〜2027 年統制アップデート](./2027-01-02-enterprise-scale-tiers-and-2026-governance-updates.md)
を参照する。
