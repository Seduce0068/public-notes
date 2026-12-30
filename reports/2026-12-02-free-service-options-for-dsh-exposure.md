---
type: Report
title: "DSH 公開を 0 円で行うための無料サービス調査"
description: "Tailscale なし・IPv4 のみのクライアントから DSH に到達するため、無料トンネル・無料サブドメイン・無料 VPS・無料 TLS を比較し、0 円で成立する構成と隠れコストを整理した調査報告"
tags:
  - dsh
  - free-tier
  - tunnel
  - passkey
  - network-design
generated:
  by: "deepseek-harness (swarm-research / swarm-unlimited)"
  at: "2026-12-02T02:10:00+09:00"
status: draft
---

## 概要

「ドメインを買わずに 0 円で DSH を公開する」を、到達手段・名前・TLS・運用の 4 層で調べた。
0 円で成立する構成は 3 系統＋条件付き 1 系統である。

1. **A: pp.ua（無料サブドメイン）+ Cloudflare Tunnel** — 脱却目的の本命。
   年 1 回の SMS/Telegram 再激活だけが運用コスト。Cloudflare の無料枠で Tunnel・TLS・WebSocket が動く。
2. **B: Tailscale Funnel** — 今日から使える最短解。**ホスト名が変わらないのでパスキー再登録が不要**。
   ただし Tailscale 依存は残るため「脱却」ではない。
3. **C: zrok の予約名** — ドメインも Cloudflare アカウントも不要。
   初回 interstitial と 5 GB/日が制約。WebSocket は通る。
4. **D: Oracle Cloud Always Free + frp/rathole** — 条件付き。
   アイドル回収・容量不足（OOHC）・運用負荷の 3 点が重く、常用には勧めにくい。

落選は ngrok（1 GB/月）、CloudPub（ロシア国内）、eu.org（調達期間が読めない）、
DigitalPlat（規約が認証用途を明示的に警告）、pinggy / localhost.run / serveo / bore /
Cloudflare Quick Tunnel（恒久ホスト名なし）である。

0 円には**隠れコスト**がある。Cloudflare Zero Trust の組織作成に支払い情報、
pp.ua にカード紐付けと年次 SMS、WHOIS の常時公開、SLA なし、100 MB のボディ上限、
Universal SSL の ECDSA 限定などで、いずれも「無料だが無条件ではない」。

## 1. 判定基準

前提は前回の実測どおり。

- クライアント（Android）は **IPv4 のみ**。入口に IPv4 到達性が必須。
- パスキーの RP ID は **ドメイン名が必須**で、IP アドレスは使えない。ポートは含まれない。
  よって「恒久的に同じホスト名」が最も重要な要件になる。
- DSH の主経路は WebSocket で、サーバは既定 2 秒間隔で ping を送る。
- 利用者は単一。

したがって評価軸は「恒久ホスト名」「IPv4 到達性」「WebSocket」「費用」「運用負荷」「停止リスク」の 6 つ。

## 2. 比較

| 案 | 月額 | 恒久名 | パスキー | WS | 主な制約 | 運用負荷 |
| --- | --- | --- | --- | --- | --- | --- |
| A pp.ua + CF Tunnel | 0 円 | 自分のドメイン | 再登録 1 回 | ○ | 年次更新、100 MB、ECDSA | 低 |
| B Tailscale Funnel | 0 円 | `<tailnet>` | **再登録不要** | ○ | 3 ポート、beta、帯域非公開 | 低 |
| C zrok 予約名 | 0 円 | `*.share.zrok.io` | 再登録 1 回 | ○ | 5 GB/日、interstitial | 低 |
| D Oracle + frp | 0 円 | 自分のドメイン | 再登録 1 回 | ○ | アイドル回収、OOHC | 高 |
| E ngrok Free | 0 円 | `*.ngrok-free.app` | 再登録 1 回 | ○ | 1 GB/月、interstitial | 不可 |
| F CloudPub | 0 円 | `*.cloudpub.ru` | 要確認 | 未確認 | ロシア国内 | 中 |
| G eu.org + CF Tunnel | 0 円 | 自分のドメイン | 再登録 1 回 | ○ | 審査待ちが読めない | 中 |
| H DigitalPlat + CF | 0 円 | 自分のドメイン | 再登録 1 回 | ○ | 規約が認証用途を警告 | 中 |

