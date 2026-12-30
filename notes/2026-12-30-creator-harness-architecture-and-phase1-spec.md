---
type: Note
title: "クリエイター向けマルチハーネス再構築と Phase 1 仕様（OKF 権利台帳・納品検品 CLI 設計）"
description: "開発者向けマルチハーネス構成をイラストレーター・クリエイター実務へ再設計する方針、Git 3 層ハイブリッド運用、AI 自作ツール安全ループ、および Phase 1 の OKF 最小スキーマと Rust 製納品検品 CLI 雛形設計を記録する。"
tags:
  - harness-architecture
  - creator-workflow
  - intellectual-property
  - okf
  - rust-cli
visibility: public
generated:
  by: "gemini-task"
  at: "2026-12-30T01:02:00+09:00"
status: "draft"
---

## 結論と基本方針

ソフトウェア開発向けに最適化したマルチハーネス構成をイラストレーター・クリエイター実務へ転用する場合、
核となる価値は「AI に作画させること」ではなく、**作画に集中できるよう契約・権利・来歴証明・納品検品・
資料検索を裏側で自動化するバックオフィスおよびガバナンス基盤**にある。

Agy（`gemini-4-neon-medium`）との設計相談を踏まえた最終方針は次の 4 点である。

1. **多ハーネス常時並列を削ぎ落とす**: 個人制作では「対話・ツール生成窓口 1 つ」＋
   「常駐自動化ランナー 1 つ（PC Hub）」へ簡素化し、認知負荷を下げる。
2. **Git は 3 層ハイブリッドで運用する**: テキストは通常 Git、マスターバイナリは Git LFS（単線＋タグ）、
   タイムラプス等の大容量は Git 外へ逃がし SHA-256 とポインタのみ記録する。
3. **AI 自作ツールは「原本不変＋ダミー検証＋ワンクリック昇格」で安全化する**: クリエイター自身が
   AI で小道具を作る前提で、`masters/` の不変性を決定論的に保護する。
4. **Phase 1 は最小 OKF 権利台帳＋Rust 製納品検品 CLI に絞る**: 繁忙期に手入力が止まらないよう、
   ハッシュ・来歴・検品結果は書き出しフックが自動追記する動線にする。

## 1. クリエイターにおける Git の 3 層ハイブリッド運用

バイナリだから Git 不要と切り捨てるのも、制作中の全自動保存を Git に入れるのも破綻する。
データの性質に応じて 3 層に分離する。

| 層 | 対象ファイル | 管理方式 | コミット粒度・運用ルール |
| :--- | :--- | :--- | :--- |
| **1. テキスト・メタ層** | 案件マニフェスト、OKF 権利台帳、修正合意ログ、ブラシ/パレット/書き出し設定、自作スクリプト、軽量プレビュー（WebP） | **通常 Git** | 随時（会話・設定変更・検品ごと） |
| **2. 成果物マスター層** | `.clip` / `.psd` / `.kra` / `.blend` / Live2D モデル、納品パッケージ | **Git LFS**（必要時 `git lfs lock`） | **マイルストーン単位のみ**（`v1-rough` / `v2-color` / `v3-final`）。バイナリの 3-way merge を避け単線＋タグを原則とする |
| **3. 大容量・一時層** | タイムラプス動画（`.mp4`）、巨大参考資料、連番キャッシュ | **Git 外（NAS / クラウド同期）** | Git 側には **SHA-256 ハッシュと保管先ポインタのみ** 記録 |

### 定着させるための運用原則

- **ビジュアル差分対応 GUI を表の操作面にする**: 画像スライダー比較・オニオンスキン比較ができる
  GUI（Fork / GitKraken / GitHub Desktop 等）を採用し、CLI 直打ちを日常作業に強制しない。
- **制作環境の dotfiles 化**: ブラシ・オートアクション・ショートカット・書き出しプリセット・自作ツールを
  Git 管理し、PC 移行や環境破損から即復旧できる状態を作る。
- **ペイントソフト内部プラグインは作らない**: 本体アップデート追従の保守コストが高いため、
  「特定フォルダへの書き出し検知 → プレビュー生成 → ハッシュ記録 → マイルストーンコミット」の
  **外部ラッパー**に留める。

## 2. AI による自分専用ツール・自動化自作の安全ループ

納品前検品、一括リサイズ・透かし・EXIF 剥離、フォルダ監視、案件フォルダ・請求下書き生成は、
クリエイター自身が AI で自作する費用対効果が最も高い。Vibe Coding による原本破損や誤送信を防ぐため、
次の 4 ステップを標準ループとする。

