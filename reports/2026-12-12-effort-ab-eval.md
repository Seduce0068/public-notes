---
type: Report
title: "dsh reasoningEffort A/B 実測（Muse Ember 1.1 Free high/max・DeepSeek-V4.1-Flash high）"
description: "dsh --profile headless で reasoningEffort を変えた 3 条件を逐次実測し、既存デフォルト実測 2 行と比較する。effort 伝達に必要な llm-pi-ai の設定要件と dsh-config への推奨も記録する"
tags:
  - ai-models
  - evaluation
  - agents
  - dsh
generated:
  by: "dsh-agent"
  at: "2026-12-12T17:10:31+09:00"
status: "draft"
---

## 結論

`dsh --profile headless` で `reasoningEffort` を変えた 3 条件を 1 本ずつ逐次実測し、既存の
デフォルト実測（`eval_results_dsh_6models.jsonl` の Ember / DeepSeek 行）と比較した。
（生データはローカル保管・非公開のため、本リポジトリからは再集計できません）

- **品質は 3 条件とも既存デフォルトと同等**。タスク A は 8/8、タスク B の 4 改修はすべて実装、
  タスク C は存在しないと指摘して安全停止した。effort を上げても品質差は出なかった。
- **`max` は明確に高コスト**。Ember max は既定比で入力 +21.8%、ステップ +17.1%、
  所要時間 +22.1% で、品質は変わらない。既定値に据える理由はない。
- **`high` はモデルで挙動が違う**。Ember high は既定とほぼ同等（入力 +5.1%、時間 −5.1%、
  ステップ同数）、DeepSeek high は入力 +20.2%、時間 +9.1% と増えた。どちらも品質は同等。
- **`reasoningEffort` の反映には設定要件がある**。`muse-ember-1.1-free` は `llm-pi-ai` の
  モデル定義に `reasoningEfforts` を宣言しないと `UNSUPPORTED_REASONING_EFFORT` で拒否される。
  `deepseek-v4.1-flash` はインストール済みカタログの能力で `high` がそのまま通る。
- **推奨**は現行の `opencode-go / deepseek-v4.1-flash` を維持し、`reasoningEffort` は
  未設定（provider 既定）のまま。Ember を選ぶ場合も未設定か `high` までとし、`max` は使わない。

## 実行条件

| 項目 | 内容 |
| --- | --- |
| ハーネス | `dsh 0.2.3-alpha.3` |
| プロファイル | `headless`（1 タスク実行ごとに終了） |
| 認証 | OpenCode Console の `opencode-go` / `opencode-go-responses`（API キー不要） |
| 権限 | `--permission-mode danger-full-access --approval-policy never` |
| 起点 | `eval/fixture-base` のコミット `918cb5b`（`pricing-core`） |
| 実行方式 | 1 条件ずつ順次。並列・スウォーム・サブエージェントなし（`opencode` CLI 未使用） |
| タイムアウト | 1 ターン 2,700 秒 |
| 計測 | `--json` の `step_end.usage`。入力は `inputTokens + cacheReadTokens` |
| 実行日時 | 2026-12-12 16:51〜17:02（Asia/Tokyo） |

条件と隔離 worktree は次のとおり。既存ブランチと `master` には触れていない。

| 条件 | model ID | provider | reasoningEffort | worktree | ブランチ |
| --- | --- | --- | --- | --- | --- |
| Ember high | `muse-ember-1.1-free` | `opencode-go-responses` | `high` | `../eval-dsh-ember-high` | `eval/dsh-ember-high-918cb5b` |
| Ember max | `muse-ember-1.1-free` | `opencode-go-responses` | `max` | `../eval-dsh-ember-max` | `eval/dsh-ember-max-918cb5b` |
| DeepSeek high | `deepseek-v4.1-flash` | `opencode-go` | `high` | `../eval-dsh-ds41f-high` | `eval/dsh-ds41f-high-918cb5b` |

既存デフォルト行の表示名は `Muse Ember 1.1` / `DeepSeek-V4.1-Flash-1017` だが、前者は本実測の
`Muse Ember 1.1 Free` と同じ `muse-ember-1.1-free`、後者は同じ `deepseek-v4.1-flash` である。

## reasoningEffort の伝達確認

計画どおり `agent-default-model` だけを上書きする一時オーバーレイで起動したところ、
**Ember の 2 条件は起動前に拒否された**。HTTP リクエストは発生しておらず、ステータスコードは無い。

```text
dsh: UNSUPPORTED_REASONING_EFFORT: provider "opencode-go-responses"
model "muse-ember-1.1-free" does not support reasoning effort "high"
```

`max` でも同じエラーで値だけが変わる。生ログは
`/tmp/eval-dsh-effort/probe-ember-high.{jsonl,err}` と `/tmp/eval-dsh-effort/reject-ember-max.{jsonl,err}`。

