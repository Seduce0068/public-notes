---
type: Report
title: "DSH プラグイン導入時のホットリロード調査"
description: "DSH 0.2.2-rc.5 の web プロファイルを対象に、再起動・新規セッションなしでプラグインを反映させる仕組みと限界を、ローカル実測と一次情報で調査した報告"
tags:
  - dsh
  - plugin
  - hmr
  - hot-reload
generated:
  by: lead
  at: "2026-11-28T15:20:00+09:00"
status: "draft"
---

## 概要

結論を先に述べる。

- 追加で導入すべき「ホットリロード用プラグイン」は見つからなかった。DSH 本体が
  `@deepseek-ai/dsh-hmr` を直接依存として同梱し、実行中の web プロファイルで有効である。
- 一方で、ホットリロードを担うパッケージ自体は2つ存在する。Host 側の
  `@deepseek-ai/dsh-hmr` と Web 側の `@deepseek-ai/dsh-client-hmr` である。
  どちらも標準構成に含まれ、ユーザーが別途選ぶ optional bundle ではない。
- 「再起動・新規セッションなし」は無条件には成立しない。Host プラグインの
  新規インストール／通常の有効・無効切り替えは HMR により同一実行セッションに反映され得るが、
  agent preset の変更、Host release の変更、`restart-required` の結果、
  `package.json` のみの編集などは例外である。
- Web のクライアントプラグインは、graph 変更ならページリロードなしで反映される。
  ただしコード再ビルドの差し替えには `pnpm run dev:web` の watcher が必要で、
  調査時点の環境ではその watcher は稼働していなかった。
- サードパーティ製のホットリロードプラグインは2件見つかった（`dsh-hot-reload` と
  `@shirakawa-kotone/dsh-hot-reload`）。いずれも公式 DeepSeek 製ではなく、
  標準の `dsh-hmr` で要件が満たせるなら導入する理由はない。

調査は `swarm-research` の R1〜R5 を完全無制限プロファイルで実施し、R6 で親が出典と
妥当性を集約した。R4 では親の暫定結論に対する敵対的検証を行い、全称肯定を条件付き命題へ
格下げした。関連する先行調査として
[DSH / OpenCode プラグイン導入調査](2026-11-27-dsh-opencode-plugin-survey.md) がある。

## 調査範囲と方法

- 対象: 実行中の DSH `0.2.2-rc.5`（npm インストール版）、プロファイル `web`、
  GUI は `https://<host>.<tailnet>:8445/`。
- 情報源: ローカルのインストール済みパッケージとプロファイル、`dsh --profile web --dump-config`、
  `plugin_manager` の読み取り、公式 GitHub リポジトリ、npm レジストリ、公式ドキュメント。
- 並列調査: R1 棚卸し 2体、R2 一次調査 6体、R4 敵対的検証 2体、R5 補足 1体。
  R3 はギャップ確認を親が実施した。使用モデルは opencodeGO の登録済み 5モデルのうち
  `hy4-flash-free` を既定とし、R5 のみ `deepseek-v4.1-flash` を明示選択した。
- 除外: 実機へのプラグイン導入・有効化、プロファイル設定の書き換え、外部への書き込み、
  課金を伴う操作。したがって `application: applied` の実測は行っていない。

## 確認済みの現状（Runtime Proof）

| 項目 | 確認結果 | 根拠 |
| --- | --- | --- |
| 実行バージョン | `0.2.2-rc.5` | `DSH_INSTALL_DIR/package.json` |
| HMR 依存 | `@deepseek-ai/dsh-hmr` を直接依存 | 同上 |
| プロファイル | `web`、`DSH_PROFILE_DIR=~/.dsh/profiles/web` | 環境変数 |
| HMR ランタイム行 | `include:hmr` / `@deepseek-ai/dsh-hmr` / `enabled: true` / `fiberPhase: active` | `plugin_manager list_plugins` |
| HMR 設定 | `disabled: !!js '!ctx.get(''profileContext'')'`、`config.root: []` | `dsh --profile web --dump-config` |
| Web 側 HMR | `client-hmr` / `@deepseek-ai/dsh-client-hmr` が常時マウント | 同じく `--dump-config` |
| dev:web watcher | 稼働していない（8445 のリスナーのみ存在） | `pgrep -af 'dev:web\|vite\|tsdown'`、`ss -ltnp` |
| バンドル総数 | 38 件。hot-reload 用の追加バンドルはなし | `plugin_manager list_bundles` |

`root: []` はソース監視を意味しない。公式 README は空リストを「明示登録済みの設定監視だけを残す」
と定義し、設定監視は profile manifest、profile patch、home patch の3つである。

