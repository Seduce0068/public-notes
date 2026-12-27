---
type: Note
title: "cursor/plugins/pstack 一次ソース監査と選択的チェリーピック導入記録"
description: "Cursor 公式プラグイン集の pstack（v0.15.51 / 3f7f415）を一次ソース監査し、丸ごと導入ではなく選択的チェリーピックで 7 PR を展開した設計判断と Lean v4.37.1 / TLA+ v1.7.4 の実測知見を記録する。"
tags:
  - pstack
  - agent-skills
  - lean4
  - tla-plus
  - patch-gate
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-27T13:26:00+09:00"
status: "draft"
---

## 対象と導入方針

- **対象**: [cursor/plugins/pstack][pstack-src]（`v0.15.51` / commit `3f7f415`, MIT License, Copyright (c) 2026 Lauren Tan）
- **方針**: 丸ごと導入・丸ごとベンダーは行わず（既存 `agents` スキル・`AGENTS.md` 文字数予算・運用ルールと衝突するため）、
  有用な概念・チェックリスト・検証手法のみを MIT 帰属付きで選択的にチェリーピック導入した。

## 導入結果（全 7 PR マージ完了）

| リポジトリ | PR | 内容 |
| :--- | :--- | :--- |
| `<owner>/agents-template` | `#116` / `#118` | `blast-radius` スキル新設（変更前の静的影響範囲調査、MIT 同梱・`THIRD_PARTY_LICENSES.md` 登録） |
| `<owner>/agents-template` | `#117` | `correct` / `encode-lessons` / `no-prose` Step 1–2 を既存リファレンスへ統合 |
| `<owner>/agents-template` | `#119` | `cross-review` に `interrogate` 由来の実行証明ゲート追加・親 `shell` 隔離規定・`review-flow` 同期 |
| `<owner>/agents-template` | `#120` | `references/verification.md` に `benchmark-checklist`（7 問＋報告ルール）追記 |
| `Seduce0068/policy-guard` | `#60` | `lean-toolchain` を Lean `v4.37.1` へ更新（`#print axioms` 継続行折り返し対応を含む） |
| `Seduce0068/policy-guard` | `#61` | `lean_action_ci.yml` に Able-to-Fail Lean ミューテーション検査を追加 |
| `Seduce0068/patch-gate` | `#39` | `patchsets/pstack-statechart-latest` 新設（Lean `v4.37.1` 専用パッチ・生成ミラー・実機再生成済み `lean-corpus`） |

## 技術的実測知見（Lean v4.37.1 と TLA+ v1.8.0）

1. **Lean `v4.37.1` 互換性と差分**:
   - `pstack/statechart` の `Extract.lean` は Lean `v4.37.1` 上で無修正動作する。
   - Lean `v4.37.1` では `omega` を含む証明の標準公理に `Classical.choice` が加わるため、`lean-corpus` の 4 ケース
     （`Clean` / `EquationArms` / `InlineSubproof` / `Mutual`）は実出力での golden 再生成が必須だった
     （再生成後 `lean-live.test.ts` 18/18 PASS）。
   - `policy-guard` 側では `#print axioms` が長い定理名で先頭空白の継続行に折り返すようになったため、
     CI の `audit_axioms` に継続行展開と定理名アンカー検証を導入した。
2. **TLA+ `v1.8.0` の破壊的変更と `v1.7.4` 据え置き判断**:
   - 公式 `tla2tools.jar v1.8.0` 実測では、SANY の XML 構造変更により `frontends/spec.ts:70`（`readSany`）がクラッシュし、
     SANY エラー終了コード変化（`1` → `2`）や TLC ラベル変化で 50 件中 7 件の corpus テストが失敗した（`v1.7.4` では全件通過）。
   - SANY パーサー本体の独自フォーク改修は `patch-gate` の「最小差分・早期リタイア」原則に反するため、
     TLA+ は上流互換の `v1.7.4` 据え置きとし、パッチを Lean `v4.37.1` 専用にスコープした。

[pstack-src]: https://github.com/cursor/plugins/tree/3f7f415/pstack
