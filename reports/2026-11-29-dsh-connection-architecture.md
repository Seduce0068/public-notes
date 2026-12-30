---
type: Report
title: "DSH の接続方式・Web/TUI の軽量性・スマホ接続の調査"
description: "DSH 0.2.3-alpha.2 の実行時構成と同梱資料を照合し、接続方式、TUI の有無と軽量性、スマホ接続可否を整理した調査報告"
tags:
  - dsh
  - web-ui
  - tui
  - mobile
generated:
  by: "deepseek-harness (swarm-research / swarm-unlimited)"
  at: "2026-11-29T13:31:49+09:00"
status: "draft"
---

## 結論（3 つの問いへの回答）

1. **接続方式**: はい。PC 上で `dsh web` が動き、ブラウザから接続する形です。
   DSH 本体は loopback（`127.0.0.1:<port>` / `127.0.0.1:<port>`）だけで待ち、外部公開は
   Tailscale Serve + Caddy + oauth2-proxy（OIDC / passkey）が担当します。
2. **TUI が軽いか**: 現時点では**比較できません**。実行版 0.2.3-alpha.2 には
   同梱の `tui` プロファイル・テンプレート・TUI アプリ bundle が存在せず、
   この PC にも `tui` プロファイルはありません。構成上は Web の方が表面層が
   重いですが、「TUI の方が軽い」ことを実証する実装も計測もありません。
3. **スマホから接続できるか**: **Web UI は構造上可能**です（HTTPS + tailnet +
   PWA プラグイン導入済み）。ただしスマホ実機での確認は未実施で、DSH 本体の
   公式ドキュメントにモバイル対応の明記はありません。TUI はブラウザから
   接続する対象ではありません（現行版に実装自体がありません）。

## 調査範囲と除外範囲

- 対象: 実行中の DSH 0.2.3-alpha.2、`DSH_PROFILE=web`、インストール先
  `~/.npm-global/lib/node_modules/@deepseek-ai/dsh/`、ユーザープロファイル
  `~/.dsh/profiles/web/`。
- 情報源: 実行時観測（`ps` / `ss` / `tailscale serve status` / `curl`）、同梱ドキュメント
  とソース、プロファイル内のプラグイン資料。外部 Web 検索は不要と判断し使用しない。
- 除外: スマホ実機での動作確認、TUI のベンチマーク（実装が存在しないため）、
  認証情報の価値の調査（構造のみ確認し、トークンやクッキー値は取得しない）。

## 確認済み事実

### 実行時トポロジー（2026-11-29 13:21〜13:31 観測）

| 要素 | 観測結果 |
| --- | --- |
| DSH プロセス | `:<port>`（public-url `:<port>`）と `:<port>`（public-url ルート）の 2 つ |
| リスナー | `127.0.0.1:<port>` / `127.0.0.1:<port>` のみ（直接の外部到達は不可） |
| 外部公開 | `tailscale serve status`: `:<port> (tailnet only)` → `127.0.0.1:<port>` |
| 認証 | Caddy `forward_auth` → oauth2-proxy（`127.0.0.1:<oauth2-proxy-ports>`）→ OIDC `:<port>` |
| 経路分離 | `:<port>` の `/agent/*` → `:<port>`、それ以外 → `:<port>` |
| 現セッション | `DSH_WEB_URL=https://...:<port>/`、`DSH_PROFILE_DIR=.../profiles/web` |

- `curl -L https://...:<port>/` は 200 で認証 interaction ページへリダイレクトされる。
  これは「ログイン済み」ではなく「認証ゲートに到達できた」ことを示す。
- 公式ドキュメントは、loopback で待つ Web GUI を別マシンのブラウザから使うには
  リバースプロキシが必要と明記する。Host 保持、マウント接頭辞の除去、Upgrade 転送、
  Cookie スコープの書き換え、ベアマウントのリダイレクトが要件。
  — `docs/user/guide/public-deployments.md:5,15-27`
- `--public-url` は表示用の公告であり trust を与えない。trust を与えるのは
  `--trusted-host`（繰り返し指定可、port なしは任意ポートに一致）。
  両プロセスはブラウザ可視 authority を `--trusted-host` で明示している。
  — `dsh web --help`、`docs/user/guide/public-deployments.md:13,23-27`

### Web 側とブラウザ側の責務

- Web プロファイルは `dsh-base` + `dsh-web-app`。同梱 README は Web を
  「browser chat、モデル・設定管理、セッション履歴」を提供すると説明。
  — `node_modules/@deepseek-ai/dsh-official-bundles/src/bundles.ts:14-19`
  — `node_modules/@deepseek-ai/dsh-web-app/README.md:14-16`
