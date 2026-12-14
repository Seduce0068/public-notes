---
type: Report
title: "iceman-contributor-free の invalid Responses continuation 切り分け"
description: "reasoning_details の index 飛びが 400 を招くことを送信ペイロードの再送実験で特定し、openai-responses 経路では 3 連続ツール呼び出しが成功することを実測する"
tags:
  - dsh
  - iceman
  - troubleshooting
generated:
  by: "dsh-agent"
  at: "2026-12-12T18:20:00+09:00"
status: "draft"
---

## 結論

- 400 `messages[12].reasoning_details: invalid Responses continuation` の直接原因は、
  assistant メッセージに再送した `reasoning_details` の **`index` が 0, 3 のように飛んでいる**こと。
  サーバーはこの配列から Responses の continuation を再構成するため、中間位置が欠けると 400 になる。
- `reasoning_details` の値は OpenCode Go の chat-completions 応答が返したものを dsh がそのまま保存・再送している。
  dsh が `index` を捏造しているわけではない（送信実測で一致）。
- `api: openai-responses` の経路では同じ `iceman-contributor-free` が
  **4 ステップ・ツール 3 連続・26 秒で完走**した。登録経路を responses に変える回避策は実測で有効。
- `compat`（`supportsDeveloperRole` / `maxTokensField`）は `reasoning_details` の送信可否に関与しない。
- 根本原因は OpenCode Go 側の自己整合性（index 飛びを返し、その再送を拒否する）にあり、
  dsh / llm-pi-ai は回避策を持てるが、設定変更だけでも回避可能。

## 調査対象と方法

- 既存ログ: `/tmp/eval-dsh/artifacts/Iceman_Contributor_Free-A.events.jsonl` と対応セッションログ。
- コード: インストール済み `@deepseek-ai/dsh-llm-pi-ai` 配下の
  `@earendil-works/pi-ai`（`openai-completions.js`、`openai-completions-reasoning.js`、`openai-responses-shared.js`）。
- 実測: `/tmp/eval-dsh-iceman-check/responses-overlay.yml`（一時オーバーレイのみ）で
  `dsh --profile headless` を実行。`dsh-config` 本体と既存評価レポート・JSONL は変更していない。
- 送信ペイロードの捕捉: baseURL だけをローカル中継プロキシ（`127.0.0.1:8899` -> `https://opencode.ai`）へ向け、
  リクエスト本文を記録（`Authorization` 等の認証ヘッダは伏せた）。API キー・トークンは出力していない。

## 事実 1: 既存ログに残っていた reasoning の実体

`Iceman_Contributor_Free-A.events.jsonl` には reasoning の本文とツール呼び出しだけが残り、生の送信ペイロードは無い。
対応するセッションログ（`session-55649cce-480f-43a5-ba1a-9873d9a00445`）の `assistant/message` には
`source.replayState` があり、`thinkingSignature` として次が保存されていた（要点のみ）。

- ステップ 1 応答（受理された再送）: `reasoning.summary` が `index: 0`、`reasoning.encrypted` が `index: 1`。
- ステップ 2 応答（次のステップで拒否された再送）: `reasoning.summary` が `index: 0`、
  `reasoning.encrypted` が `index: 3`。
- 400 はステップ 3 のリクエストで発生しており、メッセージ並びから `messages[12]` は
  ステップ 2 の assistant メッセージ（上記の 0, 3 を運ぶメッセージ）に相当する。

各エントリの構造（実測値の型）は次のとおり。

| キー | 型 | 例・内容 |
| --- | --- | --- |
| `type` | string | `reasoning.summary` または `reasoning.encrypted` |
| `format` | string | `openai-responses-v1` |
| `id` | string | `rs_...`（Responses の reasoning item id） |
| `index` | number | 出力内の位置。問題時は summary が 0、encrypted が 3 |
| `opencode` | object | `{"position": 0}`（OpenCode Go 固有のメタデータ） |
| `summary` | string | summary エントリのみ |
| `data` | string | encrypted エントリのみ。暗号化された reasoning の base64 |

dsh の `resolveReasoningReplay` は保存済み配列をそのまま `assistantMsg.reasoning_details` に代入する
（`openai-completions.js`）。`compat` による分岐はこの代入には無い。

## 事実 2: openai-responses 経路の実測

`opencode-go-responses`（`api: openai-responses`）へ `iceman-contributor-free` を定義し、
既定モデルに指定して 4 段階のスモークテスト（一覧 -> Cargo.toml 読込 -> 行数カウント -> 要約）を実行した。

- 結果: **4 ステップ、ツール呼び出し 3 連続、26 秒、`turn_end` は `completed`**。
- 送信は `POST /inference/go/openai/v1/responses`。履歴は `reasoning` アイテム
  （`id` / `type` / `status` / `encrypted_content` / `content` / `summary`）と
  `function_call` / `function_call_output` として再送され、サーバーはすべて受理した。
- この経路には `reasoning_details` フィールド自体が存在しない。