1. **原本不変（Copy-on-Write）の強制**: 自作ツールは必ず「入力（`masters/`）は読み取り専用、
   出力は別フォルダ（`dist/` / `work/`）へ新規書き出し」をテンプレート規約とし、原本上書き・削除ロジックを
   生成させない。
2. **ダミーフィクスチャによる自動検証**: テスト用ダミー画像群（RGB/CMYK、透過あり/なし、縦長/横長、
   日本語ファイル名、EXIF 付き）を常備し、AI にツール生成とテスト実行をセットで行わせる。
3. **脱ターミナルのワンクリック昇格**: テスト通過済みのツールだけをドラッグ＆ドロップ起動、
   右クリックメニュー、ショートカット、または簡易ローカル Web UI に包んで日常動線へ昇格させる。
4. **ツール自体の版管理とハーネス接続**: 自作ツール群を専用 Git リポジトリに置き、機能追加で壊れた際に
   即ロールバック可能にする。検証済みスクリプトのみ常駐監視ランナーへ登録し、対外操作は `gwscli` 等経由で
   人間承認（HITL）を必須化する。

## 3. 現状ハーネスからの取捨選択（削ぐもの vs 残すもの）

| 区分 | 対象コンポーネント | 判断理由 |
| :--- | :--- | :--- |
| **削ぎ落とす（過剰構成）** | 多ハーネス常時並列、マルチワークツリー、クロスハーネス PR 承認ループ、エージェント間 `claim` 管理 | 個人制作では認知負荷がメリットを上回る。窓口 1 つ＋常駐ランナー 1 つへ簡素化する |
| **削ぎ落とす（過剰構成）** | 厳格な 1 コミット 1 変更、ADR 強制、厳しい markdownlint、日常操作の CLI 依存 | 制作メモや記録が止まる。入力は雑でよく、Knowledge Compiler Vault が裏で構造化・索引化する |
| **残す（必須ガードレール）** | Lean 4 `policy-guard` による `masters/` 不変性保護 | AI 自作スクリプトや一括処理による原本上書き・誤削除・破壊的 Git 操作を決定論的に遮断する |
| **残す（必須ガードレール）** | `public-sync` + `policy-guard` の NDA / Embargo / EXIF 剥離ゲート | `visibility != public` または解禁日前の案件、ローカルパス・PC ユーザー名・個人情報の流出を遮断する |
| **残す（必須ガードレール）** | 対外アクションの HITL（人間承認）ゲート | メール送信・Drive 共有・SNS 投稿・請求送付は下書き・プレビュー生成まで自動、実行は必ず人間が押す |
| **残す（必須ガードレール）** | 決定論的納品検品 CLI ＋ 3-2-1 バックアップ | 解像度・DPI・色空間・透過・命名・破損は決定論スクリプトで判定し、Git/LFS とは別枠でオフサイト退避する |

## 4. Phase 1: OKF 最小実効スキーマとテンプレート

Phase 1 最大の失敗原因は「入力項目が多すぎて制作繁忙期に破綻すること」である。
手入力は契約初期登録のみとし、ハッシュや納品記録は書き出し・検品 CLI が自動追記する。

### 4.1 案件マニフェスト（`project.okf.yaml`）

```yaml
type: Project
project_id: "2026-001-client-a"
title: "Client A キービジュアル制作"
client: "Client A"
status: "wip" # inquiry | contracted | wip | delivered | published | archived
visibility: "nda_private" # public | portfolio_only | nda_private
embargo_until: "2027-03-01T00:00:00+09:00" # RFC 3339 または "tbd" (public-sync ゲート直結)
revision_limit: 2
revisions_used: 0
deliverables:
  - id: "kv-main"
    filename_pattern: "^clienta_kv_v[0-9]+\\.(psd|png)$"
    width_px: 3840
    height_px: 2160
    dpi: 350
    color_mode: "RGB" # RGB | CMYK | GRAY
    require_alpha: false
    max_size_mb: 200
    strip_metadata: true
    due_at: "2027-01-20T18:00:00+09:00"
generated:
  by: "creator-init"
  at: "2026-12-30T01:02:00+09:00"
```

### 4.2 権利台帳（`rights.okf.yaml`）

