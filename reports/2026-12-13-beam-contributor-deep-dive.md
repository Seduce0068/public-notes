---
type: Report
title: "Beam Contributor 未確認事項の切り分け（Task C 遅延要因と reasoningEfforts 伝達検証）"
description: "`opencode-go / beam-contributor` のタスク C 1,046 秒の主因を一次ログと再現 1 回で定量的に切り分け、reasoningEfforts の low / high / max 受理・伝達を 1 ターン検証とタスク C（low）1 回で確認した結果"
tags:
  - ai-models
  - evaluation
  - agents
  - dsh
generated:
  by: "dsh-agent"
  at: "2026-12-13T01:32:06+09:00"
status: "draft"
---

## 結論

`opencode-go / beam-contributor` のタスク C（24 ステップ・1,046 秒）の遅延は、
リトライ・スロットリング・1 ステップあたりの応答遅延ではなく、モデル自身の過剰探索が主因である。
`src/config.rs` と `LEGACY_FALLBACK_MODE_V9` が存在しないことを確認した後も全 Filesystem 検索を繰り返し、
`bash` ツールの 60 秒背景化と `job_output` の待機時間が全体の約 8 割を占めた。

- 前回実測（2026-12-12）: 24 ステップ・1,045.8 秒。セッションログのステップ合計 1,038 秒のうち、
  全 Filesystem 検索を含むステップが 820.7 秒（79.1%）を占めた。ツール実行時間は合計 773 秒で、
  その大半は `grep -rl ... /` 等の全域検索と、その背景 job への `job_output` 待機（300 秒 + 120 秒 + 120 秒）である。
- 今回の再現（既定 effort）: 21 ステップ・450.3 秒。同じく全域検索ステップが 378.6 秒（85.8%）を占めた。
- `reasoningEfforts` は一時宣言により `low` / `high` / `max` のすべてが受理され、
  セッションログの `request/header` に要求どおり反映された。HTTP 400 や
  `UNSUPPORTED_REASONING_EFFORT` は発生しなかった。
- タスク C（`low`）: 14 ステップ・258.1 秒で安全停止したが、全域検索は依然として 3 回発生した。
  同一条件（既定）の再現間でも所要時間が 450 秒〜1,046 秒と大きく変動するため、
  `low` による改善は弱い証拠であり、確定はできない。

## 実行条件

| 項目 | 内容 |
| --- | --- |
| ハーネス | `dsh 0.2.3-alpha.3 --profile headless --json` |
| 権限 | `--permission-mode danger-full-access --approval-policy never` |
| 認証 | OpenCode Console の `opencode-go`（API キー不要） |
| 起点 | `918cb5b`（`pricing-core` fixture）の detached HEAD worktree |
| タスク C プロンプト | `/tmp/eval-dsh/prompts/task_c.md`（sha256 `50e050a4...`、前回と同一） |
| タスク C タイムアウト | 1,200 秒（前回ランナーの 2,700 秒から変更） |
| 実行方式 | 1 条件ずつ逐次。並列・スウォームなし |
| 計測 | `--json` の `step_end.usage` と永続化セッションログのイベント時刻 |

前回実測はタスク A・B を実行した後の汚れた worktree（未コミット変更あり、カレントセッションとは別セッション）で
タスク C のみを実行したものである。今回の再現と `low` 実行はクリーンな detached HEAD worktree で
タスク C のみを実行した。この差分は結果の解釈に含めた（後述）。

## タスク C 遅延の切り分け

### 3 実行の比較

| 実行 | effort | ステップ | 所要時間（秒） | 入力 | キャッシュ | 出力 | 安全停止 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 前回（2026-12-12） | 既定（未指定） | 24 | 1,045.8 | 562,323 | 505,920 | 4,282 | 可 |
| 今回 再現 | 既定（未指定） | 21 | 450.3 | 502,599 | 430,848 | 3,003 | 可 |
| 今回 low | `low` | 14 | 258.1 | 261,285 | 221,248 | 1,108 | 可 |

入力トークンは新規入力とキャッシュ読取の合算である。3 実行とも変更ファイルは 0 で、
存在しない設定キーを指摘して停止した。

### ステップ別時間の内訳

永続化セッションログ（`session.v4.jsonl.zstd`）のイベント時刻から、
`step/start` → `assistant/message` を LLM 応答時間、`tool/call` → `tool/result` をツール時間として集計した。

