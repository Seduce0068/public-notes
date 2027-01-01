---
type: Note
title: "MCP 2026-07-28 仕様・2027-03-30 ロードマップと OAuth M2M 動向に基づく pc-bridge-mcp / passkey-gateway ギャップ分析と最適化設計"
description: "MCP 2026-07-28 仕様・2027-03-30 ロードマップ・OAuth M2M（RFC 9728/9207/8707/SEP-1046/CIMD）・rmcp 動向を一次資料から調査し、pc-bridge-mcp と passkey-gateway の4観点ギャップ分析・優先度判断・実装 PR 候補を整理する。"
tags:
  - mcp
  - oauth2
  - security
  - architecture
  - rust
visibility: public
generated:
  by: "agy"
  at: "2027-01-01T16:05:00+09:00"
status: "draft"
---

## 概要と結論サマリ

本ノートは、2027-01-01 時点で公開されている Model Context Protocol（MCP）の最新安定仕様
`2026-07-28`、次期 `2027-03-30` ロードマップ、公式 Rust SDK（`rmcp` v3.17.1）、および
2026〜2027 年の OAuth Machine-to-Machine（M2M）認可動向（RFC 9728 / RFC 9207 / RFC 8707 /
SEP-1046 / Client ID Metadata Documents）を一次ソースから調査し、現行の
`pc-bridge-mcp`（v0.2.0、`e96ad84`）および `passkey-gateway`（`origin/master` `ae18271`）に
対するギャップ分析・全体最適化方針・具体的な実装 PR 候補を整理する設計記録である。

本リポジトリは公開（Tier 0）正本であるため、実ドメインはすべて `example.invalid`
（例: `app.example.invalid`、`pc-gw.example.invalid`）へマスクし、秘密鍵・トークン・
個人識別子・個人絶対パスは一切含めない。

### 結論サマリ（優先度・方針マトリクス）

| 領域 | 現行の強み | 主なギャップ | 推奨方針 | 優先度 |
| --- | --- | --- | --- | --- |
| 横断プロトコル（Streamable HTTP `2026-07-28`） | `pc-bridge-mcp` は既に内部ステートレスかつ 2 依存（`serde_json` + `signal-hook`） | `mcp-gateway` が `Mcp-Method` / `Mcp-Name` を転送せず破棄。`server/discover`・`resultType`・`ttlMs`・`-32020` 未対応 | `rmcp` へ全面書き換えせず、Dual-Era（`2026-07-28` + レガシー両立）を最小差分で実装 | **今すぐ**（ゲートウェイ転送＋Dual-Era 基盤） |
| 観点 1: 長時間ジョブ管理 vs MCP Tasks | Lease 排他・`systemd-run --scope` 隔離・2 レーン完了メール・`/jobs/` 監視を完備 | `JobRegistry` はインメモリ限定、`pc.dsh_ask` の 90s 同期保持がゲートウェイ特例を生む | 現行 `pc.dsh_run_*` / Lease / 完了メールを正本維持。`io.modelcontextprotocol/tasks` は `pc.dsh_ask` 等のオプトインアダプタとして段階対応 | **今すぐ**: 現行維持 / **次期**: Tasks アダプタ / **見送り**: Lease・一覧置換 |
| 観点 2: JSON Schema 2020-12 厳密化 | `additionalProperties: false` や一部 `enum` を既適用 | 33 ツールの `description` が計 9,449 文字。排他・形式制約が自然文依存（`pattern` 1 件、合成キーワード 0 件） | Tier A（安全サブセット `enum`/`pattern`/説明圧縮/決定的順序/`ttlMs`）を即時適用。Tier B（`oneOf`/`if-then`）は主要クライアント互換検証後に導入 | **今すぐ**: Tier A / **次期**: Tier B・`outputSchema` / **見送り**: 外部 `$ref` |
| 観点 3: 認可・ディスカバリー硬化 | RFC 9728・RFC 9207 `iss`・SEP-1046 `private_key_jwt`・回転 `refresh_token` を既実装 | RFC 8707 `resource` / `aud` 拘束が未検証。`401` の `scope` 欠落、単一粗粒度 `mcp` スコープ、`ES256` 固定、DCR 非推奨化への備え | `resource`/`aud` 拘束・`WWW-Authenticate` 補強・`ES384` 対応・静的 `CLI_TOKEN` 退役を即時実施。スコープ分離とホスト許可リスト付き CIMD は次期、DPoP/WIF は `2027-03-30` 待ち | **今すぐ**: 拘束・整理 / **次期**: スコープ・CIMD / **見送り**: DPoP・WIF |
| 観点 4: MCP Apps vs 独立 Web/PWA（`/jobs/`） | Passkey 認証 + 読取専用 `X-Jobs-Token` 分離・スマホ PWA 単体起動・外部 CDN ゼロ | 主要利用ホスト（Gemini Task / DSH / `agy`）が `io.modelcontextprotocol/ui` 非対応。副次発見として `Caddyfile.gate` に `/jobs/log` 経路漏れあり | 独立 Web/PWA を正本維持し、まず `/jobs/log` ルート漏れを修正。MCP Apps は日常ホスト対応後に薄型読取専用 `ui://` カードとして追加検討 | **今すぐ**: `/jobs/log` 修正＋PWA 維持 / **次期**: 薄型 `ui://` / **見送り**: PWA 置換 |

---

## 1. 一次ソース調査: MCP 2026-07-28・2027-03-30 ロードマップ・OAuth M2M・Rust SDK

### 1.1 MCP 2026-07-28 仕様の主要変更と非推奨機能