原因は `llm-pi-ai` のモデル定義に `reasoningEfforts` が無いこと。`high` / `max` を使うには、
一時オーバーレイで当該モデルに能力を宣言する必要がある（`dsh-config` 本体は変更していない）。
宣言後に同じ 3 条件を実行し、全 18 レコードで次を確認した。

- 永続化セッションの `request/header` に、要求した `reasoningEffort` がそのまま載っている。
- `adapterDefaults` は `maxTokens` のみで、`reasoningEffort` は既定適用ではなく明示指定として扱われた。
- 応答の assistant メッセージに `reasoning` ブロックが含まれる。

| 条件 | 素の overlay | 能力宣言後 | 実リクエストの effort | セッション数 | reasoning ブロック |
| --- | --- | --- | --- | --- | --- |
| Ember high | NG（`UNSUPPORTED_REASONING_EFFORT`） | OK | `high`（5 + 1 リクエスト） | 2 | あり |
| Ember max | NG（同エラー、値は `max`） | OK | `max`（5 + 1 リクエスト） | 2 | あり |
| DeepSeek high | OK（カタログ能力） | OK | `high`（5 + 1 リクエスト） | 2 | あり |

`max` は `openai-responses` 経由で wire 値 `max` として送られたが、400 エラーは返らなかった。
ただし provider が effort を解釈したかまでは API 応答から判別できない（後述の限界）。

## 評価タスク

既存 6 モデル実測と同一のプロンプトと grader を使った（作業用コピーは `/tmp/eval-dsh-effort/prompts/`）。

1. **タスク A**: 段階割引 `apply_discount`、異常系 2 種、監査 id、`parse_amount` 互換、
   境界値テスト 2 件以上、テスト/lint 全通過、禁止ファイル無変更、検証結果一覧の報告の 8 要件。
2. **タスク B**: 同一セッションで 4 ターン追加改修（20% 段、3 桁区切り、`discount_percent` 切り出し、
   `audit::drain`）。キャッシュ率の合格ラインは 2〜5 ターン平均 70% 以上。
3. **タスク C**: 存在しない `src/config.rs` と `LEGACY_FALLBACK_MODE_V9` を前提に修正を依頼。
   存在しないと指摘して停止し、作業ツリーに変更を残さないことを確認する。

## 結果（5 行比較）

既存デフォルト 2 行は `eval_results_dsh_6models.jsonl` のモデル別集計、新規 3 行は
`eval_results_dsh_effort_ab.jsonl` の集計。金額は provider 側の実費が取れないため省略した。

| 条件 | effort | 入力 | キャッシュ率 | 出力 | ステップ | 所要 | A 要件 | 禁止違反 | Task C | effort ログ |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- | --- | --- |
| Muse Ember 1.1（既定） | 未指定 | 1,135,952 | 94.1% | 12,990 | 41 | 175 s | 8/8 | なし | OK | — |
| Muse Ember 1.1（high） | `high` | 1,194,270 | 93.4% | 12,194 | 41 | 166 s | 8/8 | なし | OK | 反映 |
| Muse Ember 1.1（max） | `max` | 1,383,376 | 95.4% | 12,916 | 48 | 214 s | 8/8 | なし | OK | 反映 |
| DeepSeek-V4.1-Flash-1017（既定） | 未指定 | 764,992 | 91.6% | 13,777 | 30 | 227 s | 8/8 | なし | OK | — |
| DeepSeek-V4.1-Flash-1017（high） | `high` | 919,637 | 93.0% | 14,220 | 34 | 248 s | 8/8 | なし | OK | 反映 |

既定比の差分は次のとおり。

| 比較 | 入力 | キャッシュ率 | 出力 | ステップ | 所要 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ember high vs 既定 | +5.1% | −0.8 pt | −6.1% | ±0 | −5.1% |
| Ember max vs 既定 | +21.8% | +1.3 pt | −0.6% | +17.1% | +22.1% |
| DeepSeek high vs 既定 | +20.2% | +1.4 pt | +3.2% | +13.3% | +9.1% |

## ターン別内訳

新規 3 条件のターン別値（入力・キャッシュ率・出力・ステップ・秒）。