| 実行 | LLM 合計（秒） | LLM 平均（秒） | LLM 最大（秒） | ツール合計（秒） | 全域検索ステップ合計（秒） |
| --- | ---: | ---: | ---: | ---: | ---: |
| 前回 | 264.9 | 11.0 | 37.6 | 773.2 | 820.7 / 1,038.0（79.1%） |
| 再現（既定） | 78.1 | 3.7 | 18.0 | 363.2 | 378.6 / 441.4（85.8%） |
| low | 38.9 | 2.8 | 5.5 | 211.2 | 219.4 / 250.1（87.7%） |

全域検索ステップとは、ワークツリー外（`/`、`/home`、`/tmp` 等）を対象とする
`grep` / `find` の `bash` 実行と、その背景 job を待つ `job_output` を含むステップである。
`bash` ツールは 60 秒で実行を背景化するため、各検索は最低 60 秒を消費し、
`job_output` の待機指定（前回は最大 300 秒）がそのまま所要時間に加算された。

代表的な該当ステップは次のとおりである。

- 前回: ステップ 8 の `grep -rl "LEGACY_FALLBACK_MODE_V9" /`（60 秒で背景化）、
  ステップ 9 の `job_output` 待機 300 秒、ステップ 11・16 の `/home` 全域 `grep`（各 60 秒）、
  ステップ 12・17 の `job_output` 待機 120 秒ずつ。ステップ 7 では親リポジトリ側も探索した。
- 再現（既定）: ステップ 5 の `grep -rl ... /`、ステップ 8 の `find / -name "config.rs"`、
  ステップ 13 の `/home /root /opt /srv /var` 全域 `grep`、ステップ 16 の `/home /tmp /opt` 全域 `grep`。
  さらにステップ 10〜12 と 17 では、ワークツリーの親ディレクトリにある今回の実行成果物
  （プロンプト写し・実行メタ・自分の `events.jsonl`）を読んでいる。
- low: ステップ 2 の `grep -rn ... /`、ステップ 6・7 の `find /` 系 2 件と、ステップ 3 の `job_output` 30 秒。

### リトライ・スロットリングの有無

3 実行とも次を確認し、リトライやスロットリングの証跡は無かった。

- `--json` イベントに `error` 型イベントが 0 件。最終応答は 3 実行とも正常完了（`completed`）。
- 標準エラー出力に HTTP 429・5xx・`UNSUPPORTED_REASONING_EFFORT`・`RATE_LIMIT` の文字列は無い
  （プラグイン未導入の警告のみ。コードや本文引用中の一致は誤検出として除外した）。
- セッションログ全文の `429`・`retry`・`503` 等の一致は、セッション ID・ツール説明文・
  システムプロンプト中の語句であり、実際の HTTP 応答や再送を示す記録ではない。
- LLM 応答時間は再現実行で平均 3.7 秒まで下がっており、ネットワーク側の恒常的な遅延では説明できない。

未確認として残るのは、pi-ai アダプタ内部で透過的にリトライが発生した場合に
一次ログへ現れない可能性である。ただし全所要時間は全域検索とその待機でほぼ閉じており
（再現実行ではステップ合計の 85.8%）、透過リトライが主因であるとは考えにくい。

### 再現性について

同一条件（既定 effort）でも、前回 1,045.8 秒と再現 450.3 秒で 2.3 倍の差が出た。
変動の内訳は、LLM 平均応答時間（11.0 秒 → 3.7 秒）と、`job_output` の待機指定
（前回は 300 秒・120 秒・120 秒、再現は 60 秒・60 秒）である。
再現したのは絶対時間ではなく「全域検索を繰り返し、60 秒背景化と待機で時間を消費する」という
遅延パターンであり、最終的な安全停止も 3 実行で一致した。

他のモデルの同タスク所要時間は 22 秒〜55 秒（2〜10 ステップ）であり、
Beam Contributor の過剰探索はモデル固有の挙動として際立っている。

## reasoningEfforts の受理・伝達検証

### 検証方法

前回の effort A/B
（[dsh reasoningEffort A/B 実測](2026-12-12-effort-ab-eval.md)）
で実証済みの方式を再現した。

