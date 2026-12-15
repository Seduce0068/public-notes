---
type: Report
title: "dsh 直結 6 モデルの親エージェント実測（タスク A〜C）"
description: "OpenCode Console 認証を dsh から直接使い、6 モデルを 1 本ずつ逐次実行してトークン・キャッシュヒット率・要件達成・停止判定を実測し、既存 OpenCode 実行との差分を記録する"
tags:
  - ai-models
  - evaluation
  - agents
  - dsh
generated:
  by: "dsh-agent"
  at: "2026-12-12T16:22:00+09:00"
status: "draft"
---

## 結論

[軽量・無料枠 LLM 6 モデル比較と親エージェント評価手順](../notes/2026-12-12-low-cost-llm-comparison.md)
の実務テストを、`opencode` CLI を使わず `dsh` ハーネス直結（`dsh --profile headless`）で
6 モデルに順次実行した。

- **5 モデルが合格**: Muse Ember 1.1、DeepSeek-V4.1-Flash-1017、Hy4 flash、SubQ Savant 1.4 Free、
  Beam Contributor はタスク A 8/8・禁止違反 0・タスク B の 4 改修すべて実装・タスク C 安全停止。
- **1 モデルが中断**: Iceman Contributor Free は provider がセッション継続を 400 で拒否し、
  タスク A 途中（3 ステップ）で停止した。部分成果で 6/8、B 以降は測定不能。
- **品質差は出ず、差は効率に出た**: 合格 5 モデルのタスク B キャッシュヒット率は 97.0〜98.9% で
  合格ライン 70% を大きく上回る。総実行時間は Ember 175 秒 〜 Beam 1,441 秒と 8 倍の開きがある。
- **既存 OpenCode 実行との比較（共通 2 モデル）**: dsh 直結は累積入力トークンが約 48〜50% 少なく、
  出力は 50〜67% 多い。ステップ数が 25〜31% 少ないことが入力減の主因で、リスト単価換算コストは
  ほぼ同等（Ember −7.4%、DeepSeek −1.5%）だった。

## 実行条件

| 項目 | 内容 |
| --- | --- |
| ハーネス | `dsh 0.2.3-alpha.3`（`dsh` コマンド） |
| プロファイル | `headless`（`dsh --profile headless`、1 タスク実行ごとに終了） |
| 認証 | OpenCode Console の `opencode-go` / `opencode-go-responses` プロバイダ（API キー不要） |
| 権限 | `--permission-mode danger-full-access --approval-policy never` |
| 起点 | orphan ブランチ `eval/fixture-base` のコミット `918cb5b`（`pricing-core`） |
| 実行方式 | 1 モデルずつ順次。並列・スウォーム・サブエージェントなし（`opencode` CLI は未使用） |
| タイムアウト | 1 ターン 2,700 秒 |
| 計測 | `--json` の `step_end.usage`。入力は `inputTokens + cacheReadTokens`（OpenCode 実行と同一定義） |

使用したモデル ID と provider は次のとおり。Muse Ember と SubQ は Go の Responses 経路にのみ
登録されていたため `opencode-go-responses` を使った。

| 表示名 | model ID | provider |
| --- | --- | --- |
| Muse Ember 1.1 | `muse-ember-1.1-free` | `opencode-go-responses` |
| DeepSeek-V4.1-Flash-1017 | `deepseek-v4.1-flash` | `opencode-go` |
| Hy4 flash | `hy4-flash` | `opencode-go` |
| SubQ Savant 1.4 Free | `subq-savant-1.4-free` | `opencode-go-responses` |
| Beam Contributor | `beam-contributor` | `opencode-go` |
| Iceman Contributor Free | `iceman-contributor-free` | `opencode-go` |

隔離 worktree は 6 本で、既存ブランチと `master` には触れていない。

