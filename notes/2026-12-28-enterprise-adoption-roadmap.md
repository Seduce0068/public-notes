---
type: Note
title: "エンタープライズ向けマルチハーネス導入・段階ロードマップ"
description: "公開テンプレート群を企業環境へ段階導入する際の Phase 0〜3 ロードマップ、各フェーズの Go/No-Go 基準、ライセンス確認の論点を整理する。"
tags:
  - enterprise
  - adoption
  - roadmap
  - governance
  - multi-harness
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-28T18:05:00+09:00"
status: "draft"
---

## 位置づけと前提

本ノートは、公開テンプレート群（`agents-template` / `policy-guard` / `patch-gate` / `workflows` /
`agent-hub-template` 等）を企業・組織へ導入する際の標準ステップを示す。
個人運用例をそのまま持ち込むのではなく、自社の IdP・ネットワーク・秘密管理・監査基盤へ差し替えながら
段階的に統制を広げる構成を前提とする。

関連テンプレート:

- [リファレンス構成案 3 パターン](./2026-12-28-enterprise-reference-architectures.md)
- [既存企業基盤への差し替えマップ](./2026-12-28-enterprise-component-mapping.md)
- [運用・権限分離・監査 Runbook テンプレ](./2026-12-28-enterprise-operations-and-sod-runbook.md)
- [導入前チェックリスト＆稟議シート雛形](./2026-12-28-enterprise-checklist-and-approval-template.md)

## ライセンス・法務の先行確認

本エコシステムはリポジトリごとにライセンスが異なる（主に `AGPL-3.0-or-later`、`patch-gate` 等は MIT）。
コードやテンプレートを複製・改変・社内配布または外部提供する前に、各リポジトリの `LICENSE` を確認する。

- **社内利用のみの場合**: 社内ネットワーク内での運用や改変版の利用について、法務・ライセンス部門の方針を確認する。
- **外部提供・SaaS 化・顧客配布の場合**: AGPL-3.0 のソース公開義務の対象範囲を必ず専門家に確認する。
- **設計思想・チェックリストのみの参考**: コードや文面を直接流用せず、自社要件で独自実装・独自文書化する運用が安全。

（本節は法的助言ではない。個別の利用可否は法務担当または専門家に確認すること。）

## 段階導入ロードマップ（Phase 0〜3）

| フェーズ | 期間目安 | 対象範囲 | 主な導入物 | 権限境界 |
| --- | --- | --- | --- | --- |
| Phase 0: 検証 | 1〜2 週間 | サンドボックス 1 リポ | `AGENTS.md` 規約、読み取り専用レビュー | 本番・秘密情報なし、Push 不可 |
| Phase 1: パイロット | 2〜4 週間 | 1 チーム（2〜5 名） | `workflows`（秘密スキャン・Lint・CI ゲート）、`agents-template` の `harness/copilot/`（`.github/copilot-instructions.md` 生成） | PR 作成まで可、マージは人間承認 |
| Phase 2: 統制確立 | 1〜2 か月 | 1 事業部 / 主要リポ | `policy-guard`、クロスハーネス分離、`patch-gate`、`managed-settings.json` ベースライン | 自動実行は分離権限、自己マージ禁止 |
| Phase 3: 全社展開 | 四半期単位 | 複数部門・規制対象 | 差し替え基盤（OIDC/閉域/SIEM）、IDE 混在統制、監査ログ保全 | 役割別 RACI・例外承認・定期棚卸し |

## 各フェーズの Go/No-Go 基準

### Phase 0 → Phase 1

- 持ち込み禁止データ（顧客情報・認証情報・未公開ソース範囲）が文書化されている。
- テスト用リポジトリで秘密スキャンと基本 CI ゲートが誤検知なく通る。
- 停止手順（Kill Switch）を運用担当者が実演確認済み。

### Phase 1 → Phase 2

- PR ごとに `Author-Harness` と `Reviewer-Harness` の記録習慣が定着している。
- 重大な秘密情報漏えい・無断マージ・意図しない破壊操作が 0 件である。
- 1 タスクあたりのコスト・レビュー往復回数・CI 待ち時間が計測できている。
- 利用中の全 IDE（VS Code / JetBrains / Eclipse / Visual Studio 等）で `.github/copilot-instructions.md` と CI ゲートの動作差異を確認済みである。

### Phase 2 → Phase 3

- `policy-guard` 等による決定論的ブロックが、権限逸脱テストで fail-closed に動作する。
- 上流ツール更新時の `patch-gate`（Gate 0–4）手順とロールバック訓練が完了している。
- 監査ログの保持期間・閲覧権限・改ざん防止要件がセキュリティ部門の承認を得ている。

## 初期に避けるべきアンチパターン

- **初日から全社権限・本番認証情報を渡す**: まず読み取り専用・非機密リポで検証する。
- **個人環境スクリプトの丸コピー**: パス・ドメイン・サービス前提は中立プレースホルダへ置換する。
- **プロンプト指示だけで安全性を担保する**: 禁止事項は CI・Branch Protection・`policy-guard` 等の決定論ゲートへ落とす。
- **IDE 側設定だけで統制を完結させる**: `managed-settings.json` 対象外クライアント
  （Eclipse / Visual Studio）や Cloud Actions / BYOR の境界を前提にサーバー側・CI 側で補完する。
