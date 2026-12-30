---
type: Note
title: "Thin Core・共通決定論ガード・2軸オーバーレイによる属性別ハーネス設計"
description: "既存15本のドメイン別ハーネス体系と0円スターター2案を接続し、決定論ガードの共通思想・配置分離・3層アーカイブ・X一次監査知見を整理する"
tags:
  - harness
  - architecture
  - free-starter
  - x-knowledge
  - dsh-handoff
generated:
  by: "gemini"
  at: "2026-12-09T23:25:00+09:00"
status: "draft"
---

## 概要

ハーネス設計 15 本の棚卸し統合（`2026-12-05-harness-docs-consolidation.md`） で整理された
「1 つの Core ＋ ドメイン別オーバーレイ ＋ 保証レベル 5 段」と、
PR #5（`2026-12-09-harness-review-and-free-starter.md`）で定義した完全 0 円構築 2 案（案 A: 一般人向け／案 B: 個人開発者向け）を
1 つのアーキテクチャとして接続し、2026-12-09 の X 投稿 10 領域一次監査で抽出した補強部品と 3 層アーカイブ設計を整理する。

## 基本思想: 決定論ガードの共通化と配置分離

「LLM の確率的な判断に頼らず、定型処理はスクリプト・自動化・単一バイナリ（Rust）へ落とし、
安全境界は静的検証・型・形式証明で縛る」という基本思想は、技術者向け・非エンジニア向け・教育機関向けを問わず全属性で共通とする。

一方で、**決定論コードをどこに配置・実行するか**は利用者の技術リテラシーに応じて分離する。

| 層 | 開発者向け（案 B / 現行ローカル構成） | 非エンジニア・教育機関・現場向け（案 A） |
| --- | --- | --- |
| 決定論ガードの配置 | 利用者ローカル（`policy-guard`、Rust CLI、CI） | 配布側・中間ゲート（CF Workers / Actions / 構造化フォーム） |
| 利用者から見えるUI | ターミナル、`dsh` / `agy` / `mise.toml` | ブラウザ完結、確認ボタン、コピー＆ペースト用テンプレ |
| データ制約 | 環境に応じてローカル閉域または Public | Public データ限定（PII・機密は自動フィルタまたは入力禁止） |

## 3 層構造（Thin Core ＋ 2 軸オーバーレイ）

現行の個人開発環境（Kubuntu / Rust / `dsh`）をそのまま全員の土台にすると非エンジニア適応が破綻するため、
環境依存を抜き出した **Thin Core** の上に 2 軸の差分を載せる。

