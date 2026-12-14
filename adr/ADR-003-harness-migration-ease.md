---
type: ADR
title: "ハーネス移行容易化の共通正本・アダプタ構成 (ADR-003)"
description: "7 ハーネス間の設定移行を、共通正本とハーネス別上書き、3 分離設定、既存ツール委譲で実現する設計決定"
tags:
  - adr
  - harness-migration
  - dsh
  - opencode
generated:
  by: dsh-agent
  at: "2026-11-30T04:25:00+09:00"
status: draft
---

## ADR-003: ハーネス移行容易化の共通正本・アダプタ構成

### 状態

提案（Draft）。2026-11-30 に設計を確定し、承認待ちとする。

### 背景

- 移行対象は antigravity / deepai / zcode / opencode / dsh / qoder / cursor の 7 つ。
- 各ハーネスは指示・スキル・MCP・モデル・権限・エージェント/コマンド・プラグインの
  7 サーフェスを異なる形式で保持し、単純コピーでは意味が落ちる。
- ローカル検出では zcode / qoder は未検出、deepai は独立ハーネスではなく
  opencode の推論バックエンドであることが分かった。
- 詳細な調査結果は
  [Harness 移行容易化 R2 設計提案](../reports/2026-11-30-harness-migration-ease-r2-design.md)
  に記録済みである。
- 配布リポジトリ `dsh-config-export` は履歴ごとサニタイズ済みで、
  author は匿名化、Betterleaks は hit zero を維持している。

### 決定

1. 共通正本は `<home>/.agents` に置き、ハーネス固有差分は
   `<home>/.agents/harness/<name>/` に閉じ込める。
2. 現状 `harness/opencode/` のみが実在し、`harness/dsh/` は無い。
   DSH 側は `agents-sync.rs --emit-dsh` が
   `generated/dsh/agent-presets.patch.yml` を出力する構成を前提とする。
3. 設定は deployer 固定値＝patch、ユーザー UI 値＝`settings.yaml`、
   認証＝環境変数または権限 `0600` の `.credentials.yaml` の 3 分離とする。
4. 設定合成は full-line replacement とし、deep merge を採用しない。
   生成領域と手書き領域の境界を保持するためである。
5. 破壊的変更・外部送信・秘密情報を伴う操作は dry-run を既定とし、
   `--apply` 明示時にのみ実行する。
6. 変換分類は「直接変換可／変換必要／生成物／非互換／未確認」の 5 種類とし、
   未確認は変換対象に含めず推測で埋めない。
7. backup / restore / export / import / migrate / sync / secret-scan / encryption は
   `dsh-config-manager` に委譲し、自作は薄い adapter に限定する。
   委譲範囲はファイル系分区と antigravity の MCP 定義に限る。
8. 移行ゲートは `dsh --dump-config` / `--dump-config-schema` /
   `--dump-default-config`、`agents-sync.rs --check`、`mcp-sync.rs --check`、
   `betterleaks git`、`npm ls -g`、`zod@4.6.6` の hoist 確認とする。
9. サービス再起動は即時行わず `systemd-run --user --on-active=120s` で予約し、
   ロールバックは退避ディレクトリ全体の復元のみとする。
10. 上流 `SessionListRequest.cursor` と `follow` の `throughSeq` は
    0.2.3-alpha.3 に実装済みのため、上流 PR は行わない。

### 理由

- 共通正本を 1 か所に集約すると、移行作業は「共通正本を整備し、固有上書きだけを
  差し替える」作業に縮小できる。
- deep merge は行の出自を失い、生成物と手書きの境界を崩すため採用しない。
- `dsh-config-manager` は MIT で backup / import / SecretScanner / 暗号化を実装済みで、
  車輪の再開発を避けられる。CLI は 9 動詞のみで `export` / `migrate` / `sync` は
  GUI またはツール層の機能である点を考慮する。
- 5 分類により、未確認ハーネスを誤って変換対象に含めるリスクを排除できる。
- 未知 cursor はエラーではなく `full:true` へフォールバックする既存設計を壊すと、
  旧クライアントのセッション一覧が欠落するため、上流変更は不要と判断した。

### 代替案

- **全設定を各ハーネスへ直接コピー**: 意味が落ち、差分追跡も不能になるため却下。
- **自前の完全な generator を新規実装**: `dsh-config-manager` と重複し、
  秘密情報の扱いを再設計する必要があるため却下。
- **設定の deep merge 自動化**: 生成領域が上書きされ、同期スクリプトの
  `--check` が成立しなくなるため却下。
- **上流へ cursor を追加する PR**: 実装済みであることが判明したため却下。

### 結果

- 移行容易化レポート、配布リポジトリのドキュメントと検証スクリプトを更新し、
  両リポジトリへ push 済み。
- 残る承認要作業は `~/.agents/bin/check.sh` への 3 ゲート適用と、
  共有正本の未 push コミット反映の 2 件のみ。
- 既知の限界: 設定群の GUI export は未実施、zcode / qoder は一次情報のみで
  ローカル未検証、先描画ハックの実行時挙動は仮説のまま。

### 参照

- [Harness 移行容易化 R2 設計提案](../reports/2026-11-30-harness-migration-ease-r2-design.md)
- [DSH / OpenCode プラグイン導入調査](../reports/2026-11-27-dsh-opencode-plugin-survey.md)