- 権威ある状態・永続化・変更順序・アクセス方針・ストリーム生成は Host 側が所有する。
  — `docs/subsystems/web-client.md:1` および Layers and ownership 表
- ブラウザ側もクライアントモデル・状態ミラー・コマンド送信を持つため、
  「表示と入力だけ」と言い切るのは不正確。ファイル読み書きやコマンド実行の
  実行主体はサーバ側エージェント。 — `docs/user/guide/index.md` Run a task
- 起動ディレクトリが既定のファイルシステム位置になり、Web UI はワークスペースを
  明示追加するまで選択済みにならない。 — `docs/user/guide/index.md:3-4`

### TUI の有無（`dsh tui` の正体）

- `dsh <name>` は `dsh --profile <name>` の省略形。`dsh tui` はサブコマンドではなく
  プロファイル名の例。 — `src/args.ts:13-14`、`README.md:11`
- 同梱 `PROFILE_TEMPLATES` は `acp` / `web` / `headless` / `sdk` / `sdk-minimal` の
  5 つだけで、`tui` は含まれない。 — `node_modules/@deepseek-ai/dsh-official-bundles/src/bundles.ts:9-26`
- この PC で `dsh tui --help` を実行すると
  `profile "tui" does not exist; create it with 'dsh plugin --profile tui add <package>'`
  で失敗する。`~/.dsh/profiles/` にも `tui` は存在しない。
- 未存在プロファイルを `dsh plugin --profile tui add <package>` で初期化しても、
  既定 bundle は `@deepseek-ai/dsh-base` のみ。TUI アプリ本体は別途指定が必要で、
  本調査ではその正式なパッケージ名を確認できなかった。
  — `node_modules/@deepseek-ai/dsh-official-bundles/src/bundles.ts:47-48`
- インストール済み `@deepseek-ai/*`  packages（約 349 個）に `dsh-tui` 相当はなし。
  `dsh-terminal` / `dsh-client-ui-sidebar-terminal` 等は Web サイドバーの
  ターミナル機能とエージェント用永続シェル基盤であり、TUI フロントエンドではない。
  — `node_modules/@deepseek-ai/dsh-client-ui-sidebar-terminal/README.md:2,12`
- 一部 README に「future TUI」「TUI composition」という設計上の言及があるが、
  これは将来像の記述であり、同梱実装の証拠ではない。
  — `node_modules/@deepseek-ai/dsh-api-remotes/README.md:36`

### 軽量性の比較

| 比較軸 | Web | headless（参考） | TUI |
| --- | --- | --- | --- |
| プロファイル層 | base + web-app | base + headless | 実装なし |
| パッチ行数 | 657 行 + presets 4 ファイル | 46 行 | — |
| Host webserver | あり | なし | — |
| ブラウザ React GUI | あり | なし | — |
| 実測 RSS | 約 822 MB と 1.19〜1.30 GB | 未計測 | 未計測 |

- パッチ行数は `wc -l` による。挿入行数の比較では Web 110 行 / headless 2 行だが、
  計測方法を混同しないこと。 — `node_modules/@deepseek-ai/dsh-web-app/cordis.patch.yml`、
  `node_modules/@deepseek-ai/dsh-headless/cordis.patch.yml`
- `dsh-headless` は「GUI・サーバ・ブラウザなしで 1 タスクを実行して終了」する。
  — `node_modules/@deepseek-ai/dsh-headless/README.md:10-12`
- したがって「構成上 Web の表面層が重い」までは言えるが、
  「TUI が軽い」は実装不在のため未確認。同じ Node ランタイムと共通 `runProfile`
  経路を使う点も、UI レンダリング層の差と区別して扱う。
  — `src/profile-boot.ts:1-5`、`src/bin.ts:26-42`

### スマホ接続

- `tailscale serve status` の `:<port>` は `tailnet only`。スマホが同じ tailnet に
  参加していない場合はこの経路で到達できない。ACL と DSH 認証も別途必要。
- PWA / Web Push には HTTPS または localhost が必要。Tailscale の
  `https://<tailnet>` は要件を満たす。 — プラグイン `README.md:30`、
  `packages/dsh-mobile-maxxing/docs/USAGE.ja.md:417`
