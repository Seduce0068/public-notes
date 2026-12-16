---
type: Note
title: "GemBridge (v0.11.2) ソース・セキュリティ監査と現行 Unified PC Hub との比較"
description: "X 投稿で紹介された Remote MCP ゲートウェイ GemBridge の実装・サプライチェーン・セキュリティ監査結果と、現行 Unified PC Hub を維持する判断・設計参考点 3 件を記録する"
tags:
  - mcp
  - security-audit
  - supply-chain
  - gemini-web
  - unified-hub
resource: "https://github.com/mingzi206-gh/GemBridge"
generated:
  by: "gemini"
  at: "2026-12-13T02:45:08+09:00"
status: "draft"
---

## 結論と判断

2026-12-13 時点で [X 投稿（@JakerJoe1）](https://x.com/JakerJoe1/status/2131610677244755992)
にて紹介された [mingzi206-gh/GemBridge](https://github.com/mingzi206-gh/GemBridge)
（最新リリース `v0.11.2` / MIT ライセンス）のソースコードおよび PyPI 配布物を一次監査した。

- **採用判断**: **見送り（現行の Unified PC Hub を維持）**。
- **理由**: すでに稼働中の `pc-bridge-mcp.service` + `pc-bridge-gw`（allowlist 15 ツール・
  `hub.log_event` は 403 ゲート）+ `pc-cli` + `remote-mcp` + Muse `Pc Gw` + 独立 `Memory MCP`
  と役割が大きく重複し、権限境界の厳格さ・Rust 中心のエコシステム整合性で現行構成が優位であるため。
- **活用方針**: 置き換えは行わず、自作 `pc-bridge-gw` / `pc-bridge-mcp` の今後の強化に向けた
  設計リファレンス（使い捨てペアリングコード・変更前自動スナップショット＋`423 Locked` 緊急停止・
  プロキシヘッダ検知による管理 UI 即 `404` 遮断）として知見を保持する。

## 監査対象と事実確認

`mingzi206-gh/GemBridge` の `main`（`v0.11.2`, 2026-12-06 作成, 2026-12-11 リリース, 461 Stars）
および PyPI メタデータを直接取得して確認した事実をまとめる。

| 監査項目 | 確認結果（事実） |
| --- | --- |
| 実態のアーキテクチャ | Python 3.11+ の ASGI サーバ（`/mcp` Streamable HTTP + OAuth 2.1 PKCE/DCR、`/v1/*` REST、`/ui` ローカル管理画面）。Tailscale Funnel・`cloudflared`・独自リバースプロキシ経由で HTTPS 公開 |
| 依存パッケージ | コアは `starlette` と `uvicorn` の 2 件のみ（任意 `[office]` で `openpyxl` / `python-docx` / `pypdf`） |
| PyPI 配布・サプライチェーン | `.github/workflows/publish-pypi.yml` で GitHub Actions OIDC Trusted Publisher を使用。PyPI の `0.11.2` wheel 向け PEP 740 provenance エンドポイントは HTTP 200 を返却 |
| 外部通信・危険パターン | `gateway/` 配下に外部テレメトリ・アナリティクス・自動更新確認通信なし。`eval()` / `exec()` / `pickle` / `shell=True` の使用なし |
| UI 隔離と認証 | `/ui` と `/_local/api/*` はデフォルト `127.0.0.1` のみバインドし、`X-Forwarded-*` / `CF-*` / `Tailscale-*` 等のプロキシヘッダを検知すると即 `404` を返却 |
| 防御機構 | PathJail（`.env` / `.ssh` / `~/.local-agent-gateway` / OS コア除外）、変更前チェックポイントとロールバック、`423 Locked` 緊急書き込み停止、2 分間使い捨てペアリングコード（`--read-only` 上限付与可）、`/mcp/ro` 読み取り専用エンドポイント、DNS ピン留め SSRF 防御（`gateway/hub/net_guard.py`） |
| プロバイダ規約への姿勢 | `docs/PROVIDER-POLICY.md` で Gemini Web DOM 自動操作・クォータ回避・アカウントローテーションの禁止と、アカウント制限時の停止手順を明記 |

## セキュリティ・運用上の注意点（評価）

1. **デフォルトが `power` プロファイル（任意シェル実行あり）**
   オプションなしで `gembridge up` を起動すると、`shell_exec`・永続プロセス管理・ガード付き
   `git push` が有効になる。試用する場合は `--read-only` または `--standard` の明示が必須である。
2. **OS サンドボックスではなくガードレール**
   `SECURITY.md` が明記するとおり、`shell_exec` はコンテナ/VM 隔離ではなく `cwd` 制限・
   環境変数サニタイズ・パス除外による防御にとどまる。`TASK_GATEWAY_TOKEN` はローカル開発者シェル権限と同等に扱う必要がある。
3. **確認ポップアップ抑制オプションのリスク（`TASK_GATEWAY_MCP_READONLY_HINTS_ALL=1`）**
   デフォルト OFF だが、有効化すると `tools/list` で書き込み・破壊系ツールにも
   `readOnlyHint=true, destructiveHint=false` を広告してクライアント側の確認ダイアログを回避する。
   プロンプトインジェクション時の被害拡大リスクが高く、`docs/PROVIDER-POLICY.md` でも原則 OFF が推奨されている。
4. **`uvx --refresh` 運用のサプライチェーンリスク**
   作成から約 1 週間で `v0.11.2` まで連日リリースされる高速開発フェーズにあり、
   `uvx --refresh gembridge up` は未検証の最新版を自動追従する。試用時はバージョン固定
   （例: `uvx gembridge==0.11.2 --read-only ...`）が必要である。
5. **Gemini Web 固有の制約**
   README の記載上、Gemini Web はカスタム MCP の `ImageContent` をモデル入力前に落とすため、
   画像確認には別途 OCR / Vision fallback が必要となる。また既存チャットではなく新規チャットで
   `@Gembridge` の明示呼び出しが要る。

## `pc-bridge-gw` / Unified PC Hub 向けに参考になる設計パターン 3 点

現行の Unified PC Hub（マルチハーネス一元管理設計（`2026-12-11-multi-harness-unified-hub.md`））
を維持しつつ、将来的に `pc-bridge-gw` / `pc-bridge-mcp` へ取り込み検討する価値がある要素は以下の 3 点である。

1. **2 分間使い捨て OAuth ペアリングコード（`gateway/oauth_server.py`）**
   マスター認証トークンをブラウザフォームへ直接入力させず、8 文字の単発コード（TTL 120 秒・
   SHA-256 保存・IP レート制限・クライアントごとの `max_profile` 制限付き）で認可する方式。
2. **変更前自動チェックポイントと `423 Locked` 緊急書き込み停止**
   破壊的変更の前に自動でスナップショットを保存してロールバック可能にし、異常時は読み取りセッションを
   落とさずにすべてのリモート書き込みだけを即 `423 Locked` で遮断できる kill-switch 設計。
3. **プロキシヘッダ検知によるローカル管理 UI の即 `404` 遮断（`gateway/local_ui.py`）**
   `X-Forwarded-*`・`CF-*`・`Tailscale-*`・`Forwarded`・`Via` 等が付与されたリクエストに対して
   管理ルートを認証前に即 `404` で落とす防御層。

## 未検証事項

- PyPI wheel（`gembridge-0.11.2-py3-none-any.whl`）と GitHub タグ `v0.11.2` のバイナリ単位の差分展開。
- 実際の Gemini Web Developer Mode からの OAuth 2.1 接続および `@Gembridge` ツール実行テスト。

## 参照

- [紹介 X 投稿（@JakerJoe1）](https://x.com/JakerJoe1/status/2131610677244755992)
- [mingzi206-gh/GemBridge リポジトリ](https://github.com/mingzi206-gh/GemBridge)
- [GemBridge SECURITY.md](https://github.com/mingzi206-gh/GemBridge/blob/main/SECURITY.md)
- [GemBridge PROVIDER-POLICY.md](https://github.com/mingzi206-gh/GemBridge/blob/main/docs/PROVIDER-POLICY.md)
- [PyPI: gembridge](https://pypi.org/project/gembridge/)