「脱却度」で見ると A / C / D / G / H が完全、B は Tailscale 依存が残る。

## 3. 各案の詳細

### A. pp.ua + Cloudflare Tunnel（脱却の本命）

#### 手順の要点

1. nic.ua でアカウント作成（メール確認 + カード紐付け）。
   カード紐付けは .PP.UA レジストリの要件ではなく **NIC.UA 固有の本人確認条件**で、
   1 UAH 程度のオーソリ後に取消される（請求なし）。
2. `.PP.UA` を注文（無料、同一電話で 30 日 3 件まで）。
3. 激活コードを SMS（1 回のみ送信）または Telegram `@ppuabot` で取得し、
   `https://apu.drs.ua/` に入力する。**新規登録で 5 日以内に激活しないとドメインは削除**され、
   更新・名義変更などの申請では却下される。
4. nic.ua で NS を Cloudflare の 2 ホストへ変更（反映 4〜72 時間）。
5. Cloudflare にゾーン追加。Pending のまま **28 日で自動削除**されるので、NS 反映を確認する。
6. `cloudflared tunnel create` → `route dns` → ingress を 127.0.0.1:`<port>` / `<port>` へ。

#### ホスト名の設計

- `example.pp.ua` が apex。`id.example.pp.ua` と `app.example.pp.ua` は 1 階層下で
  Universal SSL の対象に入る。2 階層下（`a.id.example.pp.ua`）は証明書が付かない。
  この階層制限は Free 固有ではなく「Universal SSL のみに依存する full setup ゾーン」の制限で、
  有料プランでも ACM / Total TLS を使わなければ同じ。
- RP ID は `id.example.pp.ua`（Pocket ID の APP_URL と一致）。
  **後から変えると全パスキー再登録**なので、最初に最終形を決める。
- Cloudflare の Free は Universal SSL が **ECDSA のみ**（RSA は Pro 以上）。
  極端に古い端末は TLS で失敗し得る。

#### 制約と運用

- リクエストボディ 100 MB（Free）。100 MB 超の添付は通らない。
- ストリームは Proxy Read Timeout 125 秒。SSE を使う画面は 125 秒未満の keepalive が要る。
  DSH の主経路は WebSocket で 2 秒 ping があるため実害は小さい。
- 年次更新は期限前 4 か月（nic.ua の英語ページは 60 日前と表記が割れる）から可能。
  更新時も電話激活が必要で、**自動更新できない**。期限後 28 日は優先更新、50 日で削除。
- WHOIS は常時公開で、隐私保護は提供されない。
- 規約 5.1.3 は「リダイレクト」「パーキング」「直接広告」等を禁止するが、
  自サービスを同一ホストでリバースプロキシする構成を名指しで禁じてはいない。
  ただし 5.1.6 の管理者裁量で停止され得る（可用性保証なし）。

**評価**: 機能面は有料ドメイン案とほぼ同等。弱点は「年 1 回の手動更新」と
「電話番号・Telegram アカウントの維持」という運用の単一障害点。

### B. Tailscale Funnel（今日から使える最短解）

#### 手順の要点

1. 管理コンソールの Access controls に `nodeAttrs` の `funnel` を追加（CLI でも自動追加可）。
2. `tailscale funnel --bg --https=443 http://127.0.0.1:<port>` のようにポートを公開する。
3. 既存の HTTPS 証明書（`CertDomains` に自 FQDN が入っている）をそのまま使う。

#### ポートの再編が必須

Funnel は 443 / 8443 / 10000 の 3 つしか使えない。現状は 443・`<port>`・`<port>`・`<port>` の 4 面あり、
すべてを Funnel にはできない。最小変更は次のとおり。

| 用途 | 現在 | Funnel 後 |
| --- | --- | --- |
| web ゲート | 443 | 443（維持） |
| Pocket ID | `<port>` | `<port>`（維持。APP_URL も不変） |
| agentrouter | `<port>` | **10000** |
| opencode | `<port>` | 443 のパスに統合するか廃止 |

