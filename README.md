# public-notes

汎用的な技術設計・AI エージェント運用・モダナイゼーション・評価ベンチマークの知見を
Open Knowledge Format (OKF) で整理した公開ナレッジベースです。
公開プロジェクト全体の導線は [Seduce0068/showcase](https://github.com/Seduce0068/showcase) を参照してください。

## 構成とエントリーポイント

- [AGENTS.md](./AGENTS.md): コントリビュータ・AI エージェント向け規約（Tier 0 公開境界・OKF 検証手順）
- [index.md](./index.md): 全公開ドキュメントの統合索引
- [adr/](./adr/index.md): 汎用アーキテクチャ決定記録（ADR）
- [notes/](./notes/index.md): 技術調査・設計ノート・チェックリスト
- [reports/](./reports/index.md): LLM / エージェント評価レポート・技術サーベイ
- `templates/`: OKF 準拠ドキュメントテンプレート（ADR / Note / Report / Chat / Postmortem-to-Gate）
- `scripts/`: OKF 検証・インデックス生成・検索・評価集計用の Rust スクリプト

## ローカル検証（OKF）

```bash
rust-script scripts/okf-validate.rs
rust-script scripts/okf-index.rs --check
```

## 公開境界（Tier 0）

本リポジトリには、個人環境固有のログ・ドメイン・秘密情報を除いた公開可能なドキュメントのみを掲載しています（非公開の検討メモ・`chats/` 等は除外）。

## ライセンス

[AGPL-3.0-or-later](./LICENSE)