## 事実 3: openai-completions 経路の再現と index の切り分け

同じ `iceman-contributor-free` を `opencode-go`（`api: openai-completions`）で実行した。

- 同一の 4 段階スモークテスト: 5 ステップで完走。再送された `reasoning_details` はすべて `index: 0, 1`。
- 元の評価タスク A（`/tmp/eval-dsh/prompts/task_a.md`）を再実行: **`messages[14].reasoning_details:
  invalid Responses continuation` で 400 を再現**（46 秒）。
- 失敗した `messages[14]` の `reasoning_details` は `index: 0`（summary）と `index: 3`（encrypted）。
  それ以前に再送された 2 メッセージはいずれも `index: 0, 1` で受理されていた。
- 捕捉した失敗リクエスト本文を、ヘッダだけ整えて Node から同一エンドポイントへ再送した結果:

| 変形 | 結果 |
| --- | --- |
| 原状（`index: 3`） | HTTP 400 `messages[14].reasoning_details: invalid Responses continuation` |
| `index` を 3 -> 1 に正規化 | HTTP 200（SSE で応答が流れる） |
| encrypted エントリを削除（summary のみ） | HTTP 200 |

同じ本文で `index` だけを変えた結果が変わるため、原因は `index` の飛びである。
なお `opencode` / `format` / `id` は変えていない。

## 原因の説明

OpenCode Go の chat-completions 互換層は、`reasoning_details` を Responses の continuation として解釈する。
各エントリの `index` は元の Responses 出力内の位置を表すため、`0, 3` のように飛んでいる配列は
「中間のアイテムが欠けた continuation」とみなされ無効になる。`0, 1` の連続なら有効。

- 飛んだ `index` を返したのは OpenCode Go 自身の応答であり、dsh はそれを保存して忠実に再送している。
- dsh 側の `appendOpenAIReasoningDetail` は同種の連続デルタをマージして先頭の `index` を保持する。
  保存後に飛びが見えることの一因になり得るが、値そのものはストリーム由来で、dsh の捏造ではない。
- `api: openai-responses` では `reasoning_details` を使わず完全な reasoning アイテムを再送するため、
  この検証を踏まない。

## 次の対応の判定

- **dsh-config の経路変更で直るか**: 直る。`iceman-contributor-free` を `opencode-go-responses`
  （`api: openai-responses`）へ登録する運用が、今回の実測（4 ステップ完走）で有効と確認できた。
- **dsh / llm-pi-ai の改修が必要か**: 必須ではないが、completions 経路で
  `format: openai-responses-v1` の details を再送する際に `index` を 0 起点へ正規化する、
  または encrypted エントリを落とす mitigated な選択肢は設計する価値がある（今回の実験では後者も 200）。
- **OpenCode Go 側の制約か**: 根本原因はここ。index が飛んだ reasoning_details を返し、
  その再送を拒否する不整合があるため、プロバイダへ報告するのが筋。
- **compat 設定の影響**: 無い。`supportsDeveloperRole` / `maxTokensField` は
  `reasoning_details` の送信を左右しない。

## 再現手順と証跡

```bash
# 1) responses 経路（一時オーバーレイのみ。dsh-config は変更しない）
cd /tmp/eval-dsh-iceman-check/worktree
export OPENCODE_CONSOLE_TOKEN=$(~/.local/share/opencode-console/cli/opencode-console token)
dsh --profile headless --patch /tmp/eval-dsh-iceman-check/responses-overlay.yml \
  --permission-mode danger-full-access --approval-policy never --json '<スモークテストのプロンプト>'

# 2) completions 経路の再現（同じ作業ツリー）
dsh --profile headless --patch /tmp/eval-dsh-iceman-check/completions-overlay.yml \
  --permission-mode danger-full-access --approval-policy never --json "$(cat /tmp/eval-dsh/prompts/task_a.md)"

# 3) 捕捉済み本文の再送（index だけ変える）
node /tmp/eval-dsh-iceman-check/probe.js original
node /tmp/eval-dsh-iceman-check/probe.js normalized
```

- 成果物: `/tmp/eval-dsh-iceman-check/responses-overlay.yml`、
  `completions-overlay.yml`、`proxy.js`、`probe.js`、`requests.log.jsonl`、
  `smoke-responses.jsonl`、`taskA-completions.jsonl`。
- 補足: `/tmp` 配下は揮発するため、長期保存が必要ならリポジトリへ退避する。

## 未確認・制約

- 生の SSE ストリームを保存していないため、OpenCode Go が `index: 3` を割り当てた内部要因
  （出力アイテムの並び）は未確認。判明しているのは保存済み値と、それが 400 の原因であること。
- 実測はローカル中継プロキシ経由（baseURL のみ変更）。プロキシはヘッダと本文をそのまま転送しており、
  認証も透過したが、経路自体の差はゼロではない。
- `index` の正規化はサーバーの検証を回避できることを示しただけで、意味的な正しさ
  （元の reasoning の対応関係）までは保証しない。