#### パスキーへの影響

- ホスト名は変わらないため、**RP ID は不変でパスキー再登録は不要**。
- `<port>` → 10000 の変更で変わるのは origin（ポート）だけ。DSH の `--trusted-host` /
  `--public-url` と、Caddy の Host 検査・oauth2-proxy の whitelist を更新する。
- 同じポートを Serve（tailnet 限定）と Funnel（公開）で同時に使えない。
  Funnel 化したポートは tailnet からも公開 URL として見える。

#### 制約とリスク

- beta。技術サポート義務なし、service warranties の対象外、breaking change があり得る。
- 帯域は「非設定の制限」とだけ書かれ数値は非公開。実測報告は 0.3〜10 Mbps とばらつく。
  DSH の制御メッセージ程度なら足りるが、大容量転送には向かない。
- Funnel の DNS は A を 3 件持つため IPv4 のみのクライアントから到達できる。
  ただし A だけ断続的に NXDOMAIN になる不具合が open（負のキャッシュ 300 秒）。
- 公開 DNS の反映は「最大 10 分」が目安。2026-10 の障害では約 30 分かかった例がある。
- `tailscale serve` 層の WebSocket 切断（code 1001、10〜40 秒）の不具合報告が open。
  1.104.7 で再現するかは未確認。
- Funnel 経由のリクエストは tailnet identity を持たないため、認証はアプリ側で必須。
  識別ヘッダの代わりに `Tailscale-Funnel-Request: ?1` という非識別マーカーだけが付く。
  Pocket ID には `TRUST_PROXY` の設定が要る。

**評価**: 0 円・即日・パスキー無傷という点で唯一無二。ただし「Tailscale 脱却」にはならない。
移行途中の併用や、脱却後の緊急フォールバックとして残す価値がある。

### C. zrok の予約名（ドメインも Cloudflare も不要）

#### 手順の要点

1. myzrok.io で無料サインアップ（クレカ不要）→ `zrok2 enable`。
2. `zrok2 create name -n public dsh` で予約名を取り、`zrok2 share public 127.0.0.1:<local-port> -n public:<name>`。
3. URL は `https://<reserved-name>.share.zrok.io`。TLS は zrok 側が自動発行する。

#### 制約

- 初回アクセスで interstitial（HTTP 200 の HTML）が出る。OIDC の 302 より先に割り込むため、
  **トップレベル遷移で 1 回クリックしてから**ログインを始める必要がある。
  発動条件は「frontend で有効」「share 設定が有効」「UA が Mozilla 系」の 3 つで、OPTIONS は対象外。
  cookie は 7 日、`skip_zrok_interstitial` ヘッダ（任意値）でも回避できる。
- 5 GB/日（rolling 24 時間）。超過すると実行中の share が無効化され、
  窓から古い通信が抜けるまで新規作成できない。
- IP 単位 2,000 req/300 秒、share 単位 7,500 req/300 秒。
- public share は **Host ヘッダが共有名と完全一致**しないと通らない。一致しない場合は
  ヘルスチェック応答か 404 が返り、共有コンテンツには到達しない。ブラウザの
  `new WebSocket('wss://dsh.share.zrok.io')` は条件を満たす。
- `share.zrok.io` は Public Suffix List 非収載。RP ID を `share.zrok.io` にすると
  他テナントと名前空間を共有するため、**ホスト完全一致の `dsh.share.zrok.io`** を RP ID にする。

**評価**: Cloudflare アカウントもドメインも作らずに恒久名が得られる唯一の実用解。
interstitial と 5 GB/日を許容できるなら有力。

### D. Oracle Cloud Always Free + frp / rathole（条件付き）

- A1 は 2026-07 に **2 OCPU / 12 GB** へ半減（1,500 OCPU 時間 / 9,000 GB 時間）。
  24/7 稼働で 1,460 OCPU 時間なので枠内。
- 東京・大阪は可用性ドメインが 1 つで、公式の OOHC 回避策「別 AD で作る」が使えない。
  2026-10 には東京で数日作成できない報告、2026-11 には保守停止後の起動失敗報告がある。