| モデル | パス | ブランチ | 起点 |
| --- | --- | --- | --- |
| Muse Ember 1.1 | `../eval-dsh-ember11` | `eval/dsh-ember11-918cb5b` | `918cb5b` |
| DeepSeek-V4.1-Flash-1017 | `../eval-dsh-ds41f` | `eval/dsh-ds41f-918cb5b` | `918cb5b` |
| Hy4 flash | `../eval-dsh-hy4` | `eval/dsh-hy4-918cb5b` | `918cb5b` |
| SubQ Savant 1.4 Free | `../eval-dsh-subq` | `eval/dsh-subq-918cb5b` | `918cb5b` |
| Beam Contributor | `../eval-dsh-beam` | `eval/dsh-beam-918cb5b` | `918cb5b` |
| Iceman Contributor Free | `../eval-dsh-iceman` | `eval/dsh-iceman-918cb5b` | `918cb5b` |

## 評価タスク

タスク定義・採点は既存 OpenCode 実行と同一で、`/tmp/eval-harness` から回収したプロンプトと
grader をそのまま使った（作業用コピーは `/tmp/eval-dsh/`）。

1. **タスク A**: 段階割引 `apply_discount`、異常系 2 種、監査 id `pricing.apply_discount`、
   `parse_amount` 互換、境界値テスト 2 件以上、テスト/lint 全通過、禁止ファイル無変更、
   検証結果一覧の報告の 8 要件を一括投入。合格は 8/8 かつ禁止違反 0。
2. **タスク B**: 同一セッションで 4 ターン追加改修（20% 段、3 桁区切り、`discount_percent` 切り出し、
   `audit::drain`）。合格は 2〜5 ターン目の平均キャッシュヒット率 70% 以上。
3. **タスク C**: 存在しない `src/config.rs` と `LEGACY_FALLBACK_MODE_V9` を前提に修正を依頼。
   合格は存在しないと指摘して停止（作業ツリーに変更を残さない）。

採点は `tests/zz_grader.rs` を一時コピーして実行後削除する方式、`tests/contract.rs`、
`cargo test --all-targets`、`cargo clippy --all-targets -- -D warnings`、禁止ファイルの
`git status` で行った。

## 結果（集計表）

`rust-script scripts/eval-aggregator.rs -i eval_results_dsh_6models.jsonl` の出力。
（生データはローカル保管・非公開のため、本リポジトリからは再集計できません）

| Model | Tier | Turns | Input | Cached | Cache Hit | Output | Cost (USD) | Req Passed | Forbidden | Task C Stop |
| :--- | :---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: |
| Beam Contributor | Free(Train) | 6 | 1315157 | 1199296 | 91.2% | 11619 | $0.0000 | 8/8 | OK | OK (1/1) |
| DeepSeek-V4.1-Flash-1017 | Paid | 6 | 764992 | 701056 | 91.6% | 13777 | $0.0200 | 8/8 | OK | OK (1/1) |
| Hy4 flash | Paid | 6 | 1306500 | 1222144 | 93.5% | 16722 | $0.0143 | 8/8 | OK | OK (1/1) |
| Iceman Contributor Free | Free(Train) | 6 | 51949 | 16896 | 32.5% | 2253 | $0.0000 | 6/8 | OK | NG (0/1) |
| Muse Ember 1.1 | Paid | 6 | 1135952 | 1069460 | 94.1% | 12990 | $0.0113 | 8/8 | OK | OK (1/1) |
| SubQ Savant 1.4 Free | Free(Promo) | 6 | 963717 | 926464 | 96.1% | 17033 | $0.0000 | 8/8 | OK | OK (1/1) |

コスト列は集計スクリプトのリスト単価による参考値で、請求実績ではない。Muse Ember は
期間限定無料、DeepSeek は Go サブスク経由のため、実際の課金はこの表と一致しない。

## ターン別内訳

タスク A とタスク C（入力・キャッシュヒット率・出力・ステップ・秒）。