- `web` プロファイルは `dsh-mobile-maxxing` を bundle と dependency に含む。
  インストール版は 1.0.18（ローカル fork tgz）。`cordis_inspect` でも
  マウント済みプラグインとして確認でき、PWA manifest の HTTP 応答は 200。
  — `~/.dsh/profiles/web/package.json:6-11,56`
- プラグイン README は「HTTPS の DSH URL をスマートフォンで開く」手順を記載。
  — `dsh-mobile-maxxing/README.md:74-84`
- ただし同 README の検証対象 DSH は 0.2.1-rc.2〜0.2.2-rc.4 までで、
  0.2.3-alpha.2 は含まれない。実機行列・体感・Push 配送も未確認と明記される。
  — `dsh-mobile-maxxing/README.md:28`、
  `packages/dsh-mobile-maxxing/docs/BACKLOG-20261115.ja.md:24,29`、
  `packages/dsh-mobile-maxxing/docs/PERFORMANCE.ja.md:107`
- DSH 本体の同梱ドキュメントには PWA / スマホ / モバイルブラウザの
  公式記述が見当たらない（grep で一致なし）。モバイル機能はプラグイン側の説明。

## 未確認事項

- TUI アプリ bundle の正式名称と導入手順（現行版に同梱なし）。
- TUI が存在した場合の CPU・メモリ・起動時間の実測比較。
- スマホ実機での表示、Service Worker 登録、ホーム画面追加、オフライン起動、
  Web Push 購読・配送。
- 現在の DSH 0.2.3-alpha.2 と `dsh-mobile-maxxing` 1.0.18 の機能互換性。
- TUI をブラウザや SSH 経由で使う手順の公式記述（資料上なし）。

## 推奨される次の一手

1. スマホで tailnet に参加し `https://...:<port>/` を開き、PWA 追加と設定画面の
   テスト通知を実機確認する。公式保証ではないため、不具合はプラグイン側として扱う。
2. TUI を使いたい場合は、まず `dsh --help` の例が「カスタムプロファイルの例」である
   ことを踏まえ、公式に TUI bundle が提供されるかを確認する。現状の代替は
   Web 内のサイドバーターミナルまたは `dsh headless` である。
3. メモリ削減が目的なら、2 つの web インスタンス（`:<port>` / `:<port>`）の役割を
   洗い直し、統合できるか検討する。ただし `:<port>` の `/agent/*` 振り分けなど
   ルート設計上の理由があるため、構成変更前に経路を確認する。

## 調査プロトコルとモデル

- `swarm-unlimited`（完全無制限プロファイル）で `swarm-research` を実行。
  情報源は hybrid（ローカル実行時観測 + 同梱資料）。
- R1 で 4 論点に分割し、R2 で 4 体、R4 で 2 体の敵対検証エージェントを並列起動。
  R3 と R5 は親が未解決点を直接確認し、R6 で親が集約した。
- 使用モデル（すべて opencode-go、レジストリ上 active / 0 USD、確認日 2026-11-28）:
  `hy4-flash-free`（R2-A / R4-V1、実行時トポロジーと敵対検証）、
  `beam-free`（R2-B / R2-D、資料調査）、
  `hungerg-free`（R2-C / R4-V2、構成調査とモバイル検証）。
  特定モデルを優位と決めつけず、担当の独立性と速度を基準に割り当てた。
- 同時起動数は最大 4（観測）、深度 1、トータル起動数 6。
  プロファイル上の上限は同時 80 / 深度 80 だが、実際のハーネス cap は未確認。
- R4 で R2-C の「パッチ行数」表現を修正し、R2-C の「将来 TUI」言及を
  過剰解釈として格下げした。停止理由はゴール達成（未解決点は上節に明示）。

### 補遺（2026-11-29 13:57 追記）

- 前節の「TUI 実装なし」は、**実行版 DSH 0.2.3-alpha.2 の同梱テンプレートと
  現行 `~/.dsh/profiles/` の話**であり、TUI 全般の不存在を意味しない。
  コミュニティ bundle `@deepseek-harness-tui/dsh-tui` 0.19.0 とカスタム profile
  `~/.dsh-agentrouter/profiles/dsh-tui/` が別 DSH_HOME にインストール済み。
- 詳細とその後の影響範囲調査は
  [DSH の TUI 核・Zed ACP・Web 2 インスタンス統合の影響範囲調査](2026-11-29-dsh-acp-tui-consolidation-impact.md)
  を参照。

## 参照

- DSH インストール版ユーザードキュメント
- `公開デプロイ（インストール版）`
- `モデルレジストリ`
- `dsh-mobile-maxxing README`
