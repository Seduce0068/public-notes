---
type: Note
title: "Linux 464XLAT (clatd) のロケール・送信元乖離と AdGuard CLI 運用の落とし穴"
description: "IPv4 有線スタールを 464XLAT (clatd + tayga) で恒久迂回する際に踏んだ UFW 非英語ロケール判定バグ、shared モードの送信元固定問題、および AdGuard CLI v1.5.3 の pid-file 欠落・root helper 異常終了の対処知見を整理する。"
tags:
  - 464xlat
  - clatd
  - ufw
  - adguard-cli
  - linux
visibility: public
generated:
  by: "gemini"
  at: "2026-12-25T18:08:09+09:00"
status: "draft"
---

## 背景

- 家庭用 5G ルータの有線 LAN 側で、IPv4 TCP のみハンドシェイク直後に無応答タイムアウトする
  （IPv6・NAT64・Wi-Fi 経由 IPv4 は正常）事象に対し、OS 側の **464XLAT（`clatd` + `tayga`）** による恒久迂回を導入した。
- 導入・共存検証の過程で、Linux デスクトップ環境（日本語ロケール・UFW・一時 IPv6 アドレス）や
  `adguard-cli` と組み合わせた際に再現性の高い落とし穴が見つかったため、汎用知見として記録する。

## 得られた知見（事象 → 根本原因 → 回避策・判断）

### 1. `clatd` 2.1.0 + UFW が非英語ロケールで転送ルールを追加しない

- **事象**: `clatd` 起動後も `clat` 経由の IPv4 通信がすべてタイムアウトし、UFW に転送許可ルールが追加されない。
- **根本原因**: `clatd` 2.1.0 は `ufw status` の英語出力 `Status: active` を正規表現で判定して
  `ufw route allow` を追加する実装になっている。`ja_JP.UTF-8` 環境では `状態: アクティブ` が返るため判定に失敗し、
  `deny (routed)` でパケットがドロップされていた。
- **回避策・判断**: systemd drop-in（`/etc/systemd/system/clatd.service.d/10-locale.conf`）で
  `LC_ALL=C` と `LANG=C` を指定する。あわせて起動直後の IPv6 デフォルトルート未確立に備え
  `Restart=on-failure` / `RestartSec=15` を設定すると堅牢になる。

### 2. `clatd` の `shared` モードで一時 IPv6 アドレス再生成後に戻りが届かなくなる

- **事象**: 初回起動直後は正常でも、一時 IPv6 アドレスの再生成や接続再有効化のあとに IPv4 疎通が途切れる。
- **根本原因**: `clat-v6-addr=shared` モードの `clatd` は起動時点の
  `ip -6 route get <plat-prefix>` の送信元 IPv6 アドレスを固定利用する。
  ホスト側の送信元アドレスが変わると、CLAT 宛の戻りパケットが乖離する。
- **回避策・判断**: 動的プレフィックス追従ウォッチャーでは `/64` プレフィックス部分だけでなく
  **実際の送信元アドレス全体** を比較し、変化時に `clatd.service` を再起動する（例: systemd timer で 60 秒間隔）。

### 3. `clatd` の基本設定（既存 IPv4 接続が残る環境で迂回する場合）

- `plat-prefix=64:ff9b::/96` と `clat-v6-addr=shared` を指定し、`v4-conncheck-enable=no`
  （既存 IPv4 チェックによる即時終了を抑止）、`v4-defaultroute-enable=yes`、
  `v4-defaultroute-mtu=1260`（断片化防止）とする。
- 単体 `tayga.service` は無効化する（`clatd` が内部で起動管理する）。
- NetworkManager の有線プロファイルで `ipv4.never-default=yes` を設定すれば、
  LAN ルートを残したまま IPv4 デフォルトルートだけを `dev clat` へ逃がせる。

### 4. `adguard-cli` v1.5.3 の `status` 誤判定と root helper 異常終了

- **事象 A**: `adguard-cli.service` が `active (running)` なのに
  `adguard-cli status` が `proxy server is not running` を返す。
  - **根本原因**: ユニットの `ExecStart` が `--no-fork` のみで `--pid-file` を渡しておらず、
    status 判定が見る `adguard.pid` が生成されていなかった。
  - **回避策・判断**: `ExecStart` に `--pid-file <path>/adguard.pid` を明示追加し、
    デーモン自身に PID ファイルを生成させる。
- **事象 B**: `adguard_root_helper` がゾンビ化し、`Sequencer is not initialized` /
  `Failed to protect socket` が 30 秒ごとに発生して `AGCLI` チェーンが欠落する。
  - **根本原因**: root helper プロセス異常終了（直接トリガーは未特定）。
    watchdog 側が `AGCLI` 不在時にスキップする設計だと自動復旧しない。
  - **回避策・判断**: 発生時は `systemctl restart adguard-cli.service` で復旧する。
    なお v1.5.3 はフィルタ更新時の RSS 増加が上流
    （[AdGuardCLI issue #172](https://github.com/AdguardTeam/AdGuardCLI/issues/172)）でも報告されているため、
    メモリ使用量を定期的に監視する。

### 5. `cloudflared`（Cloudflare Tunnel）の stale connector（Error 1033）

- **事象**: `cloudflared.service` が `active (running)` で `/ready` が `readyConnections: 4` を返しても、
  Cloudflare エッジから Error 1033 が返ることがある。
- **根本原因**: 制御ストリームの滞留（停止時に `context deadline exceeded` でタイムアウト → `SIGKILL` される状態）。
- **回避策・判断**: 有線 IPv4 がスタールしていても IPv6 エッジ接続は生存している場合があるため、
  `systemctl --user restart cloudflared.service` でコネクタを張り直すだけで復旧するケースがある。

## 検証ポイント（共存確認チェックリスト）

- `ip -4 route` で `default dev clat mtu 1260` かつ LAN サブネットは物理 NIC に残っていること。
- `nft list table ip6 clatd` の双方向カウンタが増えていること。
- UFW の転送ルール（`<plat-prefix>` ↔ CLAT アドレス）が自動追加されていること。
- 透明プロキシ（`AGCLI` 等）と VPN（Tailscale 等）が `443 RETURN` / `100.64.0.0/10 RETURN` /
  `100.100.100.100/32 RETURN` で衝突せず、`curl -4`・LAN・Tunnel がすべて応答すること。