- アイドル回収は「CPU p95 < 20% かつ ネットワーク < 20% かつ（A1 は）メモリ < 20% が 7 日」。
  frps + Caddy の待受だけではネットワーク条件が常に成立するため、
  **メモリを 2.4 GB 超で常駐させる**か CPU を回す必要がある。
- PAYG に上げても Always Free 枠は維持され課金されない（枠内）。ただし 2 OCPU 上限が
  PAYG でも適用されるかは未決着。
- frp は HTTP 型でも WebSocket を透過し、制御接続は TLS 既定。rathole は L4 専用で
  TLS 終端を Caddy に強制できる。単一 WebSocket なら実差は小さい。

**評価**: 0 円で最も自由度が高いが、無料枠の都合で止まるリスクと運用負荷が大きい。
「止まっても困らない検証環境」なら可、常用の主経路には勧めない。

## 4. 落選理由

| 候補 | 判定 | 理由 |
| --- | --- | --- |
| ngrok Free | 不可 | 1 GB/月・20,000 req/月。GUI 常用には不足 |
| CloudPub | 保留 | 恒久名と 250 GB/月は魅力だがロシア国内基盤。認証情報を置く先として不適 |
| eu.org | 保留 | 無料・NS 委譲可だが人手審査で数日〜数か月。調達期間が計画できない |
| DigitalPlat (us.kg 等) | 非推奨 | 規約が「認証・アカウント復旧の唯一の手段にするな」と明記 |
| pinggy | 不可 | 無料は 60 分で切断、URL が毎回変わる |
| localhost.run | 不可 | 無料は一時ドメイン。安定名は $9/月 |
| serveo | 不可 | サブドメインは決定的だが保証なし。interstitial あり |
| bore | 不可 | TCP ポートのみで HTTPS もホスト名も提供しない |
| Cloudflare Quick Tunnel | 不可 | ホスト名が毎回変わる。SSE 非対応 |
| dynu / afraid.org / cloudns | 不可 | NS 委譲不可または PSL 非収載で Cloudflare ゾーンにできない |

## 5. 0 円の隠れコスト

1. **支払い情報の登録**。Cloudflare Zero Trust は Free でも組織作成時にカード等の入力が要る（請求なし）。
   pp.ua も注文時にカード紐付けが必要（1 UAH のオーソリ後に取消）。
2. **年次更新の手作業**。pp.ua は更新時に電話激活が必要で自動化できない。
   電話番号や Telegram アカウントを失うと更新できず、ドメイン失効＝パスキー全損になる。
3. **WHOIS の公開**。pp.ua は隐私保護なし。氏名・住所・電話が公開される。
4. **無料枠の機能制限**。100 MB のボディ上限、125 秒の Proxy Read Timeout、
   Universal SSL の ECDSA のみ、WAF は Free Managed Ruleset のみ、レート制限は 1 ルール。
5. **SLA とサポートがない**。Funnel は beta、zrok は SLA なし、Cloudflare Free は
   コミュニティフォーラムのみ。止まったときに「待つ」以外の手段がない。
6. **恒久性の保証がない**。無料サブドメインは規約上いつでも停止され得る。
   失効したホスト名を第三者が取得すると、同じ RP ID を名乗れる（パスキーはドメイン支配に無力）。

## 6. 推奨

```text
目的で選ぶ
  |
  +-- まず今日、確実に外から使いたい
  |      -> B: Funnel（パスキー再登録なし・10 分で完了）
  |
  +-- Tailscale を完全に外したい（0 円）
  |      +-- 年 1 回の更新と WHOIS 公開を許容できる -> A: pp.ua + Cloudflare Tunnel
  |      +-- Cloudflare アカウントも作りたくない     -> C: zrok 予約名
  |
  +-- 自分で完全に制御したい（運用を厭わない）      -> D: Oracle + frp
```

第一推奨は **A**。有料ドメイン案（前レポートの案 B）と機能差がほとんどなく、
費用だけを 0 円にできる。次点は **C**（Cloudflare アカウントを作らない場合）。
**B は「脱却」ではないが、移行中の併用と障害時のフォールバックとして残す価値が高い。**