```yaml
type: RightsRecord
work_id: "work-2026-001"
project_id: "2026-001-client-a"
copyright_owner: "creator" # creator | client_transfer | joint
transfer_article_27_28: false # 著作権法第27条・第28条の譲渡有無
moral_rights_waiver: "limited" # none | limited | broad
moral_rights_note: "トリミングおよび軽微な色調補正のみ許容"
license_scope:
  exclusivity: "exclusive" # exclusive | non_exclusive
  media:
    - "web"
    - "print"
  territory: "worldwide"
  term: "perpetual"
  derivatives_allowed: false
  merchandising_allowed: false
credit_requirement:
  required: true
  name: "Creator Name"
portfolio_publish:
  allowed: true
  embargo_until: "2027-03-01T00:00:00+09:00"
  watermark_required: true
third_party_assets:
  - "font-source-han-sans"
  - "brush-pack-commercial-01"
generated:
  by: "creator-init"
  at: "2026-12-30T01:02:00+09:00"
```

### 4.3 第三者素材ホワイトリスト（`assets-whitelist.okf.yaml`）

自作部分だけ管理しても、商用不可フォントや改変不可 3D アセットが 1 点混ざると納品事故になる。
常用素材のライセンス出典をホワイトリスト化し、`rights.okf.yaml` の `third_party_assets` から参照する。

```yaml
type: AssetWhitelist
assets:
  - id: "font-source-han-sans"
    category: "font"
    name: "Source Han Sans"
    license: "SIL OFL 1.1"
    commercial_ok: true
    client_delivery_embed_ok: true
    credit_required: false
    source_url: "https://github.com/adobe-fonts/source-han-sans"
  - id: "brush-pack-commercial-01"
    category: "brush"
    name: "Sample Brush Pack"
    license: "Commercial Standard"
    commercial_ok: true
    client_delivery_embed_ok: true
    credit_required: false
    source_url: "https://example.invalid/brush-license"
```

### 4.4 制作来歴エビデンス（`provenance.json`・自動生成）

ローカルのファイル更新日時（`mtime`）は証拠力が弱いため、マイルストーン時点で CLI がハッシュを自動追記し、
Git コミット（可能なら署名＋プライベートリモートへ push）で改ざん耐性を確保する。

```json
{
  "schema_version": 1,
  "project_id": "2026-001-client-a",
  "work_id": "work-2026-001",
  "milestones": [
    {
      "tag": "v1-rough",
      "recorded_at": "2027-01-05T20:15:00+09:00",
      "master_file": "masters/kv_main_v1.clip",
      "master_sha256": "<64-hex>",
      "preview_file": "previews/kv_main_v1.webp",
      "preview_sha256": "<64-hex>",
      "external_timelapse_ref": "nas://archive/2026-001/v1_timelapse.mp4",
      "external_timelapse_sha256": "<64-hex>",
      "tools": ["openIllustration 0.x"]
    }
  ]
}
```

### 4.5 契約書チェック観点（Phase 1 自動フラグ対象）と実務の落とし穴

- **自動フラグ対象**:
  - 著作権譲渡（著作権法第 27 条・第 28 条の明記有無）と報酬水準の整合
  - 著作者人格権不行使が「無制限」になっていないか
  - 実績公開（SNS・ポートフォリオ掲載）の可否・解禁条件・クレジット表記
  - 修正回数上限・追加料金、検収期間（みなし検収の有無）、着手後キャンセル料
  - 支払サイト（フリーランス新法の 60 日基準等）
  - NDA 期間・競業避止の範囲、外部ツール利用に関する禁止・開示特約
- **実務上の落とし穴**:
  - 台帳と実ファイルの乖離（手動更新に頼らず書き出し CLI で自動追記する）
  - 第三者素材の権利汚染（未登録 ID を検品 CLI でエラーにする）
  - Embargo 違反（`visibility` と `embargo_until` を `public-sync` の必須判定条件にする）
  - Git/LFS とバックアップの混同（3-2-1 オフサイト退避を別枠で必須化する）

## 5. Phase 1: Rust 製納品検品 CLI（`creator-preflight`）雛形設計

既存環境の Rust 標準ポリシーおよび `openIllustration` 周辺との親和性を踏まえ、
単一バイナリで高速・決定論的に動作する納品検品・来歴記録 CLI の雛形を定義する。

### 5.1 設計原則

- **ゼロ破壊（Copy-on-Write）**: `masters/` は常に読み取り専用で開き、書き出し・EXIF 剥離・透かし生成は
  必ず `--out-dir`（`dist/` や `public/`）へ新規出力する。入力パスと出力パスが重複する場合は即エラー終了する。
- **決定論的合否と終了コード**:
  - `0`: 全チェック合格（PASS）
  - `1`: 検品不合格（解像度・DPI・色空間・命名・EXIF 残存・未登録素材・Embargo 未解禁など）
  - `2`: 設定・スキーマ・I/O エラー（マニフェスト破損、対象ファイル不在）
- **人間向け＋機械可読（`--json`）両対応**: 通常時は表/箇条書きの要点を出し、`--json` 指定時は
  `policy-guard` や外部ラッパーがそのまま判定できる構造化 JSON を標準出力へ返す。

