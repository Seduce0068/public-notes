---
type: Note
title: "Gemini 系 4 経路のクォータ境界と規約"
description: "Gemini アプリ、Antigravity の Claude 枠と Gemini 枠、Gemini API クレジットは別枠であることを一次資料で確認し、許可される連携と禁止される連携を整理する。"
tags:
  - gemini
  - antigravity
  - quota
  - terms
  - policy
generated:
  by: opencode
  at: "2026-12-05T00:08:58+09:00"
status: "draft"
---

## 結論

- クォータは **4 つの別枠**。Gemini アプリ、Antigravity の Gemini 系モデル、
  Antigravity の Claude 枠、Gemini API のクレジットは、それぞれ別の契約と
  上限で動く。片方の残量は他方に振り替えられない。
- 規約上いちばん危ないのは **Antigravity の OAuth トークンを取り出して
  外部ツールのプロバイダとして使うこと**。これは Additional Terms が名指しで禁止する。
- 逆に、**未改変の Antigravity を CLI（headless）やサブエージェントとして
  別ハーネスから呼ぶ**ことは明示的に許可されている。連携するならこの形にする。
- Gemini API の無料枠は入力が製品改善に使われ、人間のレビュー対象になり得る。
  機密・個人情報は無料枠に送らない。業務利用は Paid Services が前提。

## クォータの境界

| 経路 | 契約 | 上限の単位 | 他経路との関係 |
| --- | --- | --- | --- |
| Gemini アプリ | Google One / Google AI Pro・Ultra | アプリ内の利用上限（モデル・機能別） | API キーは発行されない。API 残量とは無関係 |
| Antigravity（Gemini 系） | Antigravity のプラン | エージェント枠。5 時間ごと＋週次（Pro 以上）、無料は週次ベースライン | アプリの上限とは別。AI クレジットの追加購入は上位プランのみ |
| Antigravity（Claude 枠） | Anthropic の条件も適用 | 第三者パートナーモデル枠。Pro は非トライアルのみ | Gemini 枠とは別。Enterprise はトークン従量で別課金 |
| Gemini API | AI Studio / Cloud Billing | プロジェクト単位の RPM/TPM とクレジット | サブスクの特典ではない。無料枠と有料枠も別 |

補足:

- Antigravity の料金ページは「Rate limits and AI credit pools vary by plan,
  trial status, and task complexity」と明記し、プランごとに別プールであることを示す。
- Claude Sonnet 5.5 / Opus 5.5 は「paid Google AI Pro for non-trial
  subscriptions only」で、無料トライアルでは使えない。
- Gemini API は EEA・スイス・英国の利用者に API クライアントを提供する場合、
  Paid Services のみ許可される。
- Google AI Pro は Gemini アプリと Antigravity の特典であり、Gemini API の
  クレジットではない。API の残高は AI Studio / Cloud Billing 側で別に確認する。

## 規約の要点

### Gemini API

Gemini API Additional Terms（2026-03-23 発効）:

- 「Use of Google AI Studio and Gemini API is for developers building with
  Google AI models for professional or business purposes, not for consumer use.」
  個人の消費者向けアプリの backend として使うものではない。
- 無料枠（AI Studio の直接利用、unpaid quota）は Unpaid Services と定義され、
  送信内容が製品・モデル改善に使われる。レビュー目的で人も読む。
- 有料枠（Paid Services）は、限られた例外を除き、プロンプトを製品改善に使わない。
- 出力の帰属表示や Grounding の制約など、機能ごとの追加条件がある。

### Antigravity

Google Antigravity Additional Terms:

- 禁止: 「using entitlements or credentials (such as OAuth tokens) provided by
  the Antigravity service directly within third-party software, tools, or
  services outside the official Antigravity runtime」。
- 禁止: ランタイムの改変・回避、外部エージェントループや推論 backend のための
  「raw model proxy」としての再利用、 entitlement の共有・プール・再販。
- 許可: 未改変のハーネスをサポートされたインターフェースで動かすこと。
  第三者の UI で包む（agent client protocol 経由）、別ハーネスから
  tool / subagent として呼ぶ、CLI を headless で使う、custom agents・MCP・
  skills・rules・hooks・plugins で拡張する、など。