## npm レジストリ上の位置づけ

R5 のレジストリ確認で、次の事実が判明した。

- `@deepseek-ai/dsh-hmr` は npm に公開されているが、`dsh.bundle.patch` を持たない。
  つまり導入対象のバンドルではなく、DSH 本体と `@deepseek-ai/dsh-base` が
  `0.2.2-rc.5` を exact 依存として同梱する内部モジュールである。
- `@deepseek-ai/dsh-client-hmr` も同様に `@deepseek-ai/dsh-web-app` が exact 依存として
  同梱する。`dsh.client` フィールド（platform=web、inject=dsh-client-modules、
  immediately=true）を持つ。
- dist-tags は `@deepseek-ai/dsh-hmr` が `latest=0.1.6-alpha.2`、
  `next=0.2.2-rc.5`、`alpha=0.2.3-alpha.2` である。したがって
  `npm install @deepseek-ai/dsh-hmr` は古い latest を引き、バージョン不整合を起こす。
  **単独導入はしないこと。**
- npm 検索の範囲で、DSH 向け hot-reload 追加パッケージはこの2件以外に見つからなかった。
  近縁の `@deepseek-ai/cordis-plugin-hmr` は Cordis フレームワーク向けで、DSH の
  optional / on-demand bundle ではない。
- 公式 GitHub の `OPTIONAL_BUNDLES` と `ON_DEMAND_BUNDLES` にも hot-reload 用は存在しない。
  ただし rc.5 タグ固定での再確認はタイムアウトで未実施である。

## Host 側の仕組み

### dsh-hmr の役割

`@deepseek-ai/dsh-hmr` は、モジュール置換・Include 更新・プロファイル設定変更を
1つのキューで直列化する。パッケージのインストールはキュー外で行われるが、
Plugin Manager の操作は HMR のプロファイル監視と `reconcileProfile()` を共有し、
`runExclusive()` を保持したまま実行される。

