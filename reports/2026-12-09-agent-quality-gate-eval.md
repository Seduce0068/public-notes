---
type: Report
title: "エージェント品質ゲートと rule/skill eval の環境適用"
description: "software factory 投稿を deterministic gate と eval プロトコルへ変換し、1 repo で検証した結果"
tags:
  - agent-quality
  - evaluation
  - deterministic-gates
resource: "https://x.com/poteto/status/2130046873268334977"
generated:
  by: "dsh-agent"
  at: "2026-12-09T16:55:48+09:00"
verified:
  by: "dsh-agent"
  at: "2026-12-09T17:00:38+09:00"
status: "draft"
---

## 判定

出典は lauren (@poteto) の [software factory 投稿](https://x.com/poteto/status/2130046873268334977) である。
判定は**条件付きで使える**。ベンダー製品や思想としては導入せず、既存ハーネスの
チェックリストとしてのみ採用する。投稿には再現実験の数値が無く、
「software factory」という語も意味が拡散しているため、一般的な効果量は主張しない。

## 環境への変換

| 投稿の原則 | 本環境の対応 | 状態 |
| --- | --- | --- |
| CI / test gate | `repo-deps-update.rs` の test 必須化 | 維持 |
| 秘密検査 | Betterleaks を commit 前に実行 | 維持 |
| policy gate | policy-guard を public push 前に実行 | 維持 |
| rules / skills | 常設前に 1 repo で before / after | 参照へ追加 |
| 死にコード・古い API | ゲート緑の状態で削除 | 方針化 |
| codemod | AST / syntax tree ベースに限定 | 方針化 |
| ベンダー製品 | Orca / Hermes / Freehand は補助・比較対象 | 追加導入しない |

`repo-deps-update.rs` は test 実行が成功した場合だけ `--tests-passed` を policy-guard へ渡す。
Betterleaks と policy-guard の失敗は failures へ積まれ、push 前に停止する。
したがって、テスト・秘密検査・policy 判定は agent の判断ではなく deterministic gate として働く。

## eval プロトコル

ルールまたはスキルを追加・変更する前に、1 repo で次を測る。

| 指標 | 定義 | 今回 |
| --- | --- | --- |
| CI 成功率 | must-pass gate の成功率 | ローカル gate は成功、PR 母数不足のため未計測 |
| revert 件数 | 直近 30 commit の revert | 0 件 / 30 commit |
| token 使用量 | 同一タスクの入力・出力 token | 計測器不足のため未計測 |
| human intervention | 承認・手修正・やり直し | 記録形式が無いため未計測 |
| eval 結果 | 有効・無効の判別 | 既存 gate の維持を確認 |

合格条件は、期待値を弱めない、セキュリティ gate を無効化しない、
revert と手修正が増えない、CI 成功率が下がらないことである。
未計測の指標は「改善した」と書かず、取得手段を用意するまで未計測とする。

## PoC: before

対象 repo は `Policy_discussion_casualconversation` とする。
変更前に次のコマンドを実行した。

```bash
npx markdownlint-cli@0.49.1 -c .markdownlint.jsonc --dot notes/ chats/ adr/ \
  reports/ templates/ README.md AGENTS.md index.md log.md
rust-script scripts/okf-validate.rs
rust-script scripts/okf-index.rs --check
git log -30 --oneline | grep -ciE '^.{0,10}revert|revert:'
```

結果は markdownlint 終了コード 0、OKF validate 82 files OK、index check 終了コード 0、
revert 0 件 / 30 commit であった。

## 適用内容

- `~/.agents/references/harness-codebase-quality.md` に eval プロトコルと採用順序を追加した。
- `~/.agents/references/skills-policy.md` から eval プロトコルへ導線を追加した。
- `<global-agents-md>` と `~/.agents/harness/agy/GEMINI.md` のルーティング表へ
  「ルール・スキル eval・AST codemod 設計時」を追加した。
- 新しい skill は作らず、既存参照ファイルへ吸収した。

## 判断の境界

- 判断を型・lint・test・CI へ移せるものは、散文ルールにしない。
- agent 判断が残る rules / skills だけを eval 対象にする。
- テストを通すための期待値変更、skip、snapshot 一括更新は不合格扱いにする。
- find-and-replace の大量置換は codemod と呼ばず、AST / syntax tree 操作のみを codemod とする。

## 参照

- [software factory 投稿](https://x.com/poteto/status/2130046873268334977)
- `~/.agents/references/harness-codebase-quality.md`