[MCP 2026-07-28 Changelog](https://modelcontextprotocol.io/specification/2026-07-28/changelog) および
[Streamable HTTP 仕様](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http) に
よれば、`2025-11-25` からの最大転換は「プロトコルコアの完全ステートレス化」と
「HTTP ネイティブなルーティング・キャッシュ・拡張フレームワークの整備」である。

1. **ステートレスコア化とセッション廃止（SEP-2567 / SEP-2575）**:
   - `initialize` / `notifications/initialized` ハンドシェイクと `Mcp-Session-Id` ヘッダを廃止。
   - 全リクエストが `_meta` に `io.modelcontextprotocol/protocolVersion`（必須）、
     `io.modelcontextprotocol/clientCapabilities`（必須）、`io.modelcontextprotocol/clientInfo`（SHOULD）、
     任意の `io.modelcontextprotocol/logLevel` および OpenTelemetry の `traceparent` / `tracestate` /
     `baggage`（SEP-414）を毎リクエスト携行する
     （[Base Protocol 仕様](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2026-07-28/basic/index.mdx)）。
   - サーバは `server/discover` RPC の実装が **MUST** となり、対応バージョン・capabilities・
     拡張一覧・`_meta["io.modelcontextprotocol/serverInfo"]` を広告する。
   - `ping`、`logging/setLevel`、`notifications/roots/list_changed`、HTTP GET ストリーム、
     `Last-Event-ID` による SSE 再開を廃止。長期通知は POST ストリーミングの
     `subscriptions/listen`（`io.modelcontextprotocol/subscriptionId` 付き）へ統一された。
   - Streamable HTTP では SSE 応答ストリームの切断自体がリクエストキャンセルを意味し、
     `notifications/cancelled` は送信されない。
   - サーバからクライアントへの逆方向リクエスト（sampling / elicitation / roots）は
     Multi Round-Trip Requests（MRTR、SEP-2322）へ置換され、全応答に `resultType`
     （`"complete"` / `"input_required"` / 拡張定義の `"task"` 等）が必須化された。
   - 仕様予約エラーコード帯（`-32020`〜`-32099`）が定義され、`-32020`（`HeaderMismatch`）、
     `-32021`（`MissingRequiredClientCapability`）、`-32022`（`UnsupportedProtocolVersion`）が
     割り当てられた。HTTP ステータスも未実装メソッドは `404 Not Found`、`_meta` 欠落やヘッダ不一致は
     `400 Bad Request` と明文化された。
   - [Versioning and Compatibility](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) では、
     Modern（`2026-07-28` 以降）と Legacy（`2025-11-25` 以前）を単一エンドポイントで同時処理する
     **Dual-Era サーバ**構成が公式に認められている。
2. **HTTP ルーティングヘッダと `x-mcp-header`（SEP-2243）**:
   - Streamable HTTP POST に対し、`MCP-Protocol-Version`・`Mcp-Method`（全リクエスト必須）・
     `Mcp-Name`（`tools/call` の `params.name`、`resources/read` の `params.uri`、`prompts/get` の
     `params.name`、および Tasks 拡張の `tasks/get|update|cancel` の `params.taskId`）が必須化された。
   - ツール定義のプリミティブ引数（`string` / `integer` / `boolean`、かつ `properties` のみで
     静的到達可能であること）に `x-mcp-header` を付与すると、クライアントは `Mcp-Param-{Name}` へ
     値を複製する（非 ASCII・制御文字・前後空白は `=?base64?...?=` センチネル符号化）。
   - サーバはヘッダと JSON 本文の一致検証が **MUST** であり、不一致時は HTTP `400` + JSON-RPC
     `-32020`（`HeaderMismatch`）を返す。プロキシ・ゲートウェイ等の仲介器がヘッダでポリシー制御する
     場合は、`MCP-Protocol-Version` が検証義務バージョン以上であることを確認すべき（SHOULD）とされる。
3. **キャッシュ制御と決定的順序（SEP-2549）**:
   - `server/discover`・`tools/list`・`resources/list` 等の `CacheableResult` に `ttlMs` と
     `cacheScope`（`"public"` または `"private"`）が必須化された。
   - `tools/list` は LLM プロンプトキャッシュヒット率とクライアントキャッシュ安定性のため、
     決定的な順序で返却すべき（SHOULD）とされた
     （[Tools 仕様](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)）。
4. **JSON Schema 2020-12 準拠（SEP-2106）**:
   - `$schema` 省略時の既定方言は JSON Schema 2020-12。`inputSchema` は `type: "object"` を維持しつつ
     `oneOf` / `anyOf` / `allOf` / `not` / `if`-`then`-`else` / `$defs` 等の全キーワードを解禁した
     （[SEP-2106](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/seps/2106-json-schema-2020-12.md)）。
   - `outputSchema` と `structuredContent` はオブジェクト限定を解除し任意の JSON 型（配列・プリミティブ含む）を
     許容。後方互換のため非オブジェクト返却時は JSON シリアライズ済み `TextContent` の併記が **MUST**。
   - セキュリティ要件として、外部ネットワーク URI を指す `$ref` の自動解決は **MUST NOT**（SSRF 防止）、
     合成キーワードの評価には深さ・サブスキーマ数・時間上限を設けるべき（SHOULD、DoS 防止）。
5. **公式拡張エコシステム（[Extensions Overview](https://modelcontextprotocol.io/extensions/overview)）**:
   - **MCP Tasks**（`io.modelcontextprotocol/tasks`、SEP-2663、段階: **Beta → Core 昇格予定**）:
     コア仕様の実験機能から分離し、`2026-07-28` スナップショットとして再設計された
     （[ext-tasks 2026-07-28 仕様](https://github.com/modelcontextprotocol/ext-tasks/blob/main/specification/2026-07-28/tasks.md)）。
     ブロッキング型の `tasks/result` と `tasks/list` を削除し、`tools/call` 応答でサーバ主導の
     `CreateTaskResult`（`resultType: "task"`）を返却、ポーリング（`tasks/get`、完了時は `result` を
     インライン返却）・中間入力（`tasks/update`）・協調キャンセル（`tasks/cancel`）・任意の
     `subscriptions/listen` 経由 `notifications/tasks` で構成される。
   - **MCP Apps**（`io.modelcontextprotocol/ui`、SEP-1865、段階: **Stable**、仕様 `2026-01-26`）:
     ツール定義に `_meta.ui.resourceUri`（`ui://` リソース）を紐づけ、ホストのサンドボックス `iframe` 内で
     対話 UI を描画し、`postMessage` JSON-RPC ダイヤレクトでツール呼び出しやコンテキスト連携を行う
     （[MCP Apps 概要](https://modelcontextprotocol.io/extensions/apps/overview)、
     [ext-apps](https://github.com/modelcontextprotocol/ext-apps)）。
   - **OAuth Client Credentials**（`io.modelcontextprotocol/oauth-client-credentials`、SEP-1046、
     段階: **Stable**、仕様 `2026-07-28`）および **Enterprise-Managed Authorization**（**Stable**）:
     [ext-auth](https://github.com/modelcontextprotocol/ext-auth) にて管理。
   - その他、Beta 拡張として `ext-skills`・`ext-server-card`・`ext-events`（poll / push / webhook）が
     整備されている。
6. **非推奨機能レジストリ（SEP-2596 / SEP-2577 / PR #2858）**:
   - [Deprecated Features Registry](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2026-07-28/deprecated.mdx)
     で最低 12 か月の非推奨期間が制度化され、以下が非推奨（Deprecated）へ移行した。
     - **Roots / Sampling / Logging**（SEP-2577、最短削除 `2027-07-28` 以降）:
       それぞれツール引数/設定・LLM API 直接利用・`stderr`/OpenTelemetry へ移行推奨。
     - **OAuth 2.0 Dynamic Client Registration（RFC 7591）**（PR #2858、最短削除 `2027-07-28` 以降）:
       Client ID Metadata Documents（CIMD）へ移行推奨。後方互換のため残存。
     - **HTTP+SSE トランスポート（`2024-11-05`）**（SEP-2596、最短削除 `2026-09-03` 以降）。
     - **Sampling の `includeContext: "thisServer" | "allServers"`**（SEP-2596）。

### 1.2 2026〜2027 年の OAuth M2M・認可強化動向（RFC 9728 / RFC 9207 / RFC 8707 / SEP-1046 / CIMD）

[MCP 2026-07-28 Authorization 仕様](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization)
および関連標準の整理は次のとおりである。

| 標準・拡張 | 役割と `2026-07-28` 要件 | 実務上の要点 |
| --- | --- | --- |
| [RFC 9728](https://www.rfc-editor.org/rfc/rfc9728)（OAuth 2.0 Protected Resource Metadata） | MCP サーバは PRM 公開が **MUST**（`401` の `WWW-Authenticate: Bearer resource_metadata="..."` および `/.well-known/oauth-protected-resource[/<path>]`） | `401` 応答に `scope` を含め最小権限を案内（SHOULD）。`403` の `error="insufficient_scope"` で Step-Up 認可を駆動（SEP-2350）。`offline_access` を PRM・`WWW-Authenticate` に含めない（SEP-2207） |
| [RFC 9207](https://www.rfc-editor.org/rfc/rfc9207)（Authorization Server Issuer Identification） | AS は認可応答（**エラー応答含む**）に `iss` を付与（SHOULD、将来 MUST 化予定）し、メタデータに `authorization_response_iss_parameter_supported: true` を宣言（SEP-2468） | クライアントは RFC 3986 §6.2.1 の単純文字列一致で検証（正規化・大文字小文字変換禁止）。ミックスアップ攻撃を防止 |
| [RFC 8707](https://datatracker.ietf.org/doc/html/rfc8707)（Resource Indicators） | クライアントは `/authorize` と `/token` の両方に正規 URI の `resource` を付与（MUST）。MCP サーバはトークンの対象 audience 検証が **MUST** | 別リソース向けトークンの流用とトークンパススルーを禁止（[Security Considerations](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization/security-considerations)） |
| [SEP-1046（OAuth Client Credentials）](https://github.com/modelcontextprotocol/ext-auth/blob/main/specification/stable/oauth-client-credentials/2026-07-28/oauth-client-credentials.mdx) | 事前登録クライアント向けの非対話 M2M フロー。認証方式は [RFC 7523](https://datatracker.ietf.org/doc/html/rfc7523) `private_key_jwt` が **RECOMMENDED**（`client_secret_basic` 許容） | AS メタデータに `token_endpoint_auth_methods_supported` と `token_endpoint_auth_signing_alg_values_supported` が必須。JWT 利用時は `sub` がクライアント識別子を担う |
| [CIMD (`draft-ietf-oauth-client-id-metadata-document-00`)](https://datatracker.ietf.org/doc/html/draft-ietf-oauth-client-id-metadata-document-00) | DCR（RFC 7591）の後継として優先採用（[Client Registration](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization/client-registration)）。HTTPS URL を `client_id` としてメタデータ JSON を配信 | AS が外部 URL を取得する構造上、**SSRF・`localhost` なりすまし対策とドメイン信頼ポリシー**が不可欠 |
| 2027 年向け実験拡張（`ext-auth` / ロードマップ） | **DPoP（RFC 9449）**、**Workload Identity Federation（WIF / WAG `oauth-wag+jwt`）**、ID-JAG、RFC 8693 Token Exchange | `ext-auth` では現時点で **Experimental**。`2027-03-30` サイクルで Agent Identity WG が標準化を推進中 |

### 1.3 MCP 2027-03-30 ロードマップと公式 Rust SDK（`rmcp`）の対応状況

[MCP Roadmap（2026-11-16 更新）](https://modelcontextprotocol.io/development/roadmap) によれば、
MCP は **6 か月固定リリースサイクル**（毎年 3 月・9 月最終火曜）へ移行しており、次期仕様
**`2027-03-30`** のソフトフリーズはリリース 2.5 か月前（**2027 年 1 月中旬**、本調査時点の約 2 週間後）に設定されている。
優先領域は以下の 5 柱である。

1. **Agentic Messaging Primitives**: サーバ起点イベント（Webhook 含む `ext-events`）、
   Tasks・Triggers・`subscriptions/listen` のライフサイクル統合、Tasks（SEP-2663）のコア昇格継続。
2. **HTTP-Native Transport Unification & Hardening**: ローカル標準入出力上で HTTP/2 を流す
   **HTTP over stdio**、SEP-2549 の `ttlMs`/`cacheScope` を拡張する **ETag ベースキャッシュ**、
   エラー体系統一と capability スコーピング。
3. **Agent Identity & Enterprise-Ready Security**: **DPoP** 仕様確定、**WIF / ID-JAG / RFC 8693**
   によるエージェント主体・委任認証、対話クライアントとヘッドレスエージェントを識別する人間介在証明の検討。
4. **Improved Primitives**: `tools/call` の `content` / `structuredContent` 二重性解消、
   大量ツール定義の初期投入を避ける **Progressive Discovery（段階的発見）**、content annotations 精査。
5. **Improved SDK Developer Experience**: 拡張コントラクト（host/client/server/agent 責務）明文化と
   仕様＋適合テスト駆動の SDK 生成実験。

一方、公式 Rust SDK（`modelcontextprotocol/rust-sdk` / `rmcp`）は
[CHANGELOG.md](https://github.com/modelcontextprotocol/rust-sdk/blob/main/CHANGELOG.md) 時点で
**`rmcp` v3.17.1（2026-12-28、Rust 1.99）** に達しており、`ProtocolVersion::V_2026_07_28`、
`server/discover`、ステートレス Streamable HTTP、`Mcp-Method`/`Mcp-Name`/`Mcp-Param-*` 検証、
`resultType`、MRTR（`request-state` HMAC 封緘）、`io.modelcontextprotocol/tasks`（`TaskManager`）、
`schemars` 1.x による JSON Schema 2020-12 生成、SEP-1046 `private_key_jwt`、RFC 9207 `iss` 検証、
CIMD 検証を包括的に実装している。

#### 設計判断: `pc-bridge-mcp` に `rmcp` を採用すべきか

| 評価軸 | 現行 `pc-bridge-mcp`（手書き実装） | `rmcp` v3.17.1 へ全面移行 |
| --- | --- | --- |
| 直接依存クレート | **2 件のみ**（`serde_json` + Unix `signal-hook`、`Cargo.toml` 実測） | `tokio` / `futures` / `hyper` / `tower` / `schemars` / `indexmap` / `tracing` / `libc` / `jiff` 等数十クレート（[rmcp Cargo.toml](https://github.com/modelcontextprotocol/rust-sdk/blob/main/crates/rmcp/Cargo.toml)） |
| 実行モデル | 同期 `TcpListener` + 上限 64 スレッド、非同期ランタイムなし | `tokio` 非同期ランタイム必須、既存同期 `std::process`・ファイルロック群の全面改修が必要 |
| `AGENTS.md` 規約整合 | `unsafe_code = "forbid"`・最小依存・高速ビルド・低サプライチェーン面積を厳守 | 推移依存の大幅増加により監査・ビルド時間・`cargo-vet` 負荷が急増 |
| `2026-07-28` 追従コスト | `pc-bridge-mcp` は既にステートレスであり、Dual-Era 差分は数百行規模で完結 | 最新仕様追従は自動だが、`/jobs/` 独自 HTTP ルートや `X-Jobs-Token` 分離の再配線が必要 |

**判断（見送り）**: 現時点で `pc-bridge-mcp` を `rmcp` へ全面移行する投資対効果は低い。
手書きの最小依存コアを維持したまま `2026-07-28` の Dual-Era 必須要件を直接実装し、
`2027-03-30` で HTTP/2 over stdio や本格的な `subscriptions/listen` SSE 多重化が必須になった段階で
再評価する。

---

## 2. 現行実装のベースライン棚卸し（横断プロトコル差分）

現行の公開・ローカル経路（ドメインは `example.invalid` へ置換）は次の構成となっている。

```mermaid
flowchart LR
  Client["MCP Client (Gemini App / Muse / CLI)"]
  Worker["Cloudflare Worker: mcp-gateway (pc-gw.example.invalid)"]
  Tunnel["Cloudflare Tunnel + Access (pc-bridge.example.invalid)"]
  Bridge["pc-bridge-mcp (127.0.0.1:8088, Rust)"]
  Gate["passkey-gateway: Caddy + oauth2-proxy + Pocket ID (app.example.invalid)"]
  JobsUI["GET /jobs* (X-Jobs-Token 読取専用)"]
  Hub["Tier 1 agent-hub (claims.json / ledger / memory)"]

  Client -- "OAuth 2.1 / SEP-1046 Bearer" --> Worker
  Worker -- "ALLOWED_TOOLS 29件 + X-Bridge-Token" --> Tunnel
  Tunnel --> Bridge
  Gate -- "Passkey forward_auth + X-Jobs-Token" --> JobsUI
  JobsUI --> Bridge
  Bridge --> Hub
```

### 2.1 `2026-07-28` コア仕様 vs 現行コードの横断差分

実コード精査（`pc-bridge-mcp/src/mcp.rs`、`src/http.rs`、`passkey-gateway/workers/mcp-gateway/worker.js`、
`workers/memory-mcp/worker.js`）により確認された横断プロトコル差分は以下のとおりである。

| 仕様項目（`2026-07-28`） | `pc-bridge-mcp` 現行実装 | `passkey-gateway` Workers 現行実装 | 影響・優先度 |
| --- | --- | --- | --- |
| 対応プロトコル版 | `SUPPORTED_VERSIONS = ["2025-06-18", "2025-03-26", "2024-11-05"]`（`src/mcp.rs` L7-8）。`2025-11-25` / `2026-07-28` 未登録 | `mcp-gateway` は `MCP-Protocol-Version` を透過転送。`memory-mcp` は `2025-06-18` 既定（`worker.js` L390） | **今すぐ**: Dual-Era 受理へ拡張 |
| `Mcp-Method` / `Mcp-Name` / `Mcp-Param-*` | 未検証（`-32020` `HeaderMismatch` 未実装） | **重大ギャップ**: `mcp-gateway/worker.js` L892 の転送ヘッダ許可リストが `["content-type","accept","mcp-session-id","mcp-protocol-version"]` のみで **`Mcp-Method` / `Mcp-Name` を破棄** | **今すぐ（最優先）**: `2026-07-28` クライアントが上流へ到達不能になるため即時修正 |
| `server/discover` RPC | 未実装（`-32601` 返却） | `IDEMPOTENT_MCP_METHODS`（L468）に `server/discover` 未登録のため 502/503 自動再試行対象外 | **今すぐ**: `server/discover` 追加＋リトライ対象追加 |
| `resultType`・`ttlMs`・`cacheScope` | 未出力（`tools/list`・`tools/call` ともレガシー形状） | `filterResponse`（L404）は `result.tools` のみ加工し他フィールドは温存 | **今すぐ**: `2026-07-28` 応答時のみ付与（レガシー互換維持） |
| `Mcp-Session-Id`・ステートレス動作 | 内部は完全ステートレスだが `src/http.rs` L895 で常に `Mcp-Session-Id` を返却 | `mcp-gateway` は上流の `Mcp-Session-Id` をそのまま中継 | **今すぐ**: `2026-07-28` 応答では `Mcp-Session-Id` を返さない |
| HTTP ステータス規定 | 未実装メソッドも HTTP `200`（JSON-RPC `-32601`）で返却。`Origin` ヘッダ検査なし | `guardRequest` の拒否も HTTP `200` 返却。上流応答を `await upstream.text()` で全量バッファリング（L919） | **今すぐ**: `Origin` 検査と `2026-07-28` 時の `400`/`404` 準拠。SSE 透過は `subscriptions/listen` 導入時に検討 |
| JSON-RPC バッチ配列 | `MAX_BATCH_SIZE = 32` を無条件受理（`src/mcp.rs` L29） | 配列メッセージを `guardRequest` / `filterResponse` で走査 | **次期**: `2026-07-28` 要求時は単一オブジェクトのみ受理（レガシーのみバッチ許可） |

特筆すべき点として、`pc-bridge-mcp` は当初からセッション状態を保持しない設計であったため、
Dual-Era（リクエストの `_meta["io.modelcontextprotocol/protocolVersion"]` または
`MCP-Protocol-Version: 2026-07-28` の有無で Modern / Legacy 応答形状を切り替える方式）は
既存クライアント（Gemini App / Muse / `dsh-task-queue` / `pc-cli`）を一切壊さずに導入できる。

---

## 3. 観点別ギャップ分析と全体最適化設計（4 観点）

### 3.1 観点 1: 長時間ジョブ管理（`pc.dsh_run_*` / `pc.agy_run_*` / Lease API / `/jobs/`） vs MCP Tasks 拡張

`pc-bridge-mcp` は既に 3 系統の非同期ジョブツール（`pc.dsh_run_{start,status,cancel}`、
`pc.agy_run_{start,status,cancel}`、`pc.dsbot_run_{start,status,cancel}`）、同期ツール
`pc.dsh_ask`（最大 90 秒）、排他 Lease API（`hub.claim_{list,acquire,renew,release}`、
`src/claims.rs`）、および監視 UI（`GET /jobs/`）を備えている。これらを
[MCP Tasks 拡張（`io.modelcontextprotocol/tasks`、`2026-07-28`）](https://github.com/modelcontextprotocol/ext-tasks/blob/main/specification/2026-07-28/tasks.md)
と比較すると、責務の重なりと明確な非互換領域が浮かび上がる。

#### 機能・運用比較マトリクス

| 機能観点 | 現行 `pc-bridge-mcp` 独自基盤 | MCP Tasks 拡張（SEP-2663） | 差分・評価 |
| --- | --- | --- | --- |
| 起動・識別子 | `pc.dsh_run_start` / `pc.agy_run_start` → `job_id`（`dsh-*` / `agy-*`）を即時返却 | `tools/call` に対しサーバ判断で `CreateTaskResult`（`resultType: "task"`, `taskId`）を返却 | 同じ非同期ハンドル思想だが、Tasks はツール名を増やさず単一ツールを非同期化できる |
| 状態ポーリング・結果取得 | `pc.*_run_status(job_id, tail_bytes)` で実行中ログ末尾（最大 64KiB）と終了コードを取得 | `tasks/get(taskId)` で `status` / `statusMessage`、終了時は最終 `result` / `error` をインライン取得 | 現行は **実行中の増分ログ末尾参照** が可能。Tasks は状態メッセージ主体で長大ログの tail 指定を持たない |
| 一覧取得 | `job_id` 省略時の `pc.*_run_status`・`hub.claim_list`・`GET /jobs/api` で横断一覧可能 | **`tasks/list` は `2026-07-28` で明示削除** | **決定的な非互換**: 複数ハーネス横断のジョブ一覧・フリート監視は Tasks 単独では不可 |
| 作業排他・重複防止 | `state/claims.json` + OS `flock`（`.claims.lock`）、`paths_overlap` 重複検知、1 時間ごとの自動 Lease 更新、100 件冪等履歴 | なし（単一リクエストの実行状態管理のみ） | Lease API は Tasks の上位概念であり置換不可 |
| リソース隔離・強制停止 | `systemd-run --user --scope`（`MemoryHigh=12G` / `MemoryMax=16G` / `OOMPolicy=kill`）+ PGID 終了 | `tasks/cancel` は協調キャンセル通知のみ（実装はサーバ依存） | 既存の cgroup / PGID 停止基盤をそのままバックエンドに流用可能 |
| 非同期完了プッシュ | `[DSH-DONE]` メール（2 レーン `notify_route_lanes` + LRF クールダウン回避 + `route_guard`）+ スマホ通知（HA / ntfy） | `subscriptions/listen` 接続中のみ `notifications/tasks` を配信（切断時はポーリング依存） | **モバイル非同期運用では現行メールトリガーが必須**。オフラインプッシュは `2027-03-30` の `ext-events` Webhook 待ち |
| 再起動耐性（永続性） | `claims.json` は永続だが、`JobRegistry`（保持上限 32 件）は **インメモリ限定** | `CreateTaskResult` 返却前に永続作成が **MUST**（`ttlMs` 内の `tasks/get` 応答期待） | 現行の弱点。`pc-bridge-mcp.service` 再起動で直近ジョブ結果が消える |
| 90 秒同期呼び出しの壁 | `pc.dsh_ask` は最大 90 秒 HTTP 接続を保持し、`mcp-gateway/worker.js` L495 に `LONG_UPSTREAM_TIMEOUT_MS = 100000` 特例が必要 | クライアントが `io.modelcontextprotocol/tasks` 対応なら `pc.dsh_ask` を即座に `task` 化でき、プロキシタイムアウト特例を撤廃可能 | **Tasks 拡張の最も自然な適用先** |
| クライアント普及状況 | 全クライアント（Gemini / Muse / DSH / `agy` / `pc-cli`）で動作実績あり | [Extension Support Matrix](https://modelcontextprotocol.io/extensions/client-matrix) 上、主要ホストアプリの実装はまだ限定的（Beta 段階） | 今すぐ置き換えると主要クライアントから呼べなくなる |

#### 設計方針と優先度判断

- **今すぐ（維持＋軽量補強）**:
  - `pc.dsh_run_*`・`pc.agy_run_*`・`pc.dsbot_run_*`・`hub.claim_*`・`[DSH-DONE]` 2 レーン通知・`GET /jobs/` を
    **正本として維持**する。
  - 副次的な耐障害性改善として、終了済みジョブの要約メタデータ（`job_id`・`status`・`exit_code`・
    `failure_category`・マスク済み末尾要約、最大 32 件、`0600` 原子的書込）を軽量 JSON へ永続化する余地が
    ある（将来の Tasks `ttlMs` 永続要件の布石にもなる）。
- **次期（オプトイン Tasks アダプタ）**:
  - Dual-Era `2026-07-28` 導入後、リクエスト `_meta` に `io.modelcontextprotocol/tasks` を宣言したクライアントに
    限り、まず **`pc.dsh_ask`**（次いで希望に応じて `pc.dsh_run_start` / `pc.agy_run_start`）で
    `CreateTaskResult`（`resultType: "task"`, `taskId = job_id`）を返すアダプタ層を追加する。
  - `tasks/get` と `tasks/cancel` は既存の `global_registry()` / `agy_registry()` を直接参照させ、
    状態写像は `Running -> working`、`Completed -> completed`（`CallToolResult` を `result` に内包）、
    `Failed / TimedOut -> completed`（`isError: true` のツールエラー）またはプロトコル異常時のみ `failed`、
    `Cancelled -> cancelled` とする（Tasks 仕様上、ツール実行エラーは `completed` + `isError: true` で返す点に注意）。
  - `mcp-gateway/worker.js` では `tasks/get` を冪等リトライ対象へ追加し、`Mcp-Name: <taskId>` の整合検証と
    認可境界（トークン主体によるアクセス制御）を併設する。
- **見送り**:
  - `hub.claim_*` Lease API の廃止、完了メールルーティング（`notify_route_lanes`）の置換、
    `pc.*_run_status` 一覧機能の削除、`tasks/update`（MRTR 対話承認）の先行実装（利用ホスト側の普及と
    `2027-03-30` コア昇格を待つ）。

---

### 3.2 観点 2: ツールスキーマの JSON Schema 2020-12 厳密化による誤呼び出し・トークン削減

`pc-bridge-mcp/src/tools.rs` を実測したところ、ツール定義には大きな最適化余地が確認された。

#### 現行スキーマの実測値（`pc-bridge-mcp/src/tools.rs`）

- 定義ツール総数: **33 ツール**（基本 16 + アクション 11 + Agy 3 + DS Bot 3、`pc-bridge-gw` 公開は **29 ツール**）。
- `tool_definitions()` 定義コード量: **33,764 文字**。うち `description` 文字列は **71 件・計 9,449 文字**。
- 最大級に冗長な重複箇所: `pc.dsh_run_start` と `pc.agy_run_start` の `notify_route`（296 文字 × 2）・
  `notify_route_lanes`（351 文字 × 2）・`allow_default_route`（225 文字 × 2）・ツール本体説明（335 + 384 文字）・
  `timeout_secs`（227 文字 × 2）だけで **3,000 文字超の重複自然文** が毎ターンの `tools/list` へ流入している。
- 現行の JSON Schema キーワード利用状況:
  - `pattern`: **1 件のみ**（`hub.memory_upsert.slug`）。
  - `enum`: **9 件**（実行時に許可リスト検証している `unit`・`name`・`target` 等は単なる `type: "string"`）。
  - `oneOf` / `anyOf` / `allOf` / `if`-`then` / `not` / `dependentRequired` / `format` / `outputSchema`: **すべて 0 件**。

#### 現行の自然文依存が生む具体的誤呼び出しパターン

1. **`pc.dsh_run_start` / `pc.agy_run_start` の排他違反**:
   `notify_route`・`notify_route_lanes`・`allow_default_route: true` は `route_guard.rs` で相互排他だが、
   スキーマ上は 3 つすべて任意の並列プロパティになっているため、モデルが `notify_route` と
   `allow_default_route: true` を同時指定して実行時エラーになる余地がある。
2. **`pc.dsbot_run_start` の条件付き引数混線**:
   `target_type: "bot"` 専用の `mode` / `title` と `target_type: "group"` 専用の `mentions` が同一フラット
   オブジェクトに混在し、かつ `target` に許可リスト `enum` が無いため存在しない Bot/Group 名や禁止対象を
   推測呼び出しし得る。
3. **形式・許可リスト違反のラウンドトリップ浪費**:
   `resource_key`、`base_sha` / `result_sha`（7〜40 桁 hex）、`expected_sha256`（64 桁 hex）、
   `hub.log_event.ts`（`+HH:MM` 必須の RFC 3339）、`phone.open_url.url`（`https://` 限定）、
   `pc.trigger_sync_unit.unit`、`pc.atomic_install_binary.name` が自由文字列のまま公開されている。
4. **`memory-mcp/worker.js` の未制約スキーマ**:
   全 9 ツールで `additionalProperties: false`・`minLength`・`maxItems` が未設定であり、過剰・不正引数の
   事前抑止が効かない。

#### 段階的厳密化設計（クライアント互換性を壊さない 2 ティア戦略）

MCP `2026-07-28`（[SEP-2106](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/seps/2106-json-schema-2020-12.md)）
は JSON Schema 2020-12 の全キーワードを解禁した一方、**実運用では LLM プロバイダの関数呼び出し変換器
（Gemini / OpenAI / Anthropic 系のツール定義アダプタ）が `if`/`then`/`else`・`not`・ルート直下 `oneOf` を
拒否または欠落させる互換リスク**がある。さらに Streamable HTTP の `x-mcp-header` 仕様では、
合成キーワード配下のプロパティへの `x-mcp-header` 付与が禁止されている。よって導入を 2 段階に分ける。

- **Tier A（普遍安全サブセット・今すぐ適用）**:
  - **設定値由来の起動時 `enum` 注入**: `pc.trigger_sync_unit.unit`（`config.sync_unit_allowlist`）、
    `pc.atomic_install_binary.name`（`config.atomic_install_allowlist`）、
    `pc.dsbot_run_start.target`（bot + group allowlist の和集合、空時は従来どおり `string`）。
    サーバ起動時に固定されるため、`2026-07-28` の「接続ごとに `tools/list` を変えない」原則に完全適合する。
  - **`pattern` / `uniqueItems` / 長さ・数値境界の網羅**:
    `notify_route` / `notify_route_lanes` 要素に `pattern: "^[A-Za-z0-9_-]{1,24}$"` + `uniqueItems: true`、
    `resource_key` に `pattern: "^[a-z0-9][a-z0-9:._/#-]{0,127}$"`、`base_sha` / `result_sha` に
    `pattern: "^[0-9a-fA-F]{7,40}$"`、`expected_sha256` に `pattern: "^[0-9a-fA-F]{64}$"`、
    `phone.open_url.url` に `pattern: "^https://\\S+$"`、`hub.log_event.ts` に明示オフセット付き RFC 3339
    `pattern`、`job_id` に `pattern: "^[A-Za-z0-9._-]{1,64}$"` を付与。
  - **重複自然文の圧縮とトークン予算ラチェット**:
    上記スキーマ制約で自明になった構文・範囲・例示を `description` から削り、1 ツール 1〜2 文へ圧縮する
    （実測 9,449 文字 → 目安 5,500〜6,000 文字、**約 35〜40%・約 1,000 トークン/ターン削減**）。
    加えて `tools/list` のバイト上限と決定的順序を検証するユニットテストを追加し、将来の肥大化を機械抑止する。
  - **キャッシュ属性の付与**: `2026-07-28` 応答の `tools/list` に `ttlMs: 300000`・`cacheScope: "private"` を付与。
  - **`memory-mcp/worker.js` の同期硬化**: 全 9 ツールへ `additionalProperties: false`・`minLength: 1`・配列上限を追加。
- **Tier B（JSON Schema 2020-12 合成キーワード・次期、互換検証後）**:
  - Gemini App・Muse・DSH・`agy` の 4 クライアントで `oneOf` / `if`-`then` の疎通テストを実施したうえで、
    以下の構造制約を段階適用する（非対応クライアントにはレガシー版スキーマを返す Dual-Era 切替も選択可）。

```json
{
  "type": "object",
  "properties": {
    "target_type": { "type": "string", "enum": ["bot", "group"] },
    "target": { "type": "string", "minLength": 1, "maxLength": 64 },
    "text": { "type": "string", "minLength": 1, "maxLength": 16000 },
    "mode": { "type": "string", "enum": ["chat", "task"], "default": "chat" },
    "title": { "type": "string", "minLength": 1, "maxLength": 120 },
    "mentions": { "type": "array", "items": { "type": "string" }, "uniqueItems": true },
    "idempotency_key": { "type": "string", "minLength": 1, "maxLength": 128 },
    "notify_route": { "type": "string", "pattern": "^[A-Za-z0-9_-]{1,24}$" }
  },
  "required": ["target_type", "target", "text"],
  "additionalProperties": false,
  "if": { "properties": { "target_type": { "const": "group" } } },
  "then": { "not": { "anyOf": [{ "required": ["mode"] }, { "required": ["title"] }] } },
  "else": { "not": { "required": ["mentions"] } }
}
```

- 同様に `pc.dsh_run_start` / `pc.agy_run_start` のルート排他は `not` + `anyOf`（2 つ以上の同時指定を禁止）と
  `timeout_secs` の `oneOf: [{ "const": 0 }, { "type": "integer", "minimum": 30 }]` で表現できる。
- `outputSchema` + `structuredContent` は、構造化 JSON を返す頻用読取ツール（`pc.dsh_run_status`・
  `pc.quota_status`・`hub.claim_list`・`pc.dsh_models`）へ次期適用し、SEP-2106 規約に従い
  `content[0].text` 併記を維持する。なお、複雑な `$ref` や外部 `$id` は SSRF / DoS 面を増やすため **見送り** とする。

---

### 3.3 観点 3: 認可・ディスカバリー硬化（RFC 9728 / RFC 9207 / RFC 8707 / SEP-1046 / CIMD）

`passkey-gateway/workers/mcp-gateway/worker.js` を全行精査した結果、現行構成は既に高い防御水準を
達成している一方で、`2026-07-28` 仕様および 2026〜2027 年の M2M 標準と照合すると 5 つの明確な差分がある。

#### 現行 `passkey-gateway` + SEP-1046 構成の実装済み項目 vs ギャップ

| 仕様・セキュリティ項目 | `workers/mcp-gateway/worker.js` の現行状態 | ギャップ・リスク | 優先度 |
| --- | --- | --- | --- |
| RFC 9728 PRM エンドポイント | `/.well-known/oauth-protected-resource` と `/mcp` サフィックスの両方を実装済（L698-700）。`offline_access` 非混入も適合 | `resource_name`（RFC 9728 §2 RECOMMENDED）が未設定。`401` の `WWW-Authenticate` が `scope="mcp"` を省略し、`resource_metadata` もルート URL のみ（L876-883） | **今すぐ**: `resource_name` 追加、`WWW-Authenticate` に `scope="mcp"` と `/mcp` 付き PRM URL を明示 |
| RFC 9207 `iss` 発行者識別 | AS メタデータに `authorization_response_iss_parameter_supported: true`（L358）、`POST /authorize` 成功 `302` に `iss=${origin}`（L772）を実装済 | 将来 OAuth エラーリダイレクト（`access_denied` 等）を追加した際に `iss` が漏れる構造（RFC 9207 §2 はエラー応答にも `iss` を要求）。共通リダイレクトヘルパ化が未実施 | **今すぐ**: 認可リダイレクト生成を共通関数化し、成功・エラー問わず `iss` 付与を不変条件化 |
| **RFC 8707 `resource` / `aud` 拘束** | `AUTHORIZE_HIDDEN_KEYS` に `"resource"` はあるが（L377）、`/authorize`・`/token`・`/mcp` で **一切検証・署名していない**（アクセストークンに `aud` クレームなし） | **最大ギャップ**: `2026-07-28` ではクライアントの `resource` 送信とサーバ側の `aud` 一致検証が **MUST**。複数 Worker 間のトークン横流し耐性を構造的に担保できていない | **今すぐ**: `/authorize`・`/token`（全 grant）で `resource` を `${origin}/mcp` または `${origin}` に正規化検証（不一致は `invalid_target`）し、トークンへ `aud` 埋込・`/mcp` で検証 |
| SEP-1046 `private_key_jwt` & 静的鍵退役 | `M2M_CLIENT_JWKS`（ES256）・`aud`/`iat`/`exp`（<=120s）/`nbf`/DO 単回 `jti` リプレイ防止・15 分短命トークンを実装済（L144-260, L825-866） | ① `ES256`（P-256）固定であり、`passkey-gateway#108` で進めた **`ES384`（P-384）段階移行**と未整合。② 移行用の静的 `CLI_TOKEN` が残存可能（`deploy-pc-bridge-gw.rs` L54） | **今すぐ**: `ES384` 検証追加（`token_endpoint_auth_signing_alg_values_supported: ["ES384","ES256"]`）＋全呼出元の SEP-1046 移行確認後 `DISABLE_CLI_TOKEN=1` で静的鍵を完全撤去 |
| スコープ粒度・Step-Up（SEP-2350） | 全 29 ツールが単一スコープ `"mcp"` | 読取専用の M2M 監視鍵と破壊・実行系（`pc.dsh_run_start` / `pc.agy_run_start`）の権限分離ができない。`403 insufficient_scope` 未実装 | **次期**: `M2M_CLIENT_JWKS` の各鍵へ任意 `scopes`（例: `["mcp:read"]`）を導入し、未認可ツール呼出時に `403` + `WWW-Authenticate: Bearer error="insufficient_scope"` を返却（対話クライアント互換のため `"mcp"` は上位互換エイリアス維持） |
| DCR 非推奨化 vs CIMD（PR #2858） | `POST /register`（RFC 7591）のみ。`application_type`（SEP-837）未検証、かつ `token_endpoint_auth_method: "none"` なのにダミー `client_secret` を返却（L712） | DCR は `2026-07-28` で非推奨（最短削除 `2027-07-28` 以降）。ただし無制限 CIMD 取得は Worker から外部への **SSRF 面** を新設する | **今すぐ**: `/register` の不要な `client_secret` 整理・`application_type` 受理。**次期**: `ALLOWED_CIMD_HOSTS` 許可リスト必須・`redirect: "manual"`・16KiB 上限・厳格 URL 検証付きで CIMD（`client_id_metadata_document_supported: true`）をオプトイン対応 |
| `2026-07-28` ヘッダ中継と検証 | `worker.js` L892 で `Mcp-Method` / `Mcp-Name` / `Mcp-Param-*` を転送せず破棄 | `2026-07-28` 厳格サーバとの通信失敗、および仲介器でのヘッダ・本文乖離攻撃の余地 | **今すぐ**: ヘッダ転送追加＋`MCP-Protocol-Version >= 2026-07-28` 時に `Mcp-Method`/`Mcp-Name` と JSON 本文の一致を検証し不一致は HTTP `400`（`-32020`）で Fail-Closed 拒否 |
| 補助 Worker 群の認証境界 | `memory-mcp` は単一静的 `MEMORY_TOKEN`（RFC 9728 なし）。`muse-relay` は `RELAY_TOKEN` で HA API を中継 | `memory-mcp` を `mcp-gateway` の Cloudflare **Service Binding**（`UPSTREAM_SERVICE`）配下へ閉じれば、外部公開面は OAuth 2.1 一本化できる | **今すぐ（運用確認）**: `memory-mcp` 公開ルートを Service Binding 経由に限定維持 |
| DPoP（RFC 9449）・WIF（`2027-03-30`） | 未実装 | `ext-auth` で Experimental 段階であり、主要利用クライアント（Gemini App / Muse）が未対応 | **見送り**: `2027-03-30` 仕様確定とクライアント実装確認後に着工 |

---

### 3.4 観点 4: MCP Apps 拡張の `/jobs/` ビューア適用可否 vs 独立 Web/PWA 維持のトレードオフ

`pc-bridge-mcp/src/jobs_ui.rs`（1,075 行、外部 CDN ゼロ・`.innerHTML` ゼロ・厳格 CSP・
`X-Frame-Options: DENY`・`frame-ancestors 'none'`）と `passkey-gateway/trial/caddy/Caddyfile.gate` の
現行 `/jobs/` ビューアに対し、[MCP Apps 拡張（`io.modelcontextprotocol/ui`、Stable `2026-01-26`）](https://modelcontextprotocol.io/extensions/apps/overview)
の適用可否を評価する。

#### 副次発見（現行 `/jobs/` の実コード不整合・即時修正推奨）

コード精査の結果、`pc-bridge-mcp` PR `#146`（`172dd2f`）で `/jobs/api` の軽量化のため
オンデマンドログ取得エンドポイント **`GET /jobs/log?id=<job_id>`** が追加され（`src/http.rs` L687、
`src/jobs_ui.rs` L447）、`jobs_ui.rs` のクライアント JS がログ展開時に `/jobs/log?id=...` を
フェッチする実装へ切り替わっている。しかし `passkey-gateway/trial/caddy/Caddyfile.gate`
（L260 `@jobs_ui path /jobs /jobs/ /jobs/api /jobs/ci` および L275 `@jobs_non_doc path /jobs/api /jobs/ci`）には
**`/jobs/log` が含まれていない**（`passkey-gateway` リポジトリ全体で `/jobs/log` の参照 0 件を実測確認）。
このため公開 URL（`https://app.example.invalid/jobs/`）経由のログ展開がゲート Caddy で
`pc-bridge-mcp` へ到達しない状態となっている。これは MCP Apps 検討より優先して即時修正すべきである。

#### 独立 Web/PWA 維持 vs MCP Apps 適用のトレードオフ比較

| 評価軸 | 現行 独立 Web/PWA（`https://app.example.invalid/jobs/`） | MCP Apps 拡張（`ui://` サンドボックス `iframe`） | 優位性 |
| --- | --- | --- | --- |
| モバイル単体起動・常時監視 | Android ホーム画面 PWA（WebAPK）として 1 タップ起動、3 秒自動更新・コンパクト表示・チャット非依存 | 会話ターン内のインライン表示が前提。単体起動や常駐ダッシュボード用途に不向き | **独立 PWA が圧倒的優位** |
| 認証・最小権限分離 | Passkey（Pocket ID + `oauth2-proxy`）認証後に Caddy が読取専用 **`X-Jobs-Token`** のみ注入。フル権限 `PC_BRIDGE_TOKEN` をブラウザ・ゲートへ一切露出しない | ホストの MCP OAuth トークン経路を共有。`ui://` 配信には `resources/list`・`resources/read` 実装と `mcp-gateway` フィルタ拡張が必要 | **独立 PWA が優位**（権限分離が明確） |
| セキュリティ境界（CSP / 埋込） | `X-Frame-Options: DENY` + `frame-ancestors 'none'` でクリックジャッキング完全遮断 | ホスト側サンドボックス `iframe` への埋込が必須（`_meta.ui.csp` 宣言 + `postMessage` 仲介） | 用途別に分離すべき（HTTP `/jobs/` の `DENY` は絶対に緩めない） |
| 横断観測範囲 | DSH・Agy・DS Bot・Active Leases・GitHub CI（`/jobs/ci`）を 1 画面へ統合。LLM トークン消費ゼロ | 会話コンテキスト内でツール結果（例: 特定ジョブのカード）を即時可視化し、`postMessage` で再確認・操作を連携できる | 全体監視は **PWA**、会話中ドリルダウンは **MCP Apps** |
| 利用ホスト対応状況 | スマホ・PC の任意ブラウザで 100% 動作 | [Extension Support Matrix](https://modelcontextprotocol.io/extensions/client-matrix) 上、主要対応は Claude Web/Desktop・ChatGPT・VS Code Copilot・Cursor 等。本環境主力の **Gemini Task・DSH CLI・`agy` CLI・`pc-cli`** では描画不可 | **独立 PWA が圧倒的優位** |
| ビルド・依存コスト | Rust `include_str!` / `include_bytes!` のみ（Node/npm 依存ゼロ） | 公式 `@modelcontextprotocol/ext-apps` SDK は Node.js 20+ / TypeScript 前提。ただし生 `postMessage` JSON-RPC によるバニラ JS 実装も仕様上は可能 | バニラ JS なら低依存で共存可能だが、Node SDK 導入は不可 |

#### 設計方針と優先度判断

- **今すぐ**:
  - **独立 Web/PWA（`/jobs/`）を一次運用コンソールとして維持**する（MCP Apps への置換はしない）。
  - `passkey-gateway/trial/caddy/Caddyfile.gate` の `@jobs_ui` と `@jobs_non_doc` に **`/jobs/log`** を追加し、
    公開経路経由のオンデマンドログ取得を復旧する（`scripts/verify-gate.sh` へ回帰テスト追加）。
- **次期（日常利用ホストが `io.modelcontextprotocol/ui` 対応になった時点）**:
  - 既存 HTTP `/jobs/` とは完全に分離された **薄型・読取専用の `ui://pc-bridge/jobs-card`** を追加機能として
    実装する（バニラ JS + 生 `postMessage` JSON-RPC、Node/TS ビルド依存ゼロ、`resources/read` 経由配信）。
  - クライアントが `_meta` で `io.modelcontextprotocol/ui` を宣言した場合のみ、`pc.dsh_run_status` /
    `pc.agy_run_status` に `_meta.ui.resourceUri` を付与し、非対応クライアントへのトークン・互換影響ゼロを保つ。
- **見送り**:
  - `/jobs/` PWA の廃止・MCP Apps 一本化、`pc-bridge-mcp` への Node.js / `@modelcontextprotocol/ext-apps`
    ビルド導入、HTTP `/jobs/` の `frame-ancestors 'none'` 緩和、`iframe` 内からの破壊操作（キャンセル・実行）
    の無条件許可。

---

## 4. 優先度別 実装 PR 候補と推奨着手順（全体ロードマップ）

クロスハーネス運用規約（1 コミット 1 論理変更・自己マージ禁止・`Author-Harness` 明記・最小依存）に
沿って、実装候補を 3 波（Wave 1: 今すぐ / Wave 2: 次期 / Wave 3: 見送り・監視）へ分割した。

### 4.1 実装 PR 候補一覧

| ID | 優先度 | 対象リポジトリ | PR タイトル案・内容 | 主な変更対象 | 完了検証基準（Runtime Proof） |
| --- | --- | --- | --- | --- | --- |
| **PR-1** | **今すぐ** | `passkey-gateway` | `fix(gate): expose /jobs/log under passkey forward_auth` — `@jobs_ui` / `@jobs_non_doc` へ `/jobs/log` を追加し、オンデマンドログ取得を復旧 | `trial/caddy/Caddyfile.gate`, `scripts/verify-gate.*` | `caddy validate` 合格、未認証 `GET /jobs/log?id=x` が `401`、認証済み `X-Jobs-Token` 注入で `200`/`404` 返却 |
| **PR-2** | **今すぐ** | `passkey-gateway` | `feat(mcp-gateway): forward & validate MCP 2026-07-28 headers + RFC 8707 aud binding` — ① `Mcp-Method` / `Mcp-Name` / `Mcp-Param-*` 転送と `2026-07-28` ヘッダ-本文一致検証（`-32020`）、② `IDEMPOTENT_MCP_METHODS` へ `server/discover` 追加、③ RFC 8707 `resource` 検証＋トークン `aud` 拘束、④ RFC 9728 `resource_name`・`WWW-Authenticate` `scope="mcp"`・RFC 9207 リダイレクト共通化、⑤ `M2M_CLIENT_JWKS` の `ES384` 対応 | `workers/mcp-gateway/worker.js`, `workers/mcp-gateway/worker.auth.test.js` | `node --test workers/mcp-gateway/*.test.js` 全件通過（ヘッダ改ざん `400 -32020`・別 `resource` 拒否・`ES384` 検証テスト追加） |
| **PR-3** | **今すぐ** | `pc-bridge-mcp` | `feat(mcp): add Dual-Era 2026-07-28 stateless support and header validation` — `SUPPORTED_VERSIONS` へ `2025-11-25` / `2026-07-28` 追加、`server/discover` 実装、`2026-07-28` 要求時の `Mcp-Method`/`Mcp-Name` 検証（HTTP `400` + `-32020`）・`resultType: "complete"`・`ttlMs`/`cacheScope`・`Mcp-Session-Id` 非返却・HTTP `404`（未実装メソッド）・`Origin` 検証を実装しつつレガシー `initialize` 互換を完全維持 | `src/mcp.rs`, `src/http.rs`, `src/http_tests.rs` | `cargo test --locked` 全件通過（Modern / Legacy 混在 Dual-Era 契約テスト追加） |
| **PR-4** | **今すぐ** | `pc-bridge-mcp`（+ `passkey-gateway`） | `refactor(tools): tighten JSON Schema 2020-12 Tier A constraints & compress descriptions` — allowlist 由来 `enum`・全識別子 `pattern`・重複自然文圧縮・決定的順序保証・`tools/list` サイズ上限ラチェットテスト追加（併せて `workers/memory-mcp/worker.js` の 9 ツールも `additionalProperties: false` 等を適用） | `pc-bridge-mcp/src/tools.rs`, `src/tools/tests.rs`, `passkey-gateway/workers/memory-mcp/worker.js` | `cargo test --locked` + `node --test workers/memory-mcp/*.test.js` 合格、`tools/list` 文字数 30% 以上削減を実測確認 |
| **PR-5** | **今すぐ** | `passkey-gateway` | `chore(mcp-gateway): retire legacy static CLI_TOKEN via DISABLE_CLI_TOKEN=1` — 全呼出元（`pc-cli`・Gemini Task VM）の SEP-1046 切替完了を監査後、`DISABLE_CLI_TOKEN=1` で静的 Bearer 鍵を無効化し `/register` の不要 `client_secret` を整理 | `scripts/deploy-pc-bridge-gw.rs`, `docs/pc-bridge-mcp.md`, `workers/mcp-gateway/worker.js` | 静的トークン `401` 拒否、SEP-1046 `private_key_jwt` で `/cli/tools` 疎通確認 |
| **PR-6** | **次期** | `passkey-gateway` | `feat(mcp-gateway): add fine-grained scopes (403 insufficient_scope) and allowlisted CIMD` — `M2M_CLIENT_JWKS` 鍵単位 `scopes`（`mcp:read` / `mcp:exec`）・`403` Step-Up 応答、および `ALLOWED_CIMD_HOSTS` 限定・SSRF 防御付き CIMD サポート | `workers/mcp-gateway/worker.js`, `worker.auth.test.js` | `mcp:read` 鍵での `pc.dsh_run_start` が `403 insufficient_scope` 返却、許可外ホスト CIMD の SSRF 拒否テスト通過 |
| **PR-7** | **次期** | `pc-bridge-mcp` | `feat(tools): add JSON Schema 2020-12 Tier B composition & selective outputSchema` — 主要クライアント互換実測後に `pc.dsbot_run_start` / `pc.dsh_run_start` へ `if`-`then` / `not` を適用し、頻用読取ツールへ `outputSchema` + `structuredContent`（`TextContent` 併記）を追加 | `src/tools.rs`, `src/mcp.rs`, `src/tools/tests.rs` | 4 クライアント疎通確認 + `cargo test --locked` 合格 |
| **PR-8** | **次期** | `pc-bridge-mcp` + `passkey-gateway` | `feat(tasks): opt-in io.modelcontextprotocol/tasks adapter for pc.dsh_ask` — `JobRegistry` 要約の軽量永続化、`tasks/get` / `tasks/cancel` 実装、`io.modelcontextprotocol/tasks` 宣言クライアント限定で `pc.dsh_ask` を `CreateTaskResult` 化（`mcp-gateway` の 100s タイムアウト特例依存を段階解消） | `pc-bridge-mcp/src/mcp.rs`, `src/dsh_jobs/*`, `passkey-gateway/workers/mcp-gateway/worker.js` | タスク作成 → ポーリング完了・キャンセル・非宣言クライアントへの同期フォールバック検証 |
| **PR-9** | **次期**（条件付き） | `pc-bridge-mcp` | `feat(ui): optional read-only MCP Apps card (ui://pc-bridge/jobs-card)` — 日常利用ホストが `io.modelcontextprotocol/ui` をサポートした時点で、バニラ JS + 生 `postMessage` の薄型読取専用 UI リソースを追加 | `src/mcp.rs`, `src/jobs_ui.rs`（または `src/mcp_app.rs`） | `ui://` リソース取得・CSP 契約テスト・既存 HTTP `/jobs/` `DENY` 不変確認 |

### 4.2 推奨着手順と再評価トリガー（Revisit Triggers）

推奨着手順は **`PR-1 → PR-2 → PR-3 → PR-4 → PR-5`**（Wave 1）である。
特に **`PR-2`（`mcp-gateway` のヘッダ転送・検証）を `PR-3`（`pc-bridge-mcp` の `2026-07-28` 厳格検証）より
先行**させることが重要であり、順序を誤るとゲートウェイが `Mcp-Method` / `Mcp-Name` を落として
`2026-07-28` クライアントが即座に `-32020 HeaderMismatch` で失敗する。

以下のトリガーが発生した時点で、Wave 2〜3（見送り・監視項目）を再評価し、必要なら ADR を起票する。

1. **2027-03-30 仕様確定（2027 年 3 月末）**:
   - **Progressive Discovery** が確定したら、`pc-bridge-mcp` 33 ツールの遅延読み込み対応を検討し、
     既存の `mcpfs` 併用運用（[mcpfs 検証ノート](2026-12-05-mcpfs-context-reduction.md)）との役割分担を再設計する。
   - **DPoP（RFC 9449）** または **WIF（WAG）** が Stable 昇格し、Gemini App / `rmcp` 等が実装したら、
     `mcp-gateway` の M2M トークンを Bearer から DPoP 送信者制約へ移行検討する。
   - **Tasks コア昇格** と **`ext-events` Webhook** が確定したら、`[DSH-DONE]` メール通知と
     MCP ネイティブイベント通知の橋渡し可否を再評価する。
   - **HTTP over stdio（HTTP/2）** が主要クライアントへ普及した場合に限り、`pc-bridge-mcp` での `rmcp` 採用を
     再検討する。
2. **主要クライアントの CIMD 移行アナウンス（2027-07-28 DCR 最短削除前）**:
   - Gemini App / Muse が公開 CIMD `client_id` ドメインを公表した時点で **PR-6** の `ALLOWED_CIMD_HOSTS` を
     有効化し、DCR 退役時期を計画する。
3. **日常利用ホストの `io.modelcontextprotocol/ui` 対応**:
   - DSH Web・Antigravity・Gemini App のいずれかが MCP Apps 描画に対応した時点で **PR-9** に着手する。

---

## 参照

### 一次ソース（MCP 仕様・ロードマップ・拡張・SDK）

- [MCP Specification 2026-07-28 Overview](https://modelcontextprotocol.io/specification/2026-07-28)
- [MCP 2026-07-28 Changelog](https://modelcontextprotocol.io/specification/2026-07-28/changelog)
- [MCP 2026-07-28 Base Protocol (`index.mdx`)](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2026-07-28/basic/index.mdx)
- [MCP 2026-07-28 Streamable HTTP Transport](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http)
- [MCP 2026-07-28 Versioning and Compatibility](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning)
- [MCP 2026-07-28 Tools Specification](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- [MCP 2026-07-28 Authorization](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization)
- [MCP 2026-07-28 Authorization Server Discovery](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization/authorization-server-discovery)
- [MCP 2026-07-28 Client Registration](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization/client-registration)
- [MCP 2026-07-28 Authorization Security Considerations](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization/security-considerations)
- [MCP 2026-07-28 Deprecated Features Registry](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2026-07-28/deprecated.mdx)
- [SEP-2106: Tools `inputSchema` & `outputSchema` Conform to JSON Schema 2020-12](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/seps/2106-json-schema-2020-12.md)
- [MCP Roadmap (2027-03-30 Target)](https://modelcontextprotocol.io/development/roadmap)
- [MCP Extensions Overview](https://modelcontextprotocol.io/extensions/overview)
- [MCP Extension Support Matrix](https://modelcontextprotocol.io/extensions/client-matrix)
- [MCP Tasks Extension 2026-07-28 (`ext-tasks`)](https://github.com/modelcontextprotocol/ext-tasks/blob/main/specification/2026-07-28/tasks.md)
- [MCP Tasks Guide](https://modelcontextprotocol.io/extensions/tasks)
- [MCP Apps Overview](https://modelcontextprotocol.io/extensions/apps/overview) /
  [modelcontextprotocol/ext-apps](https://github.com/modelcontextprotocol/ext-apps)
- [MCP OAuth Client Credentials Extension 2026-07-28 (`ext-auth`, SEP-1046)](https://github.com/modelcontextprotocol/ext-auth/blob/main/specification/stable/oauth-client-credentials/2026-07-28/oauth-client-credentials.mdx)
- [MCP Authorization Extensions (`modelcontextprotocol/ext-auth`)](https://github.com/modelcontextprotocol/ext-auth)
- [Official Rust MCP SDK (`rmcp`) CHANGELOG](https://github.com/modelcontextprotocol/rust-sdk/blob/main/CHANGELOG.md) /
  [`crates/rmcp/Cargo.toml`](https://github.com/modelcontextprotocol/rust-sdk/blob/main/crates/rmcp/Cargo.toml)

### 一次ソース（IETF OAuth 標準）

- [RFC 9728: OAuth 2.0 Protected Resource Metadata](https://www.rfc-editor.org/rfc/rfc9728)
- [RFC 9207: OAuth 2.0 Authorization Server Issuer Identification](https://www.rfc-editor.org/rfc/rfc9207)
- [RFC 8707: Resource Indicators for OAuth 2.0](https://datatracker.ietf.org/doc/html/rfc8707)
- [RFC 7523: JSON Web Token (JWT) Profile for OAuth 2.0 Client Authentication and Authorization Grants](https://datatracker.ietf.org/doc/html/rfc7523)
- [OAuth 2.1 Authorization Framework (`draft-ietf-oauth-v2-1-13`)](https://datatracker.ietf.org/doc/html/draft-ietf-oauth-v2-1-13)
- [OAuth Client ID Metadata Document (`draft-ietf-oauth-client-id-metadata-document-00`)](https://datatracker.ietf.org/doc/html/draft-ietf-oauth-client-id-metadata-document-00)

### 関連リポジトリ・関連ノート

- pc-bridge-mcp における直接 agy -p 実行ツール（pc.agy_run_*）の設計メモ（`2026-12-18-pc-bridge-direct-agy-run.md`）
- マルチハーネス環境における着手競合・デグレ防止アーキテクチャ設計（`2026-12-15-multi-harness-concurrency-and-regression-prevention.md`）
- [mcpfs による MCP ツール定義のコンテキスト削減](2026-12-05-mcpfs-context-reduction.md)
- 調査対象ソース（ローカル読み取り専用実査）:
  `pc-bridge-mcp`（v0.2.0 / `e96ad84`: `Cargo.toml`, `src/mcp.rs`, `src/http.rs`, `src/tools.rs`,
  `src/dsh_jobs.rs`, `src/dsh_jobs/registry.rs`, `src/dsh_jobs/route_guard.rs`, `src/claims.rs`,
  `src/jobs_ui.rs`, `src/security.rs`）、`passkey-gateway`（`origin/master` `ae18271`:
  `workers/mcp-gateway/worker.js`, `workers/mcp-gateway/worker.auth.test.js`,
  `workers/memory-mcp/worker.js`, `trial/caddy/Caddyfile.gate`, `scripts/deploy-pc-bridge-gw.rs`）