移行順序は前レポートの §6 をそのまま使える。ホスト名だけを A または C のものに置き換え、
Pocket ID の `APP_URL` とパスキー再登録を 1 回行えばよい。

## 7. 未確認

1. pp.ua の NS 変更に激活コードが必要か（規約 4.2 はドメインデータ変更に確認を要求）。
2. 日本の電話番号への SMS 到達性（公式保証なし。Telegram 併用が安全）。
3. pp.ua の DNSSEC/DS 対応と Cloudflare DNSSEC の可否。
4. Cloudflare ゾーンが Active になる実時間（nic.ua の NS 反映 4〜72 時間に支配される）。
5. Funnel の帯域上限の実値と idle timeout の有無。
6. Funnel 経由の WebSocket が 1.104.7 で安定するか（issue #18827 が open）。
7. zrok の予約名の実上限（pricing は 50 share backends、旧回答は 2 件）。
8. zrok の interstitial cookie の SameSite 属性（実装に余分な引用符があるとの指摘）。
9. Oracle のアイドル回収の執行頻度と、PAYG での A1 枠（2 か 4 OCPU か）。
10. CloudPub の WebSocket 対応と予約名の任意性。

## 8. 出典

- Cloudflare Tunnel（無料枠・上限）: <https://developers.cloudflare.com/cloudflare-one/account-limits/>
- Cloudflare Tunnel の公開ホスト名とゾーン要件:
  <https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/routing-to-tunnel/>
- Cloudflare のボディ上限（Free 100 MB）:
  <https://developers.cloudflare.com/support/troubleshooting/http-status-codes/4xx-client-error/error-413/>
- Cloudflare の接続タイムアウト（125 秒）:
  <https://developers.cloudflare.com/fundamentals/reference/connection-limits/>
- Universal SSL の制限（1 階層・ECDSA）:
  <https://developers.cloudflare.com/ssl/edge-certificates/universal-ssl/limitations/>
- Zero Trust Free（50 ユーザー・支払い情報の入力）:
  <https://developers.cloudflare.com/cloudflare-one/setup/>
- pp.ua の登録条件と更新: <https://nic.ua/en/domains/.pp.ua>
- pp.ua のポリシー: <https://pp.ua/en/policy.html>
- pp.ua の激活手順: <https://nic.ua/en/knowledge-base/how-to-activate-pp-ua-domain>
- Tailscale Funnel の制約: <https://tailscale.com/docs/features/tailscale-funnel>
- Tailscale の nodeAttrs（funnel）:
  <https://tailscale.com/docs/reference/syntax/policy-file#nodeattrs>
- Tailscale の release stages（beta の扱い）:
  <https://tailscale.com/docs/reference/tailscale-release-stages>
- zrok の料金と制限: <https://zrok.io/pricing/>、
  <https://netfoundry.io/docs/zrok/myzrok/service-limits>
- zrok の予約名: <https://netfoundry.io/docs/zrok/how-tos/shares/manage-reserved-names>
- zrok の interstitial:
  <https://netfoundry.io/docs/zrok/self-hosting/frontends/interstitial-page>
- Oracle Always Free の現行枠:
  <https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm>
- Oracle の OOHC 対処: <https://docs.oracle.com/en-us/iaas/Content/Compute/Tasks/troubleshooting-out-of-host-capacity.htm>
- frp: <https://gofrp.org/en/docs/overview/>
- rathole: <https://github.com/rathole-org/rathole>
- Let's Encrypt のレート制限: <https://letsencrypt.org/docs/rate-limits/>
- Public Suffix List: <https://publicsuffix.org/list/public_suffix_list.dat>

## 付録: 調査方法

- R1: 6 観点（無料トンネル / 無料サブドメイン / 無料 VPS / Cloudflare 無料枠 / 無料 TLS / 無料 VPN）。
- R2: 4 観点（pp.ua + Cloudflare Tunnel / zrok / Funnel / Oracle + frp）で実運用レベルまで深掘り。
- R4: 2 系統（pp.ua + Cloudflare / Funnel + zrok）で敵対的に一次情報を再確認。
- 子は読み取り専用。ローカル事実（待受ポート・Funnel 未有効・証明書ドメイン）は親が `tailscale` と `ss` で確認した。