- Claude など第三者モデルを選ぶと、そのモデルの条件（Anthropic の
  commercial terms）も適用される。
- Interactions は Google の製品改善に使われ得る。設定でオプトアウトできるが、
  サービス提供のための利用は残る。機密情報を入れない。

### Gemini アプリ

- Google 利用規約（2024-05-22 改定で AI 関連を統合）が適用される。
  保護機構の回避、robots.txt に反する自動アクセス、モデルのリバースエンジニアリング、
  AI 出力を使ったモデル開発などを禁止する。
- アプリは API ではない。OAuth や Cookie を使って外部ツールから叩く形は
  「bypassing our systems or protective measures」に当たり得る。
- データの扱いは Gemini Apps Privacy Hub に従う。履歴の自動削除、人によるレビュー、
  サービス提供者への委託などの条件がある。

## 許可される連携の形

| やりたいこと | 判定 | 理由 |
| --- | --- | --- |
| Antigravity CLI を headless で subagent から呼ぶ | 可 | Additional Terms が明示的に許可 |
| Antigravity を ACP 対応 UI で包む | 可 | 未改変ハーネスのサポートインターフェース |
| Antigravity の OAuth トークンを opencode の provider に登録 | 不可 | 第三者ソフトへの entitlement 持ち出しを名指しで禁止 |
| Antigravity を raw model proxy として外部ループに接続 | 不可 | 「repurposing the Antigravity harness」に該当 |
| Gemini アプリを自動操作して API 代わりにする | 不可 | 保護機構の回避・自動アクセスに該当し得る |
| Gemini API の有料キーを業務データで使う | 可 | Paid Services。学習利用の対象外 |
| Gemini API の無料枠に機密情報を送る | 避ける | Unpaid Services は改善利用・人レビューの対象 |

## 運用への影響

- Antigravity の Claude 枠・Gemini 枠を opencode から使いたい場合は、
  トークン抽出ではなく **Antigravity CLI を subagent / tool として呼ぶ**。
  モデル選択とクォータ消費は Antigravity 側に閉じる。
- Gemini API のキーは、機密性の低い処理か有料枠に限定する。
  無料枠は「公開情報の下書き」までにする。
- Gemini アプリは人手の窓口として使う。自動化はしない。
- Antigravity の残量は Claude 枠と Gemini 枠を別々に数える。
  「Gemini が余っているから Claude も使える」は成り立たない。

## Antigravity の 5 時間・週次枠

- 枠は「5 時間ごとの回復」と「週次上限」の二重。5 時間だけを見て使い切ると、
  週次の天井で数日止まる。重い Neon High の数セッションで週次が大きく減る
  という報告がある（具体的な割合は公式未公開）。
- 別枠として、Antigravity の Gemini 枠、Antigravity の Claude / GPT 枠、
  Gemini アプリの Task（Gemini 4 Neon）、AI クレジットがある。Claude 枠と Gemini 枠が別なのは
  料金ページと CLI で確認できる。Task の正確な上限は未確認。
- 守り方:
  - プロジェクト直下に `.antigravityignore` を置く。`agy` 1.5.24 のバイナリに
    文字列があり、機能として存在する。
  - 軽い確認は Hydrogen / Low、設計・監査だけ Neon / High。
  - 1 タスク 1 スレッド。150k トークン前で切り、別件は `/btw`。
  - `agy --agent` のカスタムエージェントは消費が重いという報告がある。
    4 倍という数字は未検証。薄い `AGENTS.md` ＋ Skills を優先する。
  - `/usage` で残量を見る。`useG1Credits` は通常オフ。
- 5 時間待ちの間は、Gemini アプリの Task モード（Gemini 4 Neon）へ `HANDOFF.md` を渡す。
  自動リレーはない。Drive 同期に `.git` と `node_modules` を入れない。
- 2026-12-01 の規約改定で、Antigravity の停止は Google アカウント全体に
  波及しないこと、未改変ハーネスを ACP / headless で呼ぶことが認められた
  （原文で確認）。複数アカウントの自動ローテーションと OAuth の外部利用は禁止。
