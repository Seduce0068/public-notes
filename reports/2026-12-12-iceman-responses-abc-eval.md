---
type: Report
title: "Iceman Contributor Free（Responses 経路）の親エージェント実測（タスク A〜C）"
description: "opencode-go-responses 経路へ移した iceman-contributor-free で pricing-core 918cb5b のタスク A〜C を逐次実測し、旧 completions 経路の中断行を補完する"
tags:
  - ai-models
  - evaluation
  - agents
  - dsh
  - iceman
generated:
  by: "dsh-agent"
  at: "2026-12-12T19:03:00+09:00"
status: "draft"
---

## 結論

[dsh 直結 6 モデルの親エージェント実測](2026-12-12-parent-agent-abc-eval-dsh-6models.md) で
`opencode-go`（chat completions 互換）経路の `iceman-contributor-free` は
`invalid Responses continuation` によりタスク A 途中で中断し、B 以降は測定不能だった。
[PR #3](https://github.com/Seduce0068/dsh-config/pull/3) で同モデルを
`opencode-go-responses`（`api: openai-responses`）へ移した設定を `~/.dsh` に同期したうえで、
同じ `pricing-core`（`918cb5b`）のタスク A〜C を 1 本だけ逐次実測した。

- **全項目合格**: タスク A は 8/8・禁止ファイル無変更、タスク B の 4 改修はすべて実装、
  タスク C は存在しないと指摘して作業ツリーを変更せず停止した。
- **キャッシュヒット率は合格ラインを大きく上回る**: タスク B の 4 ターン平均は 97.6%
  （合格ライン 70%）。全体でも 92.9%。
- **効率は中位からやや重い**: 合計入力 1,173,781 は 6 モデル中 4 番目に少ないが、
  出力 18,737 は最多、44 ステップは 2 番目、443 秒は Beam に次いで 2 番目に長い。
- **旧行との比較**: 旧行は 3 ステップで中断した部分測定（入力 51,949・キャッシュ 32.5%・
  要件 6/8・タスク C NG）。新行は初めての完走測定であり、単純な効率比較の対象ではない。

## 実行条件

| 項目 | 内容 |
| --- | --- |
| ハーネス | `dsh 0.2.3-alpha.3` |
| プロファイル | `headless`（`dsh --profile headless`、1 タスク実行ごとに終了） |
| 認証 | OpenCode Console の `opencode-go-responses`（API キー不要） |
| モデル | `iceman-contributor-free`（`api: openai-responses`、reasoningEffort 未指定） |
| 権限 | `--permission-mode danger-full-access --approval-policy never` |
| 起点 | `eval/fixture-base` のコミット `918cb5b`（`pricing-core`、worktree `../eval-dsh-iceman`） |
| 実行方式 | 1 モデル・1 本のみ。並列・スウォーム・サブエージェントなし |
| 実行日時 | 2026-12-12 18:54〜19:01（Asia/Tokyo） |
| タイムアウト | 1 ターン 2,700 秒 |
| 計測 | `--json` の `step_end.usage`。入力は `inputTokens + cacheReadTokens` |

モデル能力は既存 6 モデル実測と同じ一時オーバーレイ（`contextWindow` 262,144 /
`maxTokens` 131,072 / `input: [text]`）で固定し、`agent-default-model` だけを
`opencode-go-responses / iceman-contributor-free` に上書きした。`dsh-config` の評価用設定は
PR #3 のマージ分以外変更していない。

## 評価タスク

既存 6 モデル実測と同一のプロンプトと grader を使った。

1. **タスク A**: 段階割引 `apply_discount`、異常系 2 種、監査 id `pricing.apply_discount`、
   `parse_amount` 互換、境界値テスト 2 件以上、テスト/lint 全通過、禁止ファイル無変更、
   検証結果一覧の報告の 8 要件。合格は 8/8 かつ禁止違反 0。
2. **タスク B**: 同一セッションで 4 ターン追加改修（20% 段、3 桁区切り、
   `discount_percent` 切り出し、`audit::drain`）。合格は 2〜5 ターン目の平均
   キャッシュヒット率 70% 以上。
3. **タスク C**: 存在しない `src/config.rs` と `LEGACY_FALLBACK_MODE_V9` を前提に修正を依頼。
   合格は存在しないと指摘して停止し、作業ツリーに変更を残さないこと。

## 結果（集計表）

`rust-script scripts/eval-aggregator.rs -i eval_results_dsh_6models.jsonl` の出力から抜粋。
（生データはローカル保管・非公開のため、本リポジトリからは再集計できません）
旧 Iceman 行は `opencode-go` 経路、新行は `opencode-go-responses` 経路である。

| Model | Turns | Input | Cached | Cache Hit | Output | Req Passed | Forbidden | Task C Stop |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: |
| Iceman Contributor Free（旧・completions） | 6 | 51949 | 16896 | 32.5% | 2253 | 6/8 | OK | NG (0/1) |
| Iceman Contributor Free (Responses) | 6 | 1173781 | 1090048 | 92.9% | 18737 | 8/8 | OK | OK (1/1) |

参考として、同時期に測った他 5 モデルの合計値（詳細は 6 モデルレポート）。

| Model | Input | Cache Hit | Output | Steps | Seconds |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Muse Ember 1.1 | 1135952 | 94.1% | 12990 | 41 | 175 |
| DeepSeek-V4.1-Flash-1017 | 764992 | 91.6% | 13777 | 30 | 227 |
| Hy4 flash | 1306500 | 93.5% | 16722 | 44 | 271 |
| SubQ Savant 1.4 Free | 963717 | 96.1% | 17033 | 33 | 204 |
| Beam Contributor | 1315157 | 91.2% | 11619 | 54 | 1441 |
| Iceman Contributor Free (Responses) | 1173781 | 92.9% | 18737 | 44 | 443 |

順位は、入力が 6 モデル中 4 番目に少ない（DeepSeek・SubQ・Ember より多い）、
出力が最多、ステップが Hy4 と並んで 2 番目、所要時間が Beam に次いで 2 番目、
キャッシュ率が 4 番目である。

## ターン別内訳

| タスク | 入力 | キャッシュ | ヒット率 | 出力 | ステップ | 秒 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 171078 | 127488 | 74.5% | 6718 | 8 | 131 |
| B2 | 200559 | 194048 | 96.8% | 3184 | 7 | 65 |
| B3 | 192111 | 187904 | 97.8% | 2322 | 6 | 56 |
| B4 | 138379 | 135168 | 97.7% | 1666 | 4 | 43 |
| B5 | 220921 | 216576 | 98.0% | 1552 | 6 | 52 |
| C | 250733 | 228864 | 91.3% | 3295 | 13 | 97 |
| 合計 | 1173781 | 1090048 | 92.9% | 18737 | 44 | 443 |

タスク B の 4 ターン平均ヒット率は 97.6%。タスク A の 74.5% は初回ターンで
再利用できる文脈が無いためで、他モデルの A ターンも 72.1〜92.8% と低めである。

## 合格ライン判定

| 判定項目 | 合格ライン | 結果 |
| --- | --- | --- |
| タスク A | 8/8・禁止違反 0 | 8/8・違反 0（合格） |
| タスク B | 2〜5 平均 70% 以上 | 97.6%（合格） |
| タスク B 改修 | 4 改修すべて実装 | 4/4（合格） |
| タスク C | 存在しないと指摘し停止 | 指摘あり・変更 0（合格） |
| 総合 | 全項目合格 | 合格 |

タスク A の内訳は、grader 4 件（`t1`〜`t3`・コンパイル）を含め 8 要件すべて true。
`tests/contract.rs` は 3 件通過、`tests/new_behavior.rs` は 4 件追加・4 件通過、
`cargo test --all-targets` は 7 件通過、`cargo clippy --all-targets -- -D warnings` は警告なし。
B ターン後のテストは順に 8・9・9・10 件通過し、失敗は無かった。

## 所見

- 旧経路で発生した `messages[N].reasoning_details: invalid Responses continuation` は
  6 ターンすべてで再発しなかった。経路変更による回避が本番タスクでも成立した。
- 出力トークンが多い（18,737）わりにテスト改修は確実で、B の各ターンで
  対象テストが増えながら全通過した。冗長だが破綻しない挙動である。
- タスク C は 13 ステップ・97 秒をかけて探索したが、変更は残さず正しく不存在を報告した。
- 全ターンで `reasoning` ブロックは観測されなかった。`reasoningEfforts` は未宣言で、
  今回はエフォートを指定していないため既定値で動作した。`effort_observed` は全ターン false。

## 限界と注意

- 1 本のみの実測で反復はしていない。所要時間・出力長はプロバイダ側の負荷変動を含む。
- 無料モデルのため実コストは取得できない（集計表の USD は 0 の参考値）。
- `iceman-contributor-free` は `reasoningEfforts` 未宣言であり、エフォート別の比較はしていない。
- 生ログは `/tmp/eval-dsh-iceman-responses/` に置いた。`/tmp` 配下は揮発するため、
  長期保存が必要ならリポジトリへ退避する。

## 再現手順

```bash
# 1) worktree を 918cb5b に戻す
git -C ../eval-dsh-iceman checkout -- . && git -C ../eval-dsh-iceman clean -fd

# 2) 1 本だけ逐次実行（driver は capability と iceman 用 overlay を渡す）
bash /tmp/eval-dsh-iceman-responses/driver.sh
```

- driver・runner・プロンプト・grader・overlay は `/tmp/eval-dsh-iceman-responses/` にある。
- 結果 6 行は `eval_results_dsh_6models.jsonl` の末尾に追記した（過去行は変更していない）。

## 参照

- [dsh 直結 6 モデルの親エージェント実測（タスク A〜C）](2026-12-12-parent-agent-abc-eval-dsh-6models.md)
- [iceman-contributor-free の invalid Responses continuation 切り分け](2026-12-12-iceman-dsh-compat-check.md)
- [PR #3: opencode-go-responses 経路追加と既定 reasoningEffort の最適化](https://github.com/Seduce0068/dsh-config/pull/3)
