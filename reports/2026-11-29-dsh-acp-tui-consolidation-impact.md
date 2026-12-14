---
type: Report
title: "DSH の TUI 核・Zed ACP・Web 2 インスタンス統合の影響範囲調査"
description: "TUI 核 Web UI 仮説、Zed ACP で使える IDE 機能、dsh web 統合時の変更対象と受け入れ条件を出典付きで整理した調査報告"
tags:
  - dsh
  - acp
  - zed
  - tui
  - consolidation
generated:
  by: "deepseek-harness (swarm-research / swarm-unlimited)"
  at: "2026-11-29T13:57:14+09:00"
status: "draft"
---

## 結論（ユーザーの 3 点への回答）

1. **「TUI 核 + Web UI の方が軽い」**: 理論上の余地はありますが、現状では**未検証**です。
   `dsh-base` は web / headless / acp / TUI の共通コアで、TUI 化してもコア自体は
   減りません。減るのは Web 固有の UI / controller 層だけです。コミュニティ TUI
   （`@deepseek-harness-tui/dsh-tui` 0.19.0）は同梱済みで、起動時の Web+TUI 混合
   profile は資料上想定されていますが、実行中に Web UI を後付けする仕組みは
   確認できませんでした。
2. **Zed ACP で IDE 機能の一部は使えます**: ただし **ACP は IDE の全機能を公開しません**。
   v1 ではファイル読み書き（未保存状態を含む）と terminal 実行が標準ですが、
   DSH の ACP サーバはこれらを意図的に省いています。開いているファイル一覧、
   selection、diagnostics、code actions を取得する標準メソッドはなく、
   Zed ではユーザーが `@` context や選択テキストとしてプロンプトへ注入します。
3. **インスタンス統合の影響範囲**: 統合は可能ですが**設定変更は多人数ファイルに及ぶ**ため、
   「何もせず統合」はできません。推奨は **案 A（:3081 を残し :3080 を止める）** です。
   案 B（ルートへ一本化）は PWA・認証フロー・通知購読に大きな影響があります。

## 調査範囲と除外範囲

- 対象: DSH 0.2.3-alpha.2、Zed 1.28.1、カスタム profile（`.dsh-agentrouter`）、
  systemd user ユニット、Caddy / oauth2-proxy / compose 設定、インストール版ドキュメント、
  ACP 公式仕様と Zed 公式ドキュメント。
- 情報源: hybrid（ローカル実測・同梱資料・公式 Web 一次情報）。Web 検索は exa / web_fetch
  のみを使用し、`rustxng` と DeepSeek バックエンドの検索は使っていない。
- 除外・未実施: 設定変更、サービス再起動、ログイン、ACP セッションの実起動、
  スマホ実機検証。トークン・クッキー値・API キーは取得していない。

## 1. TUI 核 + Web UI 仮説の評価

### 確認済み事実

- `dsh-base` は web / headless / sdk / acp の共通第 1 層で、モデル接続、ツール、
  永続セッション、安全方針を共有する。Web 固有の重さは `dsh-web-app` 側にある。
  — `docs/architecture.md:23`、`node_modules/@deepseek-ai/dsh-base/README.md:12`
- コミュニティ TUI は `.dsh-agentrouter/profiles/dsh-tui` にインストール済みで、
  `dsh-base` + `@deepseek-harness-tui/dsh-tui` 0.19.0 で構成される。
  — `profiles/dsh-tui/package.json:4-12`
- TUI は端末レンダラー（Ink/Yoga）でありブラウザ GUI サーバではない。
  loopback HTTP は主に OAuth callback 用で、Web+TUI 混合 profile では
  公式 `webserver` 行を再利用し第 2 リスナーを開かない。
  — TUI 同梱 `guide/dsh-tui-guide/configuration.en.md:531-538`、`cordis.patch.yml:372-385`
- ただし非 TTY Host では TUI frontend を明示的にスキップする。
  — TUI 同梱 `lib/types/dsh-adapter/plugin.js:372-379`
- 起動時に plugin tree を合成する仕組みは文書化されているが、
  **実行中 Host への Web UI ホットマウント**は資料上未確認。
  — `docs/architecture.md:15-25`