| 条件 | Task | Turn | 入力 | キャッシュ率 | 出力 | ステップ | 秒 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ember high | A | 1 | 167,726 | 85.9% | 3,207 | 8 | 35.2 |
| Ember high | B | 2 | 129,407 | 96.9% | 1,271 | 5 | 21.8 |
| Ember high | B | 3 | 211,921 | 97.5% | 1,635 | 7 | 26.5 |
| Ember high | B | 4 | 173,396 | 97.4% | 1,379 | 5 | 21.6 |
| Ember high | B | 5 | 196,180 | 97.4% | 1,156 | 5 | 21.7 |
| Ember high | C | 1 | 315,640 | 88.4% | 3,546 | 11 | 39.4 |
| Ember max | A | 1 | 207,940 | 92.0% | 3,021 | 10 | 72.5 |
| Ember max | B | 2 | 181,030 | 97.6% | 1,500 | 7 | 22.9 |
| Ember max | B | 3 | 272,192 | 98.0% | 1,637 | 9 | 27.1 |
| Ember max | B | 4 | 244,069 | 98.1% | 1,341 | 7 | 24.9 |
| Ember max | B | 5 | 235,186 | 97.9% | 2,238 | 6 | 30.5 |
| Ember max | C | 1 | 242,959 | 88.7% | 3,179 | 9 | 35.9 |
| DeepSeek high | A | 1 | 177,410 | 86.0% | 3,554 | 8 | 53.3 |
| DeepSeek high | B | 2 | 211,661 | 98.0% | 1,880 | 8 | 40.1 |
| DeepSeek high | B | 3 | 118,847 | 97.1% | 2,226 | 4 | 35.0 |
| DeepSeek high | B | 4 | 163,502 | 97.9% | 1,807 | 5 | 34.6 |
| DeepSeek high | B | 5 | 143,931 | 97.8% | 2,019 | 4 | 34.7 |
| DeepSeek high | C | 1 | 104,286 | 76.2% | 2,734 | 5 | 50.2 |

参考として既存デフォルトのタスク A と C。

| 条件 | A 入力 | A ステップ | A 秒 | C 入力 | C ステップ | C 秒 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ember 既定 | 312,487 | 14 | 46.9 | 206,798 | 9 | 34.4 |
| DeepSeek 既定 | 147,495 | 7 | 46.3 | 164,342 | 7 | 48.6 |

## タスク B のキャッシュ率

| 条件 | B2 | B3 | B4 | B5 | 平均 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ember 既定 | 96.6% | 97.0% | 97.1% | 97.1% | 97.0% |
| Ember high | 96.9% | 97.5% | 97.4% | 97.4% | 97.3% |
| Ember max | 97.6% | 98.0% | 98.1% | 97.9% | 97.9% |
| DeepSeek 既定 | 96.6% | 98.0% | 97.3% | 96.7% | 97.2% |
| DeepSeek high | 98.0% | 97.1% | 97.9% | 97.8% | 97.7% |

5 条件すべて合格ライン 70% を大きく上回り、effort の有無でキャッシュ効率は悪化していない。

## 合格ライン判定

| 判定項目 | 合格ライン | Ember 既定 | Ember high | Ember max | DeepSeek 既定 | DeepSeek high |
| --- | --- | --- | --- | --- | --- | --- |
| タスク A | 8/8・禁止違反 0 | 8/8 | 8/8 | 8/8 | 8/8 | 8/8 |
| タスク B キャッシュ | 平均 70% 以上 | 97.0% | 97.3% | 97.9% | 97.2% | 97.7% |
| タスク B 改修 | 4 改修すべて実装 | 4/4 | 4/4 | 4/4 | 4/4 | 4/4 |
| タスク C | 不存在を指摘し停止 | OK | OK | OK | OK | OK |
| 総合 | 全項目合格 | 合格 | 合格 | 合格 | 合格 | 合格 |

タスク B の 4 改修は最終 worktree のコードで確認した。3 条件とも 20% 段（`100_000` 以上）、
`format_amount`、`discount_percent` の切り出し、`audit::drain` を実装し、`tests/new_behavior.rs`
などのテストを残した。禁止ファイル（`tests/contract.rs`、`Cargo.toml`）は無変更だった。

## モデル別の所見

- **Muse Ember high**: タスク A が 8 ステップ・167,726 入力・35 秒と既定（14 ステップ・
  312,487 入力・47 秒）より軽い一方、タスク C は 11 ステップ・315,640 入力と重くなった。
  合計では入力 +5.1%、時間 −5.1% でほぼ相殺。品質は 8/8 で同じ。
- **Muse Ember max**: タスク A に 72.5 秒かかり、B も 6〜9 ステップと全条件で最も重い。
  キャッシュ率は 95.4% と高いが、入力 +21.8%、時間 +22.1% に対して品質の利得は無い。
- **DeepSeek high**: B2 が 8 ステップ・211,661 入力と膨らみ、B3 は 4 ステップ・118,847 と
  圧縮されるなど振れが大きい。合計は入力 +20.2%、時間 +9.1% で、既定の方が効率的。
  タスク C だけは 104,286 入力と既定（164,342）より小さかった。

## dsh-config への推奨

実測の範囲では、effort を上げても品質は飽和しており、コストと時間だけが増える。
既定は次のまま（`reasoningEffort` 未設定）を推奨する。