公式 README の記述（[packages/boot/hmr/README.md](https://github.com/deepseek-ai/deepseek-harness/blob/dsh-v0.2.2-rc.5/packages/boot/hmr/README.md)）:

> Direct Plugin Manager operations apply without waiting for file events.
>
> Profile recompositions run by HMR's profile watches and by Plugin Manager also replace
> plugins whose loaded files below the profile directory changed on disk.

このため、プロファイル配下の `node_modules` や link 先でファイルが in-place に変更された
パッケージは、次回の再構成で再起動なしに差し替わる。ソース監視（`root: ["."]`）は不要である。

### plugin_manager の適用結果

`application` は閉じた union で、永続化とは独立に観測された適用結果を示す。

- `applied`: 変更が効いており再起動不要
- `restart-required`: 保存済みだが未適用。理由は `no-hmr` / `package-moved` /
  `host-module` / `unmanaged-plugin` / `module-comparison`
- `overridden`: 上位レイヤ（例: agent preset）が勝ち、未反映
- `failed` / `cancelled`: 失敗または取り消し

公式ツールカタログは `application` を権威ある結果と定め、`applied` 以外には
`nextStep` が付くと明記する（[docs/tool-catalog.md](https://github.com/deepseek-ai/deepseek-harness/blob/master/docs/tool-catalog.md)）。
実装では `reload()` が HMR の有無を判定し、HMR があれば `hmr.reconcileProfile()` を呼ぶ。
HMR がなければ `restart-required` と `no-hmr` を返す。

### 再起動が必要なケース

R4 の反証で、以下は HMR が有効でも再起動または別の手段が必要と確認した。

| 条件 | 内容 |
| --- | --- |
| `no-hmr` | Headless / SDK / ACP は YAML で hmr を無効化。再有効化には profile patch が必要 |
| `host-module` | プロセス entry の静的グラフに含まれるモジュールの変更 |
| `unmanaged-plugin` | Loader ツリー外で動くプラグインの変更 |
| `module-comparison` | モジュールキャッシュを検査できない、または disk と比較できない場合 |
| `package-moved` | runtime resolution が移動済みパッケージを公開できない場合 |
| `package.json` のみ | 変更は検出されず、次回の再構成または再起動まで効かない |
| packed worker | `loadCache` / `require.cache` を公開しないためコード置換は再起動必須 |
| Plugin Manager 外の install | 依存のみの manifest 変更は再構成を誘発しない |

さらに、link パッケージが `dsh-app-boot` / Cordis / Loader などを静的 import すると
host module が比較範囲に入り、以降の操作が `restart-required` を返す。
現在の web プロファイルには複数の `link:` 指定が存在するため、この条件は理論上のものではない。

## Web 側の仕組み

`@deepseek-ai/dsh-client-hmr` は Host のプラグイングラフを SSE（`/plugins/events`）で
ブラウザへ配信する。graph フレームは接続時とグラフ変更時に送られ、
rebuilt フレームは再ビルド検知時に送られる。

- 通常の有効／無効切り替えは、ページリロードなしで Host とブラウザの両方に反映される。
- コード再ビルドの差し替えには `pnpm run dev:web` の watcher が必要である。
- 差し替え時はプラグインが再マウントされ、そのプラグイン内の React state は失われる。
  session / workspace / connection の state は生存する。
- Host が別 release を配信している場合、ページは一切フレームを適用せず、
  ページリロードを待つ。プラグイン一覧の retry でも別 release は読み込まれない。
- SSE が非 200 で切断されると、ブラウザはストリームを恒久的に閉じ、
  リロードまで更新も release 変更検知も行わない。
- Electron はこの SSE 経路の対象外である。

実行時コンテキストの記述どおり、watcher の有無を確認せずに「自動更新される」と
約束してはならない。調査時点では watcher が稼働していなかったため、
client プラグインのコード再ビルドが自動反映されることは実測していない。

## preset・ツール・スキルの違い

ここが「新規セッションなし」を判断するうえで最も重要な分岐である。

| 変更の種類 | 同一セッション | 必要な操作 |
| --- | --- | --- |
| Host プラグインの新規インストール／通常の切替 | 反映され得る | 次 turn を待ち、`application` を確認 |
| Host グローバルの任意ツール（bundle 切替） | 反映される | 次のリクエストを待つ |
| agent preset が提供するツール・スキル・prompt | 反映されない | 再起動後に New Session |
| 既に mount 済み provider 由来のスキル追加 | 反映される | 次の model step で catalog replacement を確認 |
| skill 本文のみの編集 | 反映される | 次回の `skill` 呼び出し |

`compositions.md` は「Existing sessions and their children keep the plugin revision they
started with」と明記する。また `new-session-blank-reuse` ガイドによれば、New Session は
未開始の blank Session を再利用するため、その Agent がロード済みなら古い composition を
保持する。preset 変更後は Host を再起動してから New Session を作るのが確実である。

ツール宣言は proposed step ごとに `ctx.tools.resolve()` で確定する。したがって
HMR や MCP 再接続で step 中にツールが再登録されると、その step の未開始の呼び出しは
失敗する。「入れた直後すぐ呼ぶ」ではなく、次の step を待つ運用が必要である。

## コミュニティの実例と既知の問題

公式リポジトリは Issues が無効で、報告は Discussions に集中している。

- [discussion #12301](https://github.com/deepseek-ai/deepseek-harness/discussions/12301)
  は「差し替えは削除＋インストールであり、HMR なら再構成が走って `applied` になる」と
  説明する。`restart-required` は `package-moved` などの理由が付いた場合に限る。
- [discussion #13832](https://github.com/deepseek-ai/deepseek-harness/discussions/13832)
  は「package の add / remove / upgrade は HMR キュー外で実行され、起動以来 Running の
  bundle は再起動なしでは削除できない」と明言する。これはバグではなく設計境界である。
- [discussion #10774](https://github.com/deepseek-ai/deepseek-harness/discussions/10774)
  では、profile 外のローカルプラグインをソース編集でホットリロードするには
  `base` と `root` の**両方**を起動前に設定する必要があったと報告されている。
  base bundle が `root: []` を提供するため、`root` だけの指定では監視が有効にならない。
- [discussion #10897](https://github.com/deepseek-ai/deepseek-harness/discussions/10897)
  と [discussion #13623](https://github.com/deepseek-ai/deepseek-harness/discussions/13623)
  は、0.2.2-rc 系の `moduleGraph()` が `require.cache` の `child.filename` を型チェックせず
  `pathToFileURL(undefined)` を呼ぶ問題を報告する。1 つの不正エントリでモジュール置換
  バッチ全体が pending（restart required）に落ちる。rc.4 時点で未修正、rc.5 は未確認。
- [discussion #13548](https://github.com/deepseek-ai/deepseek-harness/discussions/13548)
  では、HMR トランザクションが wedge すると
  `operation-error: HMR transactions cannot be nested` がプロセス生存中続き、
  アプリ再起動しか回復手段がないと報告されている。
- [discussion #14302](https://github.com/deepseek-ai/deepseek-harness/discussions/14302)
  は、パッケージ済み Desktop / Electron では起動後に `install_bundle` が
  `application: applied` を返してもクライアント module graph が再構築されず、
  サイドバー等が出ないと報告する（0.2.3-alpha.2、rc.5 での確認は未実施）。
- Plugins ページの **Add plugin** が再起動を回避できるかは未確認である。
  **Update** は再起動が必要だったという報告があり、CLI では
  `dsh plugin --profile <name> add -w <package>` の `-w` 回避策が提示されている。

サードパーティ製のホットリロードプラグインは次の2件が見つかった。

- [`dsh-hot-reload`](https://registry.npmjs.org/dsh-hot-reload)（2026-08-20、Stuart Hu）:
  アップグレード済みプラグインを再起動なしで差し替え、失敗時は旧版へロールバックする。
- [`@shirakawa-kotone/dsh-hot-reload`](https://registry.npmjs.org/@shirakawa-kotone%2Fdsh-hot-reload)
  （2026-11-18）: 変更したサービスを in-place で再読み込みし、`/reboot` や
  `reboot_dsh` ツールも提供する。

どちらも公式 DeepSeek 製ではなく、公式が追加導入を推奨した証拠はない。
採用するならメンテナンス性と実行中 DSH との互換性を個別に確認する必要がある。

## 同一セッション継続のための条件

R4 の反証を踏まえ、以下の条件が揃う場合に限り「再起動・新規セッションなし」と言える。

1. HMR が有効（`profileContext` があり、hmr 行が disabled でない）
2. `application: applied` で `nextStep` を伴わない
3. `restartReason` も `pending` も返っていない
4. agent preset を変更していない
5. Host release がページの boot release と同一
6. `package.json` のみの編集や Plugin Manager 外の install ではない
7. ツールは次の model step の admission を待つ
8. Web の場合、dev:web watcher が稼働し SSE が生存している

いずれかを満たさない場合は、再起動、ページリロード、または新規セッションを案内する。

## 推奨される次の一手

- プラグイン導入は `plugin_manager install_bundle` を使い、戻り値の `application` と
  `nextStep` を最初に確認する。ログやプロセス一覧から反映を推測しない。
- `applied` なら、同じセッションの次の turn で実際のツールを呼び出して確認する。
  公式ガイドも管理結果と実際の呼び出しの両方を検証するよう求めている。
- preset を触る予定があるなら、最初から再起動＋New Session の運用を前提にする。
- ソース監視が必要な場合のみ、profile patch で
  `- id: hmr / disabled: false / config: root: ["."]` を設定する。
  公式 README は起動前の設定を推奨しており、実行中の `root` 変更が即座に効くかは未確認。
- client プラグインを開発するなら、同じ checkout で `pnpm run dev:web` を起動し、
  ページをリロードせずに差し替わることを確認する。
- `npm install @deepseek-ai/dsh-hmr` はしない。標準構成に同梱済みで、
  `latest` タグは古い `0.1.6-alpha.2` を指す。
- サードパーティの hot-reload プラグインは、標準の HMR で要件を満たせない場合の
  最後の手段として扱い、採用前に互換性を検証する。
- link プラグインのソース変更が効かない場合は、HMR ログの
  `planning module replacement failed` を確認する。既知の `child.filename` 問題の
  可能性があり、回避策は再起動である。
- package の追加・削除・アップグレードは HMR キュー外である。
  「設定変更は即時、package 操作は再起動あり得る」と使い分ける。

## 未確認事項

- `application: applied` の実測は行っていない。プロファイルへの書き込みを伴うため、
  調査では実施しなかった。
- `moduleGraph()` の `child.filename` 問題は rc.4 時点の報告で、rc.5 で修正されたかは未確認。
- Desktop / Electron で `application: applied` でも再起動が必要という報告は
  0.2.3-alpha.2 のもので、rc.5 での再現は未確認。
- Plugins ページの **Add plugin** が再起動を回避できるかは未確認。
- サードパーティ製 hot-reload 2件の互換性とメンテナンス性は未検証。
- 公式 README が参照する `docs/subsystems/boot.md` は npm 版には同梱されていない。
  公式 GitHub の master で内容を確認した。
- packed worker loader の実装ソースは npm 版に同梱されておらず、README の記述に基づく
  間接証拠にとどまる。
- 調査時点で dev:web watcher が停止していたため、client コードの自動差し替えは未検証である。
- `--patch` overlay の変更が再起動なしで効く機能は `v0.2.3-alpha.1`（2026-11-22 公開）で
  追加された。実行中の `0.2.2-rc.5` には含まれないため、本報告の結論に適用していない。