1. **Thin Core（全属性共通の思想・安全規律）**
   - 事実・推測・未確認の分離、出典リンク必須、秘密情報・個人情報マスキング。
   - 保証レベル 5 段（参照 → 下書き → 承認後実行 → 事後監査 → 自律）と、送信・削除・金銭・不可逆操作の人間停止ゲート。
   - 分離職務（作成役と検証役を分ける／別セッション・別モデル監査）と、短コンテキスト引き継ぎ（[arXiv:2611.05306](https://arxiv.org/abs/2611.05306)）。
2. **差分①：実行環境アダプタ（技術レベル・OS 差分）**
   - **案 A（一般人・現場）**: Gemini 無料枠＋Gemini Notebook（1 冊 1 役割、Web UI 中心）＋Cloudflare Pages 静的配布＋非同期スプレッドシート運用。
   - **案 B（個人開発者）**: `mise.toml`＋公式 CLI 無料枠＋Tailscale 無料枠（特定ポート＋ACL 限定、
     外向き TCP のみ・初回 IP 承認・PC スリープ停止の制約前提）＋Gemini Task（Neon）別枠補完
     （Windows 環境のみ `install.ps1` 等を追加）。
3. **差分②：ドメインオーバーレイ（既存 15 本体系の職種・立場差分）**
   - 教育（年齢帯制限・誤削除防止）、医療・介護（閉域/匿名化・危機対応非委譲）、就活・SES（利益相反・偽装請負アラート）、クリエイター（権利確定禁止）等の禁止事項と承認境界だけを差し替える。

## 3 層スキルアーカイブ ＋ Neon 自律司書（Cold Catalog / 隔離大量配置）

数千件規模の外部スキルカタログを `skills/` へ直接・常時ロードする運用は全属性で禁止する。
一方で、**探索パス・公開 Git・バックアップの 3 つから完全隔離**し、Gemini Task（Neon）が
自律的に出し入れ＋自動検品を行う前提であれば、軽量索引（都度取得）でも隔離領域
（例: `~/.cache/skill-vault/`）への大量プリインストールでも安全に運用できる。

| 層 | 配置場所・形式 | 自律出し入れ・検品方針 |
| --- | --- | --- |
| **1. Active（Thin Core）** | `<private-repo-agents>/skills/` ＋ ローカル動的リンク枠（`.gitignore`） | 日常の `dsh` / `agy` が読む実行層 |
| **2. Warm Archive** | スキャン外の休眠アーカイブ | **人間レビュー不要**: Neon が直近タスクに応じて Active ⇄ Warm を全自動で出し入れ（可逆・事後ログのみ） |
| **3. Cold Catalog** | 隔離大量配置（探索・Git・バックアップ完全除外）または軽量メタデータ索引 | **純プロンプト系**は Neon が増分価値・ライセンス・通信なしを自動検品して自律昇格。**実行・通信系**のみ 3 行要約で 1 クリック承認＋`policy-guard` で実害遮断 |

- **Gemini Notebook の位置づけ（クラウド資料室）**: 編集・自動収集の正本（SSOT）は GitHub／ローカルに置き、
  重い外部仕様書・初見 OSS 全文・過去リンク集の四半期まとめは Gemini Notebook へミラーして、
  ローカル無消費での引用付き検索・音声解説・案 A 閲覧ポータルに活用する（1 Doc 50 万語上限のため四半期ローテ）。

## X 知見からの補強部品（2026-12-09 一次監査反映）

### 共通 Core・開発者向け（案 B）への反映候補

| 対象 | 出典 | 役割・取り込み方針（肥大化ゼロ原則） |
| --- | --- | --- |
| CLI バッチルール | [HeavenOSK Gist](https://gist.github.com/HeavenOSK/a398efb147a8fcc5efa07e74d6fbb254) | 独立した読取コマンドを 1 呼出に束ねるルールを `harness/agy/GEMINI.md` に 3 行追記 |
| Gemini Task 補完・`agy` 安定化 | [@29meat_ai](https://x.com/29meat_ai/status/2128851836249534940) / [Antigravity Terms](https://antigravity.google/terms/?hl=ja) | Gemini Task（Neon）へ最適化・横断レビューを逃がす。`GODEBUG=http2client=0` でプロキシ下の HTTP/2 `EOF` 回避、無改変 `agy` 外部呼出し許可・トークン抽出禁止の規約境界を明記 |
| 形式検証・運用規律 | [@cu30rry_](https://x.com/cu30rry_/status/2128461999642476678) / [freee Lean 4](https://developers.freee.co.jp/entry/lean-formal-verification-ai-agent-guardrails) / [muse-agent-operations-kit](https://github.com/Chisiki1/muse-agent-operations-kit) | `in sync`/`updated`/`bug`/`blocked` 4 状態、`#print axioms` 必須維持、4 フェーズ越境禁止（導出→準備→修正→最終チェック）、スキル昇格 3 条件・90 日退役、実害操作限定停止＋`provenance` write gate |
| 品質・衛生・定期監査 | [@cu30rry_](https://x.com/cu30rry_/status/2130630538746810829) / [@29meat_ai（6 タスク監査）](https://x.com/29meat_ai/status/2128492736340980121) | 根拠なき抽象レビュー禁止、状態ファイル上限、3 ステップ他 AI 監査、1-in 1-out 原則、夜間自己書き換え禁止、0 件取得とエラー 0 件の分離 |
| ローカル軽量基盤（選定・PoC 枠） | [duckdb](https://github.com/duckdb/duckdb) / [firecrawl/anydoc](https://github.com/firecrawl/anydoc) / [pdf-inspector](https://github.com/firecrawl/pdf-inspector) / [xerj](https://github.com/xerj-org/xerj) / [chrome-devtools-mcp](https://github.com/ChromeDevTools/chrome-devtools-mcp) | `duckdb` はローカル OLAP 標準、`anydoc`/`pdf-inspector`（MIT・純 Rust）は文書前処理候補、`xerj` は `ragcore` 比較 PoC（`--embed-mode proxy`・外部送信無効化前提）、`chrome-devtools` は CLI モード＋`--workspace` 制約のみオーバーレイ化 |

### 非エンジニア・教育・職域別（案 A / 既存 15 本）への補強部品

| 対象領域 | 出典 | 組み込む設計部品 |
| --- | --- | --- |
| 案 A 配布基盤 | [@sora_biz](https://x.com/sora_biz/status/2128448002880917857) | Cloudflare Workers Static Assets（無料無制限）＋ Registrar 原価運用 |
| 非同期運用・現場安全導線 | [@K_AI_Work](https://x.com/K_AI_Work/status/2128611130444747264) / [@kimuai08](https://x.com/kimuai08/status/2128489260777189551) / [@daifukujinji](https://x.com/daifukujinji/status/2128776339528597977) | スプレッドシート非同期ボード（`依頼`/`結果`/`確認OK`）、`入力/規定/出力` 3 フォルダ分離、3 行スモークテスト＋空白セル 1 つ、既定 `Paused`、変更前の「控え」作成、2 週未読タスクの自動停止 |
| Notebook 連携の使い分け | [@ai_jitan](https://x.com/ai_jitan/status/2129688872309395919) / [@ai_ai_ailover](https://x.com/ai_ai_ailover/status/2128436894300316056) | 案 A は Web UI での「1 冊 1 役割＋Drive 連携＋範囲外拒否テスト」（1 Doc 50 万語上限のため月次/四半期ローテ）。公式 MCP（`notebook.googleapis.com/mcp`）は Workspace 403・ADC 1 時間失効のため案 A 不向きとし、開発者側の裏側投入専用に限定 |
| 職域・共同編集保護 | [@sora_biz（Obsidian）](https://x.com/sora_biz/status/2125873365399593041) / [AWS Context](https://aws.amazon.com/data/context/) / [@addyosmani](https://x.com/addyosmani/status/2117512471930167377) | 読取専用＋追記専用受け口＋秘密情報フィルタ、単一 Curation ゲート（`ChangeSet`）＋陳腐化トレース、3 回反復で pre-hook 昇格、高リスク判断での認知的降伏防止 |

### 子ども育成・私生活（`education` / `family`）向けの補強部品

| 対象領域 | 出典 | 組み込む設計部品・安全前提 |
| --- | --- | --- |
| 子ども育成・学習 | [@asahi_ai_x（Notebook 8 選）](https://x.com/asahi_ai_x/status/2130225636052701304) / [appleworld（Zenn）](https://zenn.dev/appleworld/articles/how-to-study) / [@addyosmani](https://x.com/addyosmani/status/2117512471930167377) | 資料からの対話型学習サイト生成、3 ヶ月×3 テーマ交差学習・要約禁止コーネル式アクティブリコール、「先に自分で仮説を立てる」認知的降伏防止ルール、範囲外質問の拒否テスト |
| 私生活・日常自動化 | [@MakeAI_CEO（Maps）](https://x.com/MakeAI_CEO/status/2130307157786554590) / [@lucky_note_lab](https://x.com/lucky_note_lab/status/2130426869468316025) | 条件付き通知、Maps MCP（2 段階 Essentials→Pro・個人オンデマンド限定）、家計・献立・習慣・旅行の安全テンプレ化（外部 `SKILL.md` 直導入禁止、定期タスク登録時の即時 1 回テスト、位置・家計の実データは閉域／匿名化限定） |

## 次のアクション（Tier 1 実装対象）

- [x] `<private-repo-agents>`: `harness/agy/GEMINI.md` へ CLI バッチルール（3 行）と
  `references/` へ最小運用メモ（3 層アーカイブ・`GODEBUG=http2client=0`・定期タスク衛生等）を追記（PR #5）
- [x] `Seduce0068/policy-guard`: 形式検証同期の 4 状態・`#print axioms` 維持・4 フェーズ越境禁止を
  `README.md` へ追記（PR #2）
- [x] `Seduce0068/workflows`: `cargo-audit@0.23.0` のバージョン固定（PR #3）
- [ ] `Seduce0068/public-notes`: 本ノートマージ後、
  `2026-12-05-harness-docs-consolidation.md` との整合と `xerj` vs `ragcore` PoC 計画へ着手する
