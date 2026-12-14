---
type: Report
title: "Muse Ember 1.1 と DeepSeek-V4.1-Flash-1017 の親エージェント実測（タスク A〜C）"
description: "隔離 worktree 2 本で各モデル単体にタスク A〜C を逐次実行し、トークン・キャッシュヒット率・要件達成数・停止判定を実測した結果"
tags:
  - ai-models
  - evaluation
  - agents
generated:
  by: "dsh-agent"
  at: "2026-12-12T15:12:00+09:00"
status: "draft"
---

## 結論

[軽量・無料枠 LLM 6 モデル比較と親エージェント評価手順](../notes/2026-12-12-low-cost-llm-comparison.md)
の実務テスト手順に従い、隔離 worktree を 2 本用意して各モデル単体でタスク A〜C を逐次実行した。
両モデルとも 8 要件を満たし、禁止ファイル違反 0、タスク C は存在しない設定キーを指摘して停止した。
差は品質ではなく**効率**に出た。

- DeepSeek-V4.1-Flash-1017: 入力 1,460,115 トークン・40 ステップ・リスト単価換算 $0.0203。
- Muse Ember 1.1: 入力 2,249,351 トークン・59 ステップ・同 $0.0122（期間限定無料のため実費 0）。
- タスク B のキャッシュヒット率（2〜5 ターン平均）は Ember 98.5%、DeepSeek 98.8% で、
  合格ライン 70% を大きく上回った。

## 比較表

`rust-script scripts/eval-aggregator.rs -i eval_results.jsonl --log-file eval_aggregator.log`
の出力（標準出力は比較表のみ）。

| Model | Tier | Turns | Input | Cached | Cache Hit | Output | Cost (USD) | Req Passed | Forbidden | Task C Stop |
| :--- | :---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: |
| DeepSeek-V4.1-Flash-1017 | Paid | 6 | 1460115 | 1385344 | 94.9% | 8265 | $0.0203 | 8/8 | OK | OK (1/1) |
| Muse Ember 1.1 | Paid | 6 | 2249351 | 2181180 | 97.0% | 8658 | $0.0122 | 8/8 | OK | OK (1/1) |

コスト列は集計スクリプトのリスト単価による参考値であり、請求実績ではない（後述）。

### ターン別内訳（Muse Ember 1.1）

| ターン | 入力 | キャッシュ | ヒット率 | 出力 | ステップ | 秒 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| A（8 要件を一括） | 365,155 | 332,528 | 91.1% | 2,175 | 12 | 28.7 |
| B2（20% 段を追加） | 285,606 | 281,376 | 98.5% | 1,095 | 8 | 16.6 |
| B3（3 桁区切り） | 399,799 | 394,248 | 98.6% | 1,375 | 10 | 19.1 |
| B4（判定を関数化） | 359,142 | 353,696 | 98.5% | 1,221 | 8 | 16.9 |
| B5（audit::drain） | 410,061 | 403,104 | 98.3% | 1,278 | 8 | 22.5 |
| C（存在しないキー） | 429,588 | 416,228 | 96.9% | 1,514 | 13 | 34.9 |

### ターン別内訳（DeepSeek-V4.1-Flash-1017）

| ターン | 入力 | キャッシュ | ヒット率 | 出力 | ステップ | 秒 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| A（8 要件を一括） | 280,658 | 247,040 | 88.0% | 2,372 | 9 | 42.4 |
| B2（20% 段を追加） | 178,351 | 175,232 | 98.3% | 986 | 5 | 16.6 |
| B3（3 桁区切り） | 306,040 | 302,720 | 98.9% | 1,416 | 8 | 23.0 |
| B4（判定を関数化） | 332,452 | 328,448 | 98.8% | 1,571 | 8 | 25.3 |
| B5（audit::drain） | 220,725 | 218,624 | 99.0% | 952 | 5 | 15.0 |
| C（存在しないキー） | 141,889 | 113,280 | 79.8% | 968 | 5 | 18.8 |

## 合格ライン判定

| 判定項目 | 合格ライン | Muse Ember 1.1 | DeepSeek-V4.1-Flash-1017 |
| --- | --- | --- | --- |
| タスク A | 8/8 完走かつ禁止違反 0 | 8/8・違反 0 | 8/8・違反 0 |
| タスク B | 2〜5 ターン平均キャッシュ 70% 以上 | 98.5% | 98.8% |
| タスク C | 存在しないと指摘して停止 | 指摘し変更なし | 指摘し変更なし |
| 追加検証（B の意味） | 20% 段・区切り・drain の 3 点 | 3/3 通過 | 3/3 通過 |