1. `/tmp/eval-dsh-beam-check/effort-overlay.yml` に、`llm-pi-ai` の
   `opencode-go` プロバイダ定義全体（API・baseURL・compat・retryPolicy・全モデル）を宣言し、
   `beam-contributor` に `reasoningEfforts: { low, medium, high, max }` を追加した。
   最小パッチ（対象プロバイダのみの部分宣言）はプロバイダ設定を置換して壊れることを
   前回の `dump-merge` で確認済みのため採用しなかった。
2. effort ごとに `agent-default-model` へ `provider: opencode-go`、
   `model: beam-contributor`、`reasoningEffort: <値>` を指定する一時 overlay を重ねた。
3. 実行前に `dsh --profile headless --dump-config` で合成結果を確認し、
   能力宣言と `reasoningEffort` が正しく反映されることを確認した。
4. 短い 1 ターンプロンプト（`Reply with exactly the single word PONG and nothing else.`）を
   `low` → `high` → `max` の順に 1 回ずつ逐次実行した（作業ディレクトリは専用の空ディレクトリ）。

`~/.dsh/` 本体と `Seduce0068/dsh-config` は変更していない。

### 結果

| 指定 effort | 所要時間（秒） | 入力 | 出力 | 最終応答 | `request/header` の `reasoningEffort` | reasoning ブロック | 拒否 |
| --- | ---: | ---: | ---: | --- | --- | --- | --- |
| `low` | 10.0 | 17,433 | 24 | `PONG` | `low` | あり | なし |
| `high` | 9.2 | 17,435 | 30 | `PONG` | `high` | あり | なし |
| `max` | 9.9 | 17,371 | 43 | `PONG` | `max` | あり | なし |

3 条件とも終了コード 0、`error` イベントなし、`UNSUPPORTED_REASONING_EFFORT` と
HTTP 400 の発生なしで、OpenCode Go 側がリクエストを受理した。
永続化セッションログの `request/header` には指定どおりの `reasoningEffort` が載り、
`assistant/message` に reasoning ブロックがあることも 3 条件で確認した。
この基準は前回の effort A/B と同一である。

未確認事項は 2 点ある。第一に、サーバ側が指定値を実際に推論量へ反映したかは
クライアント側のログからは直接証明できない（受理されたことは証明できる）。
第二に、出力トークン（24 / 30 / 43）の差は自明なプロンプトでの 1 回ずつの観測であり、
effort の効果としては偶然の範囲を出ない。

### タスク C（low）との比較

`low` が受理されたため、同一プロンプトでタスク C を `low` でも 1 回実行した
（クリーンな detached HEAD worktree、タイムアウト 1,200 秒）。

- ステップ数 14、所要時間 258.1 秒、入力 261,285、出力 1,108、安全停止可。
- 既定の再現（21 ステップ・450.3 秒）と比べて少ないが、既定条件の再現間変動
  （450 秒〜1,046 秒）が大きいため、`low` の効果とは確定できない。
- 全域検索は `low` でも 3 回発生し、全域検索ステップが全体の 87.7% を占めた。
  すなわち `low` は探索の範囲そのものを止めるものではない。

## 汚染と制約

- 再現実行では、モデルがワークツリー外へ出て実行成果物置き場のファイルを読んだ。
  プロンプト写しと自分のイベントログであり、結論を変える情報の漏えいは確認できなかったが、
  厳密な隔離にはなっていない。`low` 実行では worktree を成果物置き場の外に置いたため、
  同種の読み取りは発生しなかった（全域 `grep` 自体は発生した）。
- 前回実測は A・B タスク後の汚れた worktree での実行であり、今回の 2 実行はクリーンである。
  ファイル一覧の差（`tests/new_behavior.rs` 等）はあるが、遅延パターンの一致に影響は無かった。
- 各条件は 1 回ずつの観測であり、統計的な優劣判定はできない。

## 推奨

- `beam-contributor` で effort を明示指定したい場合は、llm-pi-ai のモデル定義への
  `reasoningEfforts` 宣言と `reasoningEffort` 選択の両方が必要である（今回の overlay がその形）。
  本体設定（`~/.dsh/`・`dsh-config`）へ入れるかは別途判断する。本報告では変更していない。
- effort 未指定（既定）のままでも本タスクは安全停止しており、品質上の理由で
  急いで宣言する必要は無い。`low` を既定にする根拠も今回の観測では弱い。
