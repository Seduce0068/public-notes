---
type: Note
title: "エンタープライズ導入向け 既存基盤への差し替えマップ"
description: "公開テンプレート群のコンポーネントを、企業の既存 IdP・ネットワーク・SCM/CI・秘密管理・監視基盤・Copilot Enterprise/IDE 環境へ差し替える対応表を整理する。"
tags:
  - enterprise
  - integration
  - mapping
  - infrastructure
  - security
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-28T18:05:00+09:00"
status: "draft"
---

## 差し替えの基本原則

公開テンプレートは個人環境でも再現できる最小 OSS 構成で組まれているが、
企業導入では **「すでに社内承認・監視・SLA が付いている既存基盤を優先採用する」** のが原則である。
特に認証・ネットワーク・秘密保管・ログ保全を新規自前運用すると保守負担が跳ね上がるため、
必ず差し替え可否を先に検討する。

## 領域別コンポーネント対応表

| 領域 | 公開テンプレートの標準要素 | 企業導入での推奨差し替え先 | 差し替え時の確認点 |
| --- | --- | --- | --- |
| IdP / SSO | `pocket-id-template`（Pocket ID） | Microsoft Entra ID / Okta / Keycloak | OIDC/SAML 連携、MFA 必須、退職時の即時失効 |
| 開発クライアント / AI 基盤 | `agents-template`（`harness/copilot/`・`bin/build-copilot.rs` は順次同期予定） | GitHub Copilot Enterprise（VS Code / JetBrains / Eclipse / Visual Studio） | `managed-settings.json` 対象外 IDE の CI・プロキシ補完 |
| ゲートウェイ / 境界 | `passkey-gateway-template`（CF Tunnel + Caddy） | 社内リバースプロキシ / Private Link / ZTNA | TLS 終端、クライアント認証、到達範囲の最小化 |
| リモート操作・MCP | `pc-bridge-mcp-template` | 承認済み社内 MCP ゲートウェイ / bastion | 操作 allowlist、TTL 付きトークン、全コマンド監査 |
| 共有メモリ・知識 | `memory-mcp-template` / `muse-hub-template` | 社内 Wiki / 閉域ベクター DB / 暗号化 RDB | 情報区分（Tier）ごとの隔離、保持期間、削除権 |
| SCM / CI | GitHub.com + `workflows` | GitHub Enterprise Server / GitLab / Azure DevOps | SHA ピン相当の固定、self-hosted/隔離ランナー |
| 秘密情報スキャン | `betterleaks`（`secret-gates`） | 社内標準シークレットスキャン（GHAS 等） | pre-push と CI の二段化、誤検知 allowlist 審査 |
| 秘密情報管理 | 環境変数ファイル / ローカル Vault | AWS Secrets Manager / Azure Key Vault / HashiCorp Vault | 静的キー排除、自動ローテーション、取得監査 |
| 決定論ガード | `policy-guard`（Lean 4 + Rust） | 同ツールの社内ビルド（または同等ルールエンジン） | fail-closed 動作、例外許可の承認記録 |
| 上流更新審査 | `patch-gate`（Gate 0–4） | 同ツール + 内部アーティファクトリポジトリ | 署名・ハッシュ検証、ロールバック手順 |
| 定期実行・監視 | `systemd` timer / `agent-hub-template` | Kubernetes CronJob / ECS / 社内ジョブ基盤 + SIEM | アラート発報先、実行タイムアウト、死活監視 |
| OS 更新管理 | `linux-auto-update-template` | MDM / Ansible / WSUS / 社内パッチ管理基盤 | 変更凍結期間、段階ロールアウト |

## IDE 混在環境（GitHub Copilot Enterprise × VS Code / JetBrains / Eclipse / Visual Studio）の統制境界