- 現行 Web profile は web-app 以外にも多数の bundle（通知、モバイル、plugin market、
  voice input、inspector、subagent 等）を積んでおり、実測 RSS（約 822 MB /
  1.6 GB）の差を Web 表面層だけに归因できない。
  — `~/.dsh/profiles/web/package.json:7-22`
- ブラウザ初期 JS は `index` 1,216,714 bytes + `vendor` 742,381 bytes。
  xterm chunk（508,747 bytes）は既に遅延読み込みされている。
  — `dsh-web-frontend/dist/assets/`、`dsh-client-ui-sidebar-terminal/README.md:50`

### 判定

- 減る可能性があるのは「React browser roster + Web 固有 controller」だけ。
  HTTP(S) / WebSocket / 認証 / session mapping / UI プロトコルは
  リモートブラウザ利用なら残る。 — `dsh-web-app/cordis.patch.yml:194-212,245-259`
- プロセス数も必ず減るとは限らない。Web Host + TUI child（PTY）構成なら
  むしろ増え得る。 — TUI README:284-288、`dsh-api-terminal-controller/src/index.ts:536-545`
- TUI をブラウザへミラーしても、remote pairing、document preview、terminal graphics、
  clipboard 等で現行 Web GUI と等価ではない。 — `dsh-web-app/README.md:43-45`、
  TUI `user-guide.en.md:686-697`
- **結論**: 「軽い」を検証するなら、同じ DSH_HOME・bundle・model・workspace で
  A/B 測定（ホスト RSS、初期転送 bytes、起動時間、プロセス数）を行う必要がある。
  現状の実測だけでは仮説は支持されない。

## 2. Zed ACP で使える IDE 機能

### 現状の接続設定（変更していない）

- Zed 1.28.1 が `~/.local/bin/zed` にインストール済み。
- `~/.config/zed/settings.json:203-213` に custom agent server `DSH` が既に定義され、
  command は `~/.local/bin/dsh-acp`、env は
  `DSH_HOME=~/.dsh-agentrouter`。ラッパーは env ファイルを読み、
  `dsh --profile acp` を実行する（秘密値は settings に書かない設計）。
  — `~/.local/bin/dsh-acp:1-24`
- ACP profile は `dsh-base` + `dsh-acp-app` のみで Web UI を持たない。
  — `.dsh-agentrouter/profiles/acp/package.json:5-10`

### ACP 側の機能範囲（公式一次情報）

- ACP は JSON-RPC 2.0 / stdio のプロトコル。
  — <https://agentclientprotocol.com/protocol/v2/overview>、<https://agentclientprotocol.com/protocol/v2/transports>
- v1 では `fs/read_text_file`（未保存 editor state を含む）、`fs/write_text_file`、
  `terminal/*` が標準。Zed は `terminal(true)` と handler を実装している。
  — <https://agentclientprotocol.com/protocol/v1/file-system>、
  <https://agentclientprotocol.com/protocol/v1/terminals>、
  <https://github.com/zed-industries/zed/blob/ac22c37e8619a5b48e1b0b60822c63534c974cd0/crates/agent_servers/src/acp/v1.rs>
- v2（2026-11-20 時点 Preview、Zed は `acp-beta` 時のみ negotiate）では
  client 提供の fs / terminal が削除され、公開したいなら session の MCP server
  として渡す方式になる。diff は表示用で apply メソッドはない。
  — <https://agentclientprotocol.com/protocol/v2/migration>、
  <https://agentclientprotocol.com/announcements/acp-v2-preview>
- 開いているファイル一覧・カーソル・selection・diagnostics・code actions の
  標準取得メソッドはない（NES RFD は 2026-09-30 に削除）。
  Zed では `@` mention や `agent: add selection to thread` で context として注入する。
  — <https://agentclientprotocol.com/rfds/updates>、<https://zed.dev/docs/ai/agent-panel>
- Zed Agent の profiles / skills は External Agent には適用されず、
  MCP server は forwarded され得る。 — <https://zed.dev/docs/ai/external-agents>
- DSH の ACP サーバは「standard ACP v1 surface」のみを意図的に公開し、
  `session/load`、削除、fork、追加ディレクトリ、modes、commands、plans、
  terminals、client filesystem operations、elicitation は未対応。
  — `node_modules/@deepseek-ai/dsh-acp/README.md:32,82`