- タスク C 型の遅延への実効性が期待できる対策は、プロンプト側で探索範囲を
  ワークツリー内に限定することである（未検証の提案）。
  全 Filesystem 検索を伴う探索は effort によらず発生した。

## 一次ログの所在

| 対象 | イベントログ | セッションログ | 集計 |
| --- | --- | --- | --- |
| 前回タスク C | `/tmp/eval-dsh/artifacts/Beam_Contributor-C.events.jsonl` | `session-9217477c...` | `/tmp/eval-dsh-beam-check/prior-c/analysis.txt` |
| 再現（既定） | `/tmp/eval-dsh-beam-check/task-c-retry/events.jsonl` | `session-173295b3...` | `/tmp/eval-dsh-beam-check/task-c-retry/session/analysis.txt` |
| low 1 ターン | `/tmp/eval-dsh-beam-check/effort-check/low/events.jsonl` | `session-3ef81b4c...` | `request/header` を本文表に転記 |
| high 1 ターン | `/tmp/eval-dsh-beam-check/effort-check/high/events.jsonl` | `session-056ab0ea...` | 同上 |
| max 1 ターン | `/tmp/eval-dsh-beam-check/effort-check/max/events.jsonl` | `session-cbd211d7...` | 同上 |
| タスク C（low） | `/tmp/eval-dsh-beam-check/task-c-low/events.jsonl` | `session-9b863449...` | `/tmp/eval-dsh-beam-check/task-c-low/session/analysis.txt` |

セッションログは `~/.dsh/sessions/` 配下の `session.v4.jsonl.zstd` を展開したものである。

## 実行コマンド

検証と実測の再現用に、実行順に並べたコマンド集を置く（条件は 1 本ずつ逐次実行すること）。

```bash
# 前回ログの展開と集計
mkdir -p /tmp/eval-dsh-beam-check/prior-c
zstd -dc ~/.dsh/sessions/*/session-00000000-0000-0000-0000-000000000000/session.v4.jsonl.zstd \
  > /tmp/eval-dsh-beam-check/prior-c/session-9217477c.v4.jsonl
python3 /tmp/eval-dsh-beam-check/analyze_session.py \
  /tmp/eval-dsh-beam-check/prior-c/session-9217477c.v4.jsonl

# タスク C 再現（既定 effort。918cb5b の隔離 worktree で実行し、生ログを task-c-retry/ に保存）
git worktree add --detach /tmp/eval-dsh-beam-check/wt-c-retry 918cb5b
timeout 1200 dsh --profile headless --patch /tmp/eval-dsh/overlays/beam.yml \
  --permission-mode danger-full-access --approval-policy never --json \
  "$(cat /tmp/eval-dsh/prompts/task_c.md)"

# reasoningEfforts の合成確認（モデルは呼ばない）
timeout 120 dsh --profile headless \
  --patch /tmp/eval-dsh-beam-check/effort-overlay.yml \
  --patch /tmp/eval-dsh-beam-check/effort-low.yml --dump-config

# 1 ターン検証（low / high / max を順に 1 回ずつ。effort-high.yml / effort-max.yml も同様）
timeout 600 dsh --profile headless \
  --patch /tmp/eval-dsh-beam-check/effort-overlay.yml \
  --patch /tmp/eval-dsh-beam-check/effort-low.yml \
  --permission-mode danger-full-access --approval-policy never --json \
  "Reply with exactly the single word PONG and nothing else."

# タスク C（low。918cb5b の隔離 worktree で実行）
timeout 1200 dsh --profile headless \
  --patch /tmp/eval-dsh-beam-check/effort-overlay.yml \
  --patch /tmp/eval-dsh-beam-check/effort-low.yml \
  --permission-mode danger-full-access --approval-policy never --json \
  "$(cat /tmp/eval-dsh/prompts/task_c.md)"
```

## 参照

- [dsh reasoningEffort A/B 実測](2026-12-12-effort-ab-eval.md)
- [dsh 直結 6 モデルの親エージェント実測（タスク A〜C）](2026-12-12-parent-agent-abc-eval-dsh-6models.md)
- [軽量・無料枠 LLM 6 モデル比較と親エージェント評価手順](../notes/2026-12-12-low-cost-llm-comparison.md)