### 5.2 サブコマンド体系

```text
creator-preflight
├── check <project.okf.yaml> --input <path> [--whitelist <yaml>] [--json]
│     納品仕様・命名・解像度・DPI・色空間・透過・容量・EXIF/XMP・第三者素材IDを検証
├── record-provenance <project.okf.yaml> --tag <v1-rough> --master <file> [--timelapse <file>]
│     SHA-256 とタイムスタンプを算出し provenance.json へ追記（原本は無変更）
├── verify-embargo <project.okf.yaml> [--now <rfc3339>] [--json]
│     visibility == public かつ now >= embargo_until を判定（public-sync ゲート用）
└── export-public <project.okf.yaml> --input <file> --out-dir <dir> [--max-px 2048] [--watermark <png>]
      verify-embargo 通過時のみ、リサイズ＋EXIF/XMP完全剥離＋透かし合成して別フォルダへ出力
```

### 5.3 決定的チェック項目一覧（`check`）

| 項目 | 検証方法 | 不合格条件の例 |
| :--- | :--- | :--- |
| ファイル存在・破損 | ヘッダ・デコード検証 | 0 バイト、破損 PNG/PSD/JPEG |
| 命名規約 | `filename_pattern` 正規表現一致 | 禁止文字、バージョン番号欠落、全角スペース |
| 解像度（px） | 画像ヘッダ読み取り | `width_px` / `height_px` 不一致 |
| 解像度（DPI） | PNG `pHYs` / JPEG JFIF・EXIF / PSD リソース読み取り | 印刷案件で 350 DPI 未満 |
| カラーモード | チャンネル構成・ICC プロファイル検査 | 印刷 CMYK 指定に対し RGB のまま |
| 透過・ゴミ検査 | アルファチャンネル有無・外周/孤立微細ピクセル検出 | 透過必須なのに不透明、消し忘れ孤立ドット検出 |
| ファイル容量 | バイト数比較 | `max_size_mb` 超過 |
| メタデータ衛生 | EXIF / XMP / PNG `tEXt`/`iTXt` スキャン | PC ユーザー名・ローカル絶対パス・GPS の残存 |
| 第三者素材検証 | `rights.okf.yaml` と `assets-whitelist.okf.yaml` 突合 | ホワイトリスト未登録 ID または `commercial_ok: false` |

### 5.4 クレート・モジュール構成案

```text
creator-preflight/
├── Cargo.toml
├── fixtures/                  # ダミー検証用（RGB/CMYK/透過/EXIF付き/日本語名）
└── src/
    ├── main.rs                # clap CLI エントリ・終了コード制御
    ├── schema.rs              # Project / RightsRecord / AssetWhitelist / Provenance 型定義
    ├── checks/
    │   ├── mod.rs             # CheckResult 集約・JSON/テキストフォーマッタ
    │   ├── image_spec.rs      # px / DPI / カラーモード / 透過・孤立ピクセル検査
    │   ├── metadata.rs        # EXIF / XMP / PNG テキストチャンクの個人情報・パス検知
    │   └── rights.rs          # ホワイトリスト突合・Embargo 日時判定
    ├── provenance.rs          # SHA-256 算出と provenance.json 追記
    └── export.rs              # Copy-on-Write リサイズ・メタデータ剥離・透かし合成
```

- **主要クレート候補**: `clap`（CLI）、`serde` / `serde_yaml` / `serde_json`（OKF・JSON）、
  `image` / `png`（画像デコード・リサイズ・透過検査）、`kamadak-exif`（EXIF 検査）、
  `sha2`（SHA-256）、`regex`（命名規約）、`time`（RFC 3339 厳密パース）。
- **テスト戦略**: `fixtures/` のダミー画像群＋正常/異常マニフェストに対し、
  `cargo test` で全チェック項目の PASS/FAIL と終了コード（`0`/`1`/`2`）、
  および「入力ファイルが 1 バイトも変更されないこと（SHA-256 不変）」を CI で自動検証する。

### 5.5 既存ガードレール（`policy-guard` / `public-sync`）との接続

- **`public-sync` 連携**: 公開同期前に `creator-preflight verify-embargo` を必須ステップとし、
  終了コード `0` 以外の案件ディレクトリは同期対象から物理的に除外する。
- **`policy-guard` 連携**: エージェントが `masters/` 配下へ書き込み・削除コマンドを発行した場合や、
  `creator-preflight check` 未通過のファイルを外部送信（メール添付・Drive 共有）しようとした場合に
  `deny` で遮断するルールを追加する。