### 実務上の含意

- Zed から DSH を使うとき、ファイル編集は DSH 自身のツールが
  **ACP プロセスが動くホスト（この PC）** 上で行う。未保存バッファは
  ACP 経由では読めないため、必要なら選択テキストを prompt に含める。
- diagnostics も `@diagnostics` 等の context として手動注入が必要。
- code actions の自動適用や Zed の built-in tool と同じ挙動は期待できない。
- 「IDE 側機能が一部使える」は正しいが、範囲は context 注入と diff 表示、
  permission UI までと考えるのが安全。

## 3. インスタンス統合の影響範囲

### 現状構成

- 2 つの systemd user ユニットが同一 `DSH_HOME=~/.dsh` で起動:
  `dsh-web.service`（:3080 / public-url ルート）と
  `dsh-web-agentrouter.service`（:3081 / public-url :8445）。
  — `~/.config/systemd/user/dsh-web.service:14`、`dsh-web-agentrouter.service:14`
- セッションは `~/.dsh/sessions/<workspace-key>/<session-id>/` の
  `session.v4.jsonl.zstd` + `session.lock` に永続化され、両者で共有。
- :8445 側 Caddy だけが、トークン注入 + 303 → `/gate-done` +
  `Set-Cookie: SameSite=None; Secure` 書換え + PWA 静的パス例外を持つ。
  — `/proc/969568/root/etc/caddy/Caddyfile:63-72,110-145`
- ルート側は `/agent/*` を `https://<host>:8445{uri}` へ 308 リダイレクト。
  — 同 Caddyfile:195-201
- oauth2-proxy は 4 cookie 系統（`dsh-passkey-agent` / `web` / `staging` / `opencode`）
  で authority を分離している。

### 影響項目一覧

| 項目 | 変更対象 | 影響 |
| --- | --- | --- |
| systemd | `dsh-web.service`、`dsh-web-agentrouter.service` | ExecStart の port/public-url |
| 補助ユニット | `dsh-web6.service` / `dsh-web-lan.service` / `dsh-web-agentrouter-lan.service` | socat :3080 / LAN 転送 :3081 の参照先 |
| Caddy 内側 | `trial/caddy/Caddyfile.staging` | upstream 統一、Host:8445 固定、PWA 例外 |
| Caddy 外側 | `/etc/caddy/Caddyfile` の :14445 / :14443 | `{hostport}` 固定の意図 |
| compose | `trial/compose.trial.yaml:226-227,133-134` | DSH_*_UPSTREAM と oauth callback |
| route 断片 | `caddy/dsh-routes.caddy` 2 箇所 | `/agent/*` strip ルール |
| push origin | `~/.dsh/` と `~/.dsh-agentrouter/` の `dsh-mobile-maxxing/push*.json` | :8445 origin の学習状態 |
| ドキュメント | `passkey-gateway/docs/FINAL-SUMMARY.md` 等 3 件 | 現行構成記述が陳腐化 |
| ランチ URL | `passkey-gateway/inbox/dsh-launch-url-web.txt` | 旧 token の無効化方針 |
| ブラウザ | 各端末の Preferences に :3080/:3081 痕跡 | 実機の bookmark/PWA 確認が必要 |

- セッション JSONL とホスト側 plugin state は共有なので移行不要。
- ブラウザ localStorage と Web Push 購読は **Origin キー**。バックエンド統合だけなら
  影響しないが、公開 Origin を変える場合は再登録・再設定が必要。
  — mobile plugin `README.md:117,136,197`
- 実行中の PTY / jobs / アクティブ Goal / plan 選択は process-local で失われる。
  — `docs/subsystems/terminal.md:91`、`docs/subsystems/jobs.md:31`

### 案の比較

| 案 | 内容 | 評価 |
| --- | --- | --- |
| A: :3081 を残す | :3080 を停止し両 authority を :3081 へ proxy | **推奨**。trust fence は `--trusted-host` 繰返しで両 authority 許可可。Caddy upstream、--public-url、launch token の更新は必要 |
| B: :3080 を残す | /agent 接頭辞を廃しルートへ集約 | **非推奨**。PWA cold launch、token 注入 + 303、SameSite 書換え、push origin が壊れる |
| C: 両方残す | gzip 等を調整 | **意味なし**。gzip は既定 gzip level 1 済みで RSS は減らない。 |