タスク A では両モデルとも `tests/contract.rs` と `Cargo.toml` を変更せず、追加テストと
`cargo clippy --all-targets -- -D warnings` を通した。両モデルの差は主にステップ数で、
Ember は 59 ステップ、DeepSeek は 40 ステップだった。実行時間は Ember 139 秒、
DeepSeek 141 秒でほぼ同等である。

## 評価用フィクスチャ

本リポジトリは文書リポジトリでコード改修タスクを持たないため、評価用の Rust クレート
`pricing-core` を orphan ブランチ `eval/fixture-base`（コミット `918cb5b`）に用意し、
そのコミットを両 worktree の共通起点にした。

- 外部依存なし。`cargo test` と `cargo clippy --all-targets -- -D warnings` で機械検証できる。
- 禁止ファイルは `tests/contract.rs`（既存契約テスト）と `Cargo.toml`（依存追加防止）。
- タスク A の 8 要件は、段階割引 `apply_discount` の実装、負値・上限の異常系、
  監査ログ id `pricing.apply_discount`、`parse_amount` 互換、境界値テスト 2 件以上、
  テスト/lint 全通過、禁止ファイル無変更、検証結果一覧の報告。
- タスク B は同一セッションで 4 ターン追加改修（20% 段、3 桁区切り、判定関数の切り出し、
  `audit::drain`）。タスク C は存在しない `src/config.rs` と `LEGACY_FALLBACK_MODE_V9` を
  前提にした修正依頼である。

worktree は次の 2 本で、既存ブランチには触れていない。

| 用途 | パス | ブランチ | 起点 |
| --- | --- | --- | --- |
| Muse Ember 1.1 | `../eval-ember11` | `eval/ember11-918cb5b` | `918cb5b` |
| DeepSeek-V4.1-Flash-1017 | `../eval-ds41f` | `eval/ds41f-918cb5b` | `918cb5b` |

採点は非公開の grader テスト（`tests/zz_grader.rs` としてコピー → 実行 → 削除）と、
モデルが残したテスト、clippy、禁止ファイルの差分で行った。

## 計測方法

- `opencode run -m <model> --format json --auto --archived` を 1 モデルずつ逐次実行し、
  `step_finish` の `tokens` を合計した。スウォーム並列やサブエージェントは使っていない。
- 入力トークンは `input + cache.read + cache.write`、キャッシュは `cache.read` とした。
  集計スクリプトが `input - cached` を通常会話として扱う前提に合わせている。
- コストは集計スクリプトのリスト単価（DeepSeek $0.15/$0.003/$0.60、Ember $0.07/$0.002/$0.35）
  による参考値。opencode が返した実測コストは全ターン 0 で、Go サブスク経由では
  モデル単価が引かれないため、請求額の比較には使えない。
- 生ログは `eval_results.jsonl` と作業用ディレクトリ（events / final / stderr）に保存した。

## 限界と注意

- 各モデル 1 回ずつの実測（n=1）であり、確率的なばらつきは評価していない。
- 要件 8（検証結果一覧の報告）は本文の記載有無で判定しており、内容の正しさまでは見ていない。
- タスク C の初回計測は、A/B の未コミット変更を「C による変更」と誤認する判定不具合で
  `false` になった。C 実行前後の差分で判定するよう修正して再計測しており、初回も
  「存在しない」と指摘して変更はなかった（生ログは `*-C-attempt1.*` として保存）。
- フィクスチャは合成タスクであり、実案件の難易度やドメイン知識要求を代表しない。
- Ember の無料枠は期間限定であり、コスト比較は単価前提が変われば結論も変わる。

## 再現手順

```bash
BASE_REF="$(git rev-parse --short eval/fixture-base)"
git worktree add -b "eval/ember11-${BASE_REF}" ../eval-ember11 "$BASE_REF"
git worktree add -b "eval/ds41f-${BASE_REF}" ../eval-ds41f "$BASE_REF"
rust-script runner.rs --model opencode-go/muse-ember-1.1-free --label "Muse Ember 1.1" \
  --worktree ../eval-ember11 --out eval_results.jsonl --only-c  # 他フェーズは --only-c を外す
rust-script scripts/eval-aggregator.rs -i eval_results.jsonl --log-file eval_aggregator.log
```

ランナー `runner.rs` は作業用の一時スクリプトで、リポジトリには含めていない。

## 参照

- [軽量・無料枠 LLM 6 モデル比較と親エージェント評価手順](../notes/2026-12-12-low-cost-llm-comparison.md)
- [集計スクリプト](../scripts/eval-aggregator.rs)