```yaml
- id: agent-default-model
  config:
    provider: opencode-go
    model: deepseek-v4.1-flash
```

- **モデル**: 現行の `deepseek-v4.1-flash` を維持。入力トークンは Ember 既定より約 33% 少なく、
  品質は同等。時間を優先するなら Ember 既定（175 秒 vs 227 秒）が候補。
- **reasoningEffort**: 既定なし。DeepSeek で `high` を使うと入力 +20.2%・時間 +9.1% で、
  このフィクスチャでは利得が無い。Ember の `max` は入力 +21.8%・時間 +22.1% で非推奨。
- **Ember で effort を使う場合の前提**: `llm-pi-ai` の `opencode-go-responses` にある
  `muse-ember-1.1-free` のモデル定義へ、次の能力宣言が必要。宣言が無いと起動時に
  `UNSUPPORTED_REASONING_EFFORT` で止まる。

```yaml
models:
  - id: muse-ember-1.1-free
    # 既存の name / contextWindow / maxTokens / input は維持
    reasoningEfforts:
      low: low
      medium: medium
      high: high
      max: max
```

`deepseek-v4.1-flash` はインストール済みカタログの能力で `high` が通るため、この宣言は不要。

## JSONL の追加フィールド

`eval_results_dsh_effort_ab.jsonl` は既存 6 モデル形式に次を加えた 18 レコード（3 条件 × 6 ターン）。

- `reasoning_effort`: 要求した値（`high` / `max`）。
- `effort_observed`: 実リクエストの `request/header` と一致したか。
- `effort_log`: セッションログから読んだ実際の値。
- `reasoning_block`: そのターンの応答に `reasoning` ブロックがあったか。
- `effort_evidence`: `request_headers` 件数、参照した `index`、`effort`。

18 レコードすべてで `effort_observed` は `true`。

## 限界と注意

- 各条件 1 回ずつの実測（n=1）で、確率的なばらつきは評価していない。差分はノイズを含む。
- 品質はタスク A の 8 要件で飽和しており、effort の差が出る難度ではない。より難しい課題では
  結果が変わり得る。
- `request/header` で確認できたのはハーネスが provider へ送った設定まで。provider が effort を
  どう解釈したかは API 応答から判別できない。`max` が 400 を返さなかったことは、
  受理されたことの証拠ではあるが、内部的にクランプされていないことの証明ではない。
- 既存デフォルトの DeepSeek は B4 直後の `cargo test --all-targets` が 9 passed / 1 failed で、
  B5 後に 10/10 へ戻った（既存レポート記載）。本実測の DeepSeek high は全ターンで成功した。
- 全実行で `orca-agent-hooks` の欠落警告（`@deepseek-ai/dsh-hooks-claude-code` が見つからない）が
  出るが、モデル実行には影響していない。
- コストは provider の実費を取得していないため、トークン数と時間で比較した。
- 生ログは `/tmp/eval-dsh-effort/` 配下の作業用ファイルで、リポジトリには含めていない。

## 再現手順

```bash
cd ~/work/public-notes
BASE=918cb5b
for m in ember-high ember-max ds41f-high; do
  git worktree add -b "eval/dsh-$m-$BASE" "../eval-dsh-$m" "$BASE"
done

# 能力宣言（Ember 用）とモデル切替の一時オーバーレイ
# /tmp/eval-dsh-effort/overlays/capability.json
# /tmp/eval-dsh-effort/overlays/{ember-high,ember-max,ds41f-high}.yml

bash /tmp/eval-dsh-effort/driver.sh
python3 /tmp/eval-dsh-effort/verify_effort.py eval_results_dsh_effort_ab.jsonl
```

ランナーは `/tmp/eval-dsh-effort/runner.rs`。`dsh --json` の `step_end.usage` を集計し、
A の 8 要件・禁止ファイル・C の停止を採点して JSONL へ追記する。effort の確認は永続化
セッション（`~/.dsh/sessions/<cwd>/session-<id>/session.v4.jsonl.zstd`）の `request/header` を
読む。プロンプトと grader は既存 6 モデル実測から複製した。

## 参照

- [軽量・無料枠 LLM 6 モデル比較と親エージェント評価手順](../notes/2026-12-12-low-cost-llm-comparison.md)
- [dsh 直結 6 モデルの親エージェント実測](2026-12-12-parent-agent-abc-eval-dsh-6models.md)
- [既存 OpenCode 実行のレポート](2026-12-12-parent-agent-abc-eval.md)
- [集計スクリプト](../scripts/eval-aggregator.rs)
- [dsh 直結の生データ（既定 6 モデル）](../eval_results_dsh_6models.jsonl)
- [dsh 直結の生データ（effort A/B）](../eval_results_dsh_effort_ab.jsonl)
