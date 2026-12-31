---
type: Note
title: "エンタープライズ向け運用・権限分離・監査 Runbook テンプレート"
description: "マルチハーネス運用における職務分離（Author ≠ Reviewer）、RACI、Kill Switch 停止手順、Copilot Enterprise 統制境界、patch-gate 更新審査、監査証跡要件を標準化する。"
tags:
  - enterprise
  - operations
  - runbook
  - audit
  - sod
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-28T18:05:00+09:00"
status: "draft"
---

## 職務分離（Separation of Duties）の原則

AI エージェントによる変更を安全に受け入れるため、**作成権限と承認・マージ権限を同一主体に持たせない**。

- PR 作成者（`Author-Harness`）とレビュー・マージ承認者（`Reviewer-Harness` または人間）を必ず分離する。
- 例外的に人間が緊急対応（Break-Glass）する場合も、事後レビュー Ticket と承認ログを必須とする。
- 自動化ツールが `policy-guard` 等の `deny` を受けた場合、プロンプト指示や権限昇格で回避させず、人間へ引き継ぐ。

## 役割分担（RACI）テンプレート

| 活動 | 開発者 | レビュアー / リード | 情シス / セキュリティ | AI ハーネス |
| --- | --- | --- | --- | --- |
| タスク起票・制約定義 | R / A | C | I | I |
| コード修正・PR 作成 | C | I | I | R |
| クロスハーネス一次レビュー | I | A | I | R（別ハーネス） |
| 本番マージ・リリース判断 | C | R / A | I | I（自己マージ禁止） |
| 権限・Allowlist 変更 | C | C | R / A | I（提案のみ） |
| 上流更新・パッチ昇格 | C | A | R | R（検証実行） |
| 緊急停止（Kill Switch） | R | R | A | — |

（R: 実行責任 / A: 説明責任 / C: 相談 / I: 共有。組織規模に応じて調整する。）

## 緊急停止（Kill Switch）手順テンプレート

暴走・誤操作・認証異常・予期しないクォータ消費を検知した場合、以下の順で停止する。

1. **入口遮断**: ゲートウェイまたは API トークンを無効化し、新規ジョブ投入を止める。
2. **実行中ジョブの停止**: ランナー / コンテナ / ジョブスケジューラ上で対象ジョブを終了させる。
3. **権限の凍結**: 対象 Bot アカウントまたは OAuth クライアントのスコープを剥奪・一時停止する。
4. **影響範囲の確定**: 監査ログ・Git 履歴・CI 実行履歴から、停止時刻までの全変更と外部通信を抽出する。
5. **再開条件の確認**: 原因修正・回帰テスト追加・再発防止ゲート更新後に、セキュリティ担当の承認で再開する。

### GitHub Copilot Enterprise 固有の停止・補完ポイント

- **`managed-settings.json` によるロックダウン**: `.github-private/copilot/managed-settings.json` で
  `permissions.disableBypassPermissionsMode: "disable"`・`allowedMcpServers: []`・`strictKnownMarketplaces: []`
  を適用し、未承認 MCP とバイパスモードを遮断する（通常約 1 時間以内に自動反映、クライアント再起動・
  再サインインで即時反映。Pure JSON を維持し、`serverName` は使わず `serverUrl` / `serverCommand` のみ使用）。
- **1st-party 組み込み MCP サーバーの停止**: 組み込み GitHub MCP 等は `allowedMcpServers` / `deniedMcpServers` の対象外のため、
  全面停止時は Enterprise / Organization の MCP ポリシー（AI Controls）も併せて無効化する。
- **強制対象外クライアント・Actions モードの補完**: Eclipse・Visual Studio（`managed-settings.json` 対象外）、
  JetBrains の一部キー非対応領域、および Cloud Agent（GitHub Actions / BYOR・ARC モード）は、
  社内 egress プロキシ・ARC ランナー停止・Branch Protection（`Author-Harness != Reviewer-Harness`）で確実に止める。

## 上流ツール・プラグイン更新手順（`patch-gate` 連携）

ハーネス本体や依存ツールを更新する場合は、本番環境へ直接反映せず Gate 0–4 を通過させる。

- **Gate 0（静的・来歴確認）**: 配布元・ハッシュ・ライセンス・変更差分を確認する。
- **Gate 1（パッチ適用検証）**: 既存ローカルパッチが衝突なく適用できるか確認する。
- **Gate 2（隔離テスト）**: 本番資格情報のない環境でビルド・単体テスト・最小行動回帰テストを実行する。
- **Gate 3（セキュリティ検査）**: 秘密スキャン・脆弱性監査・権限拡張の有無を確認する。
- **Gate 4（段階昇格・切り戻し確認）**: 1 チーム先行で有効化し、失敗時は旧バージョンへ即時戻す。

## 監査証跡の最低要件

| 記録項目 | 最低保持対象 | 目的 |
| --- | --- | --- |
| 変更単位 | PR 番号、base/head SHA、`Author-Harness`、`Reviewer-Harness` | 職務分離と追跡性の証明 |
| 判定結果 | CI 必須チェック結果、`policy-guard` 判定、承認者・時刻 | ゲート通過の証明 |
| 例外対応 | Break-Glass 理由、承認者、事後レビュー完了日時 | 逸脱管理・内部監査対応 |
| 更新履歴 | `patch-gate` 昇格ログ、ロールバック実施記録 | サプライチェーン管理 |
| 停止訓練 | Kill Switch 訓練日、所要時間、発見課題 | 運用継続性の確認 |

保持期間・暗号化・改ざん防止（WORM 等）は自社の規程・法令要件に従って決定する。