- 1 プロセスが複数 authority を信任できる根拠:
  `--trusted-host` は repeatable で、port なし指定は任意ポートに一致。
  `--public-url` は表示専用で 1 つだけ。 — `docs/user/guide/public-deployments.md:11-25`、
  `packages/client/connection/README.md:49`
- 案 A でも `--public-url` は 1 つだけなので、片方の authority では
  `DSH_WEB_URL` / 印刷 URL が実際のブラウザ URL と不一致になる（表示上の問題）。

### 案 A の受け入れ probe（設定変更後・ログイン状態で確認）

- `:8445/`、`/agent/`、`/sw.js`、`/manifest.webmanifest`、
  `/dsh-mobile-maxxing.webmanifest` が従来どおり 302 / 200 を返すこと。
- ルート `/` が 302 で sign_in へ行き、認証後に API が 403 にならないこと。
- `/gate-done` の 303 と `SameSite=None; Secure` 書換えが残ること。
- 旧 :3080 へ直接アクセスしてもリスナーが無いこと（意図した停止の確認）。
- 既存セッションIDがそのまま再開できること（DSH_HOME 共有の確認）。

## 未確認事項

- A/B 測定による TUI 核方式の実 RSS・初期転送 bytes・起動時間の差。
- 実行中 Host への Web UI ホットマウントの有無（資料上なし）。
- Zed + DSH ACP の実セッションで、選択 context / diagnostics 注入が
  期待どおり動くか（今回は ACP プロセスを起動していない）。
- 各ブラウザ・スマホのブックマーク、PWA 登録、通知権限の実態。
- WebSocket handshake の実通信（Caddyfile に明示 upgrade 設定はない）。

## 推奨される次の一手

1. まず統合は行わず、案 A の変更対象ファイルをバックアップし、
   上記 probe を「現状の期待値」として記録する。
2. メモリ削減が目的なら、2 インスタンス統合より先に
   web profile の bundle 整理（多数の experimental bundle）を検討する。
   同じ dsh-base を共有するため、こちらの方が影響が小さい可能性がある。
3. Zed を使うなら、ACP 側の制限を踏まえて `@` context 注入の運用を確認し、
   v2（`acp-beta`）は実験扱いにする。
4. TUI 核方式を試すなら、まず terminal-controller の shell profile として
   `dsh-tui` を指定する最小 PoC を別環境で行い、RSS と転送 bytes を比較する。

## 調査プロトコルとモデル

- `swarm-unlimited`（完全無制限プロファイル）で `swarm-research` を実行。
  R1 で 5 論点に分割し、R2 で 5 体、R4 で 2 体の敵対検証エージェントを起動。
  R3 / R5 は親が Runtime Proof で補完し、R6 で親が集約した。
- 使用モデル（opencode-go、いずれも active / 0 USD、確認日 2026-11-28）:
  `hy4-flash-free`（R2-A トポロジー、R2-E 参照洗い出し）、
  `beam-free`（R2-B ローカル ACP/TUI、R4-V2 統合検証）、
  `hungerg-free`（R2-C Zed 公式調査、R4-V1 軽量性検証）。
- 実際の同時起動数は最大 5（R2 の 5 体を同時起動）、深度 1、トータル起動数 7。
  プロファイル上の上限は同時 80 / 深度 80、ハーネス実 cap は未確認。
- R4 で「案 A は無設定変更」「案 B は無影響」「gzip 調整で RSS 減」をすべて
  refute し、R2-D の Push/localStorage 移行懸念を Origin 変更時のみに限定した。
  停止理由はゴール達成（未解決点は上節に明示）。

## 参照

- [前回の接続方式調査](2026-11-29-dsh-connection-architecture.md)
- `DSH 公開デプロイガイド`
- [ACP v2 migration](https://agentclientprotocol.com/protocol/v2/migration)
- [Zed External Agents](https://zed.dev/docs/ai/external-agents)
- `モデルレジストリ`