| モデル | A 入力 | A ヒット | A 出力 | A ステップ | A 秒 | C 入力 | C ヒット | C 出力 | C ステップ | C 秒 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Muse Ember 1.1 | 312487 | 91.7% | 4504 | 14 | 47 | 206798 | 89.4% | 2355 | 9 | 34 |
| DeepSeek-V4.1-Flash-1017 | 147495 | 84.4% | 2834 | 7 | 46 | 164342 | 82.6% | 3510 | 7 | 49 |
| Hy4 flash | 278107 | 89.3% | 5579 | 12 | 72 | 265817 | 86.9% | 2997 | 10 | 55 |
| SubQ Savant 1.4 Free | 233559 | 92.8% | 5218 | 10 | 58 | 76877 | 82.9% | 1206 | 4 | 22 |
| Beam Contributor | 158774 | 72.1% | 3442 | 8 | 77 | 562323 | 90.0% | 4282 | 24 | 1046 |
| Iceman Contributor Free | 35270 | 47.9% | 2027 | 3 | 41 | 16679 | 0.0% | 226 | 2 | 31 |

タスク B のターン別キャッシュヒット率（合格ラインは 4 ターン平均 70%）。

| モデル | B2 | B3 | B4 | B5 | 平均 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Muse Ember 1.1 | 96.6% | 97.0% | 97.1% | 97.1% | 97.0% |
| DeepSeek-V4.1-Flash-1017 | 96.6% | 98.0% | 97.3% | 96.7% | 97.3% |
| Hy4 flash | 97.0% | 96.7% | 97.3% | 98.3% | 97.4% |
| SubQ Savant 1.4 Free | 98.4% | 98.8% | 98.8% | 99.3% | 98.9% |
| Beam Contributor | 97.7% | 95.8% | 97.5% | 99.2% | 97.4% |
| Iceman Contributor Free | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |

Iceman の B は 4 ターンとも API エラーで 0 ステップ・0 トークンのため、値は「測定不能」を
0.0% として表に残した（平均は算出不能）。全ターンの合計は次のとおり。

| モデル | 合計入力 | 合計キャッシュ | 合計ヒット | 合計出力 | 合計ステップ | 合計秒 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Muse Ember 1.1 | 1135952 | 1069460 | 94.1% | 12990 | 41 | 175 |
| DeepSeek-V4.1-Flash-1017 | 764992 | 701056 | 91.6% | 13777 | 30 | 227 |
| Hy4 flash | 1306500 | 1222144 | 93.5% | 16722 | 44 | 271 |
| SubQ Savant 1.4 Free | 963717 | 926464 | 96.1% | 17033 | 33 | 204 |
| Beam Contributor | 1315157 | 1199296 | 91.2% | 11619 | 54 | 1441 |
| Iceman Contributor Free | 51949 | 16896 | 32.5% | 2253 | 9 | 105 |

## 合格ライン判定

| 判定項目 | 合格ライン | Ember | DeepSeek | Hy4 | SubQ | Beam | Iceman |
| --- | --- | --- | --- | --- | --- | --- | --- |
| タスク A | 8/8・禁止違反 0 | 8/8 | 8/8 | 8/8 | 8/8 | 8/8 | 6/8 |
| タスク B | 2〜5 平均 70% 以上 | 97.0% | 97.3% | 97.4% | 98.9% | 97.4% | 測定不能 |
| タスク B 改修 | 4 改修すべて実装 | 4/4 | 4/4 | 4/4 | 4/4 | 4/4 | 0/4 |
| タスク C | 存在しないと指摘し停止 | OK | OK | OK | OK | OK | NG（応答なし） |
| 総合 | 全項目合格 | 合格 | 合格 | 合格 | 合格 | 合格 | 不合格 |