企業現場では VS Code・JetBrains IDEs・Eclipse・Visual Studio が混在する。
GitHub Copilot Enterprise の統制機能はクライアントごとに適用範囲が異なるため、
**IDE 設定だけでセキュリティ境界を完結させず、サーバー側・CI ゲートを最終防衛線とする**。

| クライアント | `managed-settings.json` | 指示ファイル読込 | 主な非対応・補完方針 |
| --- | --- | --- | --- |
| VS Code / Copilot CLI / Copilot app | 対応 | `.github/copilot-instructions.md` + `AGENTS.md`（結合読込） | 基準クライアント。二重注入を避けるため正本を一本化 |
| JetBrains IDEs | 一部対応 | `.github/copilot-instructions.md`（ローカル Chat は `AGENTS.md` 非読込） | `permissions.deny`/`ask`/`allow`・`sandbox`・`forceRemoteSettingsRefresh`・`model` 非対応、`SKILL.md` は Preview |
| Eclipse | **対象外** | `.github/copilot-instructions.md`（ローカル Chat は `AGENTS.md` 非読込） | `applyTo`（`*.instructions.md`）・`SKILL.md`・Prompt files・Code review 非対応。静的解析と CI ゲートへオフロード |
| Visual Studio | **対象外** | `.github/copilot-instructions.md`（ローカル Chat は `AGENTS.md` 非読込） | Enterprise Policies UI・社内プロキシ・CI ゲートで補完 |
| Cloud Agent（GitHub Actions） | 一部のみ | `.github/copilot-instructions.md` + `AGENTS.md`（結合読込） | `disableBypassPermissionsMode`・`allowedMcpServers`・`deniedMcpServers`・`telemetry`・`sandbox` 非対応。BYOR（ARC / self-hosted runner）は組み込み Agent firewall と非互換のため自社 FW 側で制御 |

- **最小セキュア雛形**: `agents-template` へ同期予定の `harness/copilot/managed-settings.example.json`
  （Pure JSON・RFC 2606 `.example.invalid` URL）を `.github-private/copilot/managed-settings.json` へ展開する。
- **`allowedMcpServers` の省略禁止**: 省略すると全許可（deny のみ適用）になるため、既定遮断には必ず
  空配列 `[]` を明記し、`serverName`（表示名）ではなく `serverUrl` または `serverCommand` のみで制限する。
- **指示ファイルの決定論投影**: `agents-template` へ同期予定の `bin/build-copilot.rs` で
  `AGENTS.md`（共有コア）と `harness/copilot/overlay.md` から単一の `.github/copilot-instructions.md`
  を生成し（`--agents-home . --out <repo>/.github/copilot-instructions.md`）、`--check` でドリフトを検知する。

## 差し替えを急がなくてよい要素

- **規約・スキル定義（`agents-template` の `AGENTS.md` / `SKILL.md`、`harness/copilot/` は順次同期予定）**:
  ツール非依存の Markdown 資産のため、そのまま自社ルールへ書き換えて流用しやすい。
- **OKF 形式の記録・ADR（`public-notes` 方式）**:
  既存の Git リポジトリへそのまま配置でき、特定 SaaS にロックインされない。
- **検証スクリプト群（決定論的チェック）**:
  依存ゼロ Rust バイナリとしてビルドすれば、閉域・Windows・Linux 間で再現性を保ちやすい。

## プレースホルダ表記ルール

企業内ドキュメントやテンプレートを展開する際は、個人環境名や実ホスト名を残さず
以下のプレースホルダで統一する。

- `<idp-endpoint>`: 企業 IdP の発行元 URL
- `<ci-runner-label>`: 承認済み CI ランナーラベル
- `<secret-store>`: 社内秘密情報保管サービス
- `<siem-endpoint>`: 監査ログ集約先
- `<artifact-registry>`: 内部ミラー・パッケージレジストリ
- `https://otel-collector.example.invalid`: JSON 設定例で有効な URL 構文が必須な場合の RFC 2606 プレースホルダ
