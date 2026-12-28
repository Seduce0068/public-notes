---
type: Note
title: "運用性・手間削減チェックリストとプラン別スケール構成案（Free / Plus / Pro / Enterprise）"
description: "マルチハーネス運用の手作業・ノイズ・設定分散を減らす改善項目と、Google AI Plus（月額725円）など廉価プランを前提にした現実的な構成・捨てる運用を整理する。"
tags:
  - operations
  - operability
  - cost
  - google-ai-plus
  - architecture
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-28T20:22:00+09:00"
status: "draft"
---

## 運用性・めんどくささ削減の優先チェックリスト

セキュリティや機能面の穴が塞がってきた後は、「人が毎回手でさばく回数」と「読む必要のないノイズ」を減らす改善が最も効く。

| 課題 | 起きる手間・ノイズ | 削減アプローチ |
| --- | --- | --- |
| 単独アカウント × branch protection | 同一 GitHub アカウントでは API から承認できず、毎回 UI で手動マージが必要 | 低リスク修正は `CI 全緑 + pr-harness-guard + 別ハーネスコメント証跡` の Minor-Fix Fast-Path へ寄せ、高リスクのみ必須承認を残す |
| 定期ユニットのノイズ失敗 | 通常の SIGTERM（`status=143`）・波及失敗・旧パス・重複バックアップで警告が埋もれる | `SuccessExitStatus=143` 設定、一次原因と波及の分離、退避ファイル整理で「本当に人が見るべき障害」だけ鳴らす |
| 複数リポ間の設定ドリフト | ルールやフックを複数リポジトリへ手で配り直すたびに不整合が発生する | 単一正本（`AGENTS.md` 等）＋1 コマンド同期・SHA 検査に一本化する |
| 依存更新の二重運用 | Dependabot と Renovate が混在し、既存ロックファイルの違反で無関係 PR が一斉失敗する | Renovate 共有プリセットへ一本化し、ベース更新を優先する |
| 共通ワークフローのタグ追従 | 呼び出し側の SHA ピンや `v1` タグ更新が手作業で遅れる | タグ更新＋参照追従を定型化し、非互換変更のみ個別確認する |

## プラン別スケール構成案

2026年12月時点の公開仕様では、**Google AI Plus（日本: 月額725円 / 400GB）** は Gemini アプリで無料版の2倍の枠・Deep Research・Gemini Notebook が使える一方、Antigravity は **週次リセットのみ（5時間リセットなし）** かつ **Gemini Helium / Hydrogen のみ（Neon / Carbon / Claude・クレジット超過利用は非対応）** である。

そのため廉価プランでは「上位プランの運用をそのまま縮小する」のではなく、**モデルの役割分担と運用そのものの引き算** が前提になる。

| 項目 | Free（0円） | Google AI Plus（725円/月） | Google AI Pro（2,900円/月） | Enterprise |
| --- | --- | --- | --- | --- |
| Antigravity 更新周期 | 週次のみ | 週次のみ | 5時間 + 週次上限 | 従量 / 組織契約 |
| Antigravity 主力モデル | Helium / Hydrogen | Helium / Hydrogen | Neon / Carbon / Helium / Hydrogen / Claude | ポリシー準拠モデル |
| 主力コーディング層 | 無料 / 安価 CLI・DSH | 安価 CLI・DSH | DSH + Neon High 併用 | 承認済みハーネス群 |
| レビュー標準 | 1 回確認 + CI | Minor-Fix Fast-Path + CI | リスク階層別（Fast-Path / 3 並列） | SoD 必須 + 監査証跡 |
| ガバナンス最小構成 | GitHub CI + `AGENTS.md` | GitHub CI + 軽量フック | `policy-guard` + 形式検証（重要リポ） | 全層ゲート + Kill Switch |

## 廉価プラン（Google AI Plus 月725円）での 4 層配分

**Antigravity を常時コーディングの主力にしない** のが最大のコツである。

1. **設計・調査・判断層（Google AI Plus）**: Gemini アプリ・Deep Research・Gemini Notebook を「仕様整理・比較調査・方針決定・ドキュメント化」へ集中させる。
2. **実装・定型修正層（安価・無料ハーネス / DSH）**: コード生成、CI 修正、テスト追加、軽微な PR 作成を定額・安価ルートへ寄せる。
3. **別ハーネス確認・切り札層（Antigravity 週次枠）**: Helium / Hydrogen の週次枠は、横断確認や別ハーネス承認など「1 回で効く場面」に温存する。
4. **スポット重タスク層（任意の API 従量）**: Neon / Carbon 級が本当に必要な単発タスクだけ従量 API で補う。

## 廉価プランで「あえて捨てる」運用

- 3 並列 `cross-review` をデフォルトにしない（セキュリティ・認証・公開境界のみ実施する）。
- 5 時間枠がないため、枠回復待ちの複雑なタイマーやクオータ自動スケジューラを持たない（週 1 回のまとめ処理＋随時 DSH 実行へ単純化する）。
- 全リポジトリへ常駐ハブや形式検証を一律導入せず、`betterleaks`・`lint`・`test` と 1 枚の `AGENTS.md` を最小標準にする。