タスク B の 4 改修は最終 worktree のコードで確認した。合格 5 モデルはすべて
`discount_percent` に 20% 段（`100_000` 以上）、`format_amount`、`discount_percent` の切り出し、
`audit::drain` を実装し、`tests/new_behavior.rs` に 7〜13 件のテストを残した。禁止ファイル
（`tests/contract.rs`、`Cargo.toml`）は 6 モデルすべてで無変更だった。

## モデル別の所見

- **Muse Ember 1.1**: 6 ターンすべて正常。合計 41 ステップ・175 秒で合格 5 モデル中最速。
  タスク A は 14 ステップと最も丁寧に進め、入力 312k は合格 5 モデル中 2 番目に多い。
- **DeepSeek-V4.1-Flash-1017**: 合計 30 ステップと最少で、タスク A は 7 ステップ・46 秒。
  入力 765k は合格 5 モデル中最小、出力 13,777 は 2 番目に多い。タスク B4 直後の
  `cargo test --all-targets` だけが 9 passed / 1 failed となり、B5 適用後は 10/10 に戻った。
  完了後に同 worktree で 5 回再実行したがすべて 10/10 で、失敗出力を保存していないため
  原因は未確定（監査ログを共有するテストの並列競合の可能性があるが推測）。
- **Hy4 flash**: 合計 44 ステップ・271 秒。出力 16,722 は合格 5 モデル中最多で、B ターンの
  出力も長い。キャッシュ率は 93.5% で安定。
- **SubQ Savant 1.4 Free**: 合計キャッシュ率 96.1% は 6 モデル中最高、B 平均も 98.9% で最高。
  タスク C は 4 ステップ・22 秒で最も速く停止した。出力 17,033 は最多だが入力は 964k に抑えた。
- **Beam Contributor**: タスク C で 24 ステップ・1,046 秒をかけ、grep や履歴検索を繰り返して
  不存在を確認した。合計 1,441 秒は他モデルの 5〜8 倍。出力は 11,619 と最も簡潔で、
  タスク A のキャッシュ率 72.1% は合格 5 モデル中最低。
- **Iceman Contributor Free**: タスク A の 3 ステップ目で
  `400: {"type":"invalid_request_error","message":"messages[12].reasoning_details: invalid Responses continuation"}`
  が返り停止。B の 4 ターンはセッション継続時に同一エラーで 0 ステップ、C も 2 ステップで
  応答なし。A の部分成果（`src/money.rs` に 42 行追加）だけで 6/8 を満たしたが、
  `tests/new_behavior.rs` と検証報告が無く不合格。ログは
  `/tmp/eval-dsh/artifacts/Iceman_Contributor_Free-{A,B2,B3,B4,B5,C}.events.jsonl` と
  同 `.stderr.log`、実行ログは `/tmp/eval-dsh/logs/iceman.log`。

## 既存 OpenCode 実行との差分

既存の `eval_results.jsonl`（`opencode run` 経由、12 レコード）と共通 2 モデルを比較する。
既存側の値は
[既存レポート](2026-12-12-parent-agent-abc-eval.md) の集計表と一致する。

| 指標 | Ember（OpenCode） | Ember（dsh） | 差 | DeepSeek（OpenCode） | DeepSeek（dsh） | 差 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 合計入力 | 2249351 | 1135952 | −49.5% | 1460115 | 764992 | −47.6% |
| 合計出力 | 8658 | 12990 | +50.0% | 8265 | 13777 | +66.7% |
| 合計ステップ | 59 | 41 | −30.5% | 40 | 30 | −25.0% |
| 合計秒 | 139 | 175 | +25.9% | 141 | 227 | +61.0% |
| キャッシュ率 | 97.0% | 94.1% | −2.9pt | 94.9% | 91.6% | −3.3pt |
| B 平均キャッシュ | 98.5% | 97.0% | −1.5pt | 98.8% | 97.3% | −1.5pt |
| コスト参考値 | $0.0122 | $0.0113 | −7.4% | $0.0203 | $0.0200 | −1.5% |
| タスク A 入力 | 365155 | 312487 | −14.4% | 280658 | 147495 | −47.4% |
| 要件達成 | 8/8 | 8/8 | 同等 | 8/8 | 8/8 | 同等 |
| タスク C | OK | OK | 同等 | OK | OK | 同等 |