- 参照: [@29meat_ai の教科書](https://x.com/29meat_ai/status/2128851836249534940)。

## Colab の Antigravity CLI

2026-12-02 に、Colab の全ランタイムへ Antigravity CLI（`agy`）が同梱された。
無料枠を含む全プランで使えるが、**Colab の計算資源と Antigravity のモデル枠は別**。

- モデルは Antigravity 側のアカウント／プランで決まる。無料は Gemini 4 Hydrogen、
  Google AI Pro / Ultra は Carbon・Neon・Orchestrator も使える。
- Colab Pro などの Colab プランは GPU と実行時間を変えるが、Antigravity の
  モデル枠を増やさない。
- 逆に **Google AI Pro は Colab の compute unit を付ける**。2026-12-05 に
  `colab --auth=adc usage` で 199.76 units（usage rate 0.00/hr）を確認した。
  これは Colab の GPU/TPU 用で、Gemini API のクレジットでも Antigravity の
  モデル枠でもない。無料トライアル中は Colab 特典の対象外なので注意する。
- 初回は Google OAuth か GCP プロジェクト（ADC）でサインインする。
  認証はランタイム限りで、`colab exec` から OAuth は完了できない。
- 利用規約画面の Interactions データ収集同意は初期オン。業務では外す。
- 無料枠は SSH シェル・リモートデスクトップ・Web UI 主体の操作を禁止する。
  `agy` は Colab のノートブック UI のターミナルで使う。
- OAuth トークンを VM から取り出して外部ツールに渡すのは、Antigravity の
  Additional Terms が禁じる entitlement の持ち出しに当たる。

## プロンプトプロキシ

窓口の違いを吸収する CLI を `~/.config/opencode/scripts/gemini-proxy.py` に置いた。
プロンプトを渡す先を、規約とクォータに合わせて選ぶ。

| 経路 | 使う条件 | 実装 |
| --- | --- | --- |
| `api` | 短いテキスト処理。再現性が要る | Gemini API。429/5xx は次のモデルへ |
| `antigravity` | ローカルのファイル・コマンドを見る | `agy -p`。ツール／サブエージェントとして呼ぶ |
| `colab` | ノートブック・GPU が前提 | バッチを作り、Colab のターミナルで人が実行 |
| `app` | Web 参照・調査 | バッチを作り、Gemini アプリで人が実行 |

```bash
gemini-proxy.py route "このリポジトリのテストを直して"
gemini-proxy.py run --route antigravity --cwd ~/repo "失敗しているテストを特定して"
gemini-proxy.py relay --surface app "最新のAI規制を3点で整理して"
gemini-proxy.py save <batch> answer.txt
```

- `--profile` で `review` / `research` / `writing` / `plan` / `extract` の
  system instruction を前置する。
- 機密は `--confidential --paid` を付けた API か、管理条件を確認した窓口だけ。
- リレーのバッチは `~/.local/share/gemini-proxy/`、実行ログは `runs.jsonl`。
  ログは経路・モデル・時間・トークン・文字数だけで、本文は残さない。
- 実測: API `gemini-3.6-flash` 2.69 秒、Antigravity `hydrogen-low` 34.2 秒
  （入力 22k トークン）。短文の連発は API、コード作業は Antigravity が向く。

## 接続方式の再確認（2026-12-05 追記）

規約と CLI / ACP の実挙動を再確認した。結論は前節までと変わらないが、
`agy` 1.5.24 の実測で確定した事実と、前回記録の誤りを訂正する。

### 規約の原文（再取得）

[Google Antigravity Additional Terms](https://antigravity.google/terms) 第 6 条の原文:

- 禁止 (a): 「using entitlements or credentials (such as OAuth tokens) provided by
  the Antigravity service directly within third-party software, tools, or services
  outside the official Antigravity runtime」
- 禁止 (b): 「modifying or bypassing the Antigravity runtime, or repurposing the
  Antigravity harness to act as a raw model proxy for an external agent loop or
  inference backend」
- 禁止 (c): 個々の entitlement を複数ユーザーで共有・プール・再販すること。
- 許可: 「running the unmodified Antigravity harness through its supported
  interfaces—such as wrapping it with a third-party user interface (e.g., via
  agent client protocol), calling it as a tool or subagent from another harness,
  using the Antigravity CLI in headless mode, or configuring it through supported
  customization and extension mechanisms」。
- 違反時の措置: 「suspension of your Antigravity access with an appeal path for
  re-enablement. This will have no impact on your broader Google account.」

つまり **ACP 経由のラップ・別ハーネスからの tool/subagent 呼び出し・headless CLI は
3 つとも明示許可**であり、禁止は「トークン持ち出し」と「raw model proxy 化」の 2 点に集約される。

### DSH から CLI で呼ぶ

- 規約: 可。「using the Antigravity CLI in headless mode」と「calling it as a tool or
  subagent from another harness」の両方に該当する。
- 既存手段: `~/.config/opencode/scripts/agy-task.sh` が `agy --mode plan -p "$*"
  --output-format text` を実行する。DSH の bash ツールからそのまま呼べる。
- DSH のサブエージェント（モデル登録）にはできない。サブエージェントは
  `list_subagent_models` のプロバイダ（opencode-go / console-nvidia / console-google /
  amd / logfare）だけを選ぶ。Antigravity はプロバイダではないため、
  **ツール呼び出し（bash 経由）として使う**のが正しい形。
- 構造化出力は `--output-format json` と `--json-schema` が使える。

### ACP のやり方（実測済み）

`agy acp` は stdio で JSON-RPC を話す ACP サーバー。2026-12-05 に
`--disable-telemetry` で起動し、initialize → session/new → session/prompt を通した。

実測結果:

- `initialize` は protocolVersion 1 で応答。agentInfo は
  `Antigravity ACP Server 1.5.24`。認証方式は oauth-personal / oauth-business /
  gemini-api-key / agent-platform の 4 種。
- `session/new` の戻りに `models`・`modes`・`configOptions` が入る。
  `configOptions` の `model` は Neon / Carbon / Hydrogen / Orchestrator（Neon・Carbon・
  Argon）/ Claude Opus 5.5 / Claude Sonnet 5.5 の 8 種、`thought_level` も選べる。
  `modes` は default / accept-edits / plan。
- モデルは `session/set_config_option`（params: `sessionId` / `configId: "model"` /
  `value`）で切り替える。`agy acp` は `--settings` を受け付けないため、
  モデル指定はこのメソッドで行う。
- `session/prompt` は `session/update` 通知でストリームし、最後に
  `stopReason` と `usage` を返す。
- 必要なもの: **ACP クライアント**。ACP はエディタ側がエージェントのサブプロセスを
  起動する構造で、`agy acp` はエージェント側。DSH web には ACP クライアント機能が
  ない。DSH TUI は `registerBackend()` でバックエンドを登録できる受け皿を持つが、
  同梱バックエンドは `claude` / `codex` のみで ACP 実装は入っていない。
  したがって DSH から ACP を使うには、Zed などの ACP 対応クライアントか、
  DSH TUI 用の ACP バックエンドを自作する必要がある。

最小の ACP クライアント（Python、要点のみ）:

```python
proc = subprocess.Popen(["agy", "acp", "--disable-telemetry"], stdin=PIPE, stdout=PIPE, text=True)
send({"jsonrpc": "2.0", "id": 1, "method": "initialize",
      "params": {"protocolVersion": 1, "clientCapabilities": {"fs": {"readTextFile": False}}}})
send({"jsonrpc": "2.0", "id": 2, "method": "session/new",
      "params": {"cwd": "/tmp", "mcpServers": []}})
sid = result["sessionId"]
send({"jsonrpc": "2.0", "id": 3, "method": "session/set_config_option",
      "params": {"sessionId": sid, "configId": "model", "value": "gemini-4-hydrogen"}})
send({"jsonrpc": "2.0", "id": 4, "method": "session/prompt",
      "params": {"sessionId": sid, "prompt": [{"type": "text", "text": "..."}]}})
```

`session/request_permission` には自動で同意しない設定にした。ACP クライアントを
自作するときは、この要求を必ず人間かポリシーに戻す。

### ミートプロンプトプロキシの要否

- Antigravity を DSH から使うだけなら **不要**。`agy -p` を直接呼べばよく、
  人手の中継も opencode 経由も挟まない。
- `gemini-proxy.py` の `antigravity` ルートは `agy -p` を subprocess で実行するだけで、
  OAuth トークンの抽出や OpenAI 互換エンドポイントの提供をしない。規約適合。
  raw model proxy に当たるのは、トークンを取り出して外部ループへモデル API として
  晒す実装であり、この形ではない。
- プロキシが残る価値は規約ではなく運用にある。窓口の自動選択（api / antigravity /
  colab / app）、プロファイル別の system instruction、実行ログ、人手用バッチ作成。
  Antigravity の枠が尽きたら Gemini アプリの Task へ渡す経路は、API がないため
  **人手リレーが必要なまま**残る。
- opencode の「ミートプロンプトプロキシ」は、無料モデルへプロンプトを渡す中継の意味で
  使っている。Antigravity の直接呼び出しはこの層を迂回するので、
  opencode の役割は Antigravity 以外（Zen 等の無料モデル）に限定される。

### 制約（実測と原文）

- **入力の固定コストが大きい**。「ACP_OK と返せ」だけの指示で
  inputTokens 25,120、outputTokens 192、thoughtTokens 188、totalTokens 25,312 だった。
  システムプロンプトとツール定義が毎回載るため、短文の連発はコスト効率が最悪になる。
  コンテキスト上限は 1,048,576（1M）。
- **クォータは 2 グループ × 2 窓**。`agy usage --json` で確認した構造は
  「Gemini Models」（Neon / Carbon / Hydrogen / Orchestrator 3 種）と
  「Claude and GPT models」（Opus 5.5 / Sonnet 5.5）の 2 グループで、
  各グループに weekly と 5h のバケットがある。原文の説明は
  「Within each group, models share a weekly limit and a 5-hour limit. Quota is
  consumed proportionally to the cost of the tokens. Thus, limits will last longer
  with shorter tasks or using more cost-effective models.」。
  安いモデルと短いタスクで同じ枠が長く持つ。
- **Interactions はレビューされ得る**。第 5 条で Google の従業員・委託先が
  Interactions を閲覧・利用できると明記。機密情報を入れない。
  Telemetry を切ってもサービス提供のための利用は残る。
- **第三者モデルは追加条件**。Claude を選ぶと Anthropic の commercial terms も適用される。
- `--dangerously-skip-permissions` は全ツール承認を自動化する。ACP クライアントや
  自動化では既定で使わない。
- `--sandbox` で端末制限付きの実行にできる。

### 前回記録の訂正

- 前回「`agy --help` に `usage` サブコマンドが見えないため `/usage` は TUI 内スラッシュ
  コマンド扱い（未確認）」と書いたが、**誤り**。`agy usage --json` は CLI サブコマンドとして
  存在し、残量とリセット時刻を構造化して返す。1 週間の手動記録は不要になり、
  自動記録に置き換えられる。
- クォータの「4 つの別枠」のうち、Antigravity 内は 2 グループ × 2 窓の 4 バケットである
  ことを `agy usage --json` で確認した。

## 未確認

- Gemini API の無料枠と有料枠の具体的な RPM/TPM は、プロジェクトとリージョンで
  変わる。AI Studio の Quotas 画面で確認する。
- Antigravity の 5 時間枠・週次枠の正確な数値は非公開で、プランと容量で変動する。
- Google AI Pro に API クレジットが付くという記述は、今回参照した一次資料には
  見当たらなかった。付与がある場合は AI Studio 側の表示を正とする。

## 参照

- [Gemini API Additional Terms of Service](https://ai.google.dev/gemini-api/terms)
- [Google Antigravity Additional Terms of Service](https://antigravity.google/terms)
- [Google Antigravity Pricing](https://antigravity.google/pricing)
- [Google Terms of Service](https://policies.google.com/terms)
- [Gemini Apps Privacy Hub](https://support.google.com/gemini/answer/13594961)