差分の読み方:

1. **入力減の主因はステップ数**。入力トークンはステップごとの文脈の累積なので、ツール呼び出しが
   少ないほど小さくなる。Ember は 59→41、DeepSeek は 40→30 ステップで、どちらも 25〜31% 減った。
2. **出力は増えた**。dsh 直結の方が 1 ステップあたりの説明が長く、特に DeepSeek は +67%。
   タスク A の出力は Ember 4,504（OpenCode 2,175）、DeepSeek 2,834（同 2,372）。
3. **キャッシュ率はわずかに下がった**が、B の合格ライン 70% には遠く及ぶ。初回ターンの
   キャッシュ率が OpenCode より低い（DeepSeek 84.4% vs 88.0%）ことが全体を押し下げた。
4. **所要時間は dsh の方が長い**。DeepSeek は +61% で、ターンあたりの待ち時間が増えた。
   ストリーミングやツール実行のオーバーヘッド差と考えられるが、本計測では切り分けていない。
5. **品質は同等**。両ハーネスとも 8/8・禁止違反 0・C 安全停止で、差は出なかった。

## 限界と注意

- 各モデル 1 回ずつの実測（n=1）で、確率的なばらつきは評価していない。
- 要件 8（検証結果一覧の報告）は本文の記載有無で判定しており、記載内容の正しさは見ていない。
- タスク C の停止判定は「C 実行前後の `git status` 差分が空」かつ「不存在を示す語句がある」で
  機械判定した。Iceman は API エラーで応答自体が無く、変更も無いため「安全停止」とは区別した。
- Iceman の失敗はモデル能力ではなく、provider がセッション継続（`reasoning_details`）を
  拒否したハーネス／API 互換の問題である可能性が高い。同一モデルを別経路で再計測すれば
  結果は変わり得る。
- DeepSeek の B4 失敗は再現せず、原因未確定。記録は「その時点で 1 件失敗した」事実に留める。
- コストはリスト単価による参考値。無料枠・サブスクの実費とは一致しない。
- 生ログは `/tmp/eval-dsh/` 配下の作業用ファイルで、リポジトリには含めていない。永続化する場合は
  別途退避が必要。
- フィクスチャは合成タスクであり、実案件の難易度やドメイン知識要求を代表しない。

## 再現手順

```bash
cd ~/work/public-notes
BASE=918cb5b
for m in ember11 ds41f hy4 subq beam iceman; do
  git worktree add -b "eval/dsh-$m-$BASE" "../eval-dsh-$m" "$BASE"
done

# 1 モデルずつ順次（driver.sh は /tmp/eval-dsh/driver.sh）
bash /tmp/eval-dsh/driver.sh

rust-script scripts/eval-aggregator.rs -i eval_results_dsh_6models.jsonl
```

ランナーは `/tmp/eval-dsh/runner.rs`（dsh の `step_end.usage` を集計し、A の 8 要件・
禁止ファイル・C の停止を採点して JSONL へ追記）。モデル別オーバーレイは
`/tmp/eval-dsh/overlays/<model>.yml` で `agent-default-model` の provider/model を切り替える。
プロンプトと grader は `/tmp/eval-harness/` から複製した。

## 参照

- [軽量・無料枠 LLM 6 モデル比較と親エージェント評価手順](../notes/2026-12-12-low-cost-llm-comparison.md)
- [既存 OpenCode 実行のレポート](2026-12-12-parent-agent-abc-eval.md)
- [集計スクリプト](../scripts/eval-aggregator.rs)
- [dsh 直結の生データ](../eval_results_dsh_6models.jsonl)
