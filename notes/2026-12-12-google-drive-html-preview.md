---
type: Note
title: "Google Drive HTML ネイティブプレビュー監査とエージェント自動出力設計"
description: "2026年12月10日発表のGoogle Drive HTMLプレビューおよびGoogle Sites連携の一次情報監査、実測結果、単一HTML自動プッシュ設計を整理する"
tags:
  - google-drive
  - html-preview
  - google-sites
  - ai-agent
  - hub-collect
resource: "https://workspaceupdates.googleblog.com/2026/12/preview-html-files-natively-in-google-drive.html"
generated:
  by: "gemini"
  at: "2026-12-12T18:01:28+09:00"
status: "draft"
---

## 結論

2026年12月10日に発表された Google Drive の「HTML ファイル（`.html`）ネイティブプレビュー」および
同日発表の「Google Sites 下書き連携」は、AI エージェントが生成する単一 HTML 成果物（日次レポート・
監査ダッシュボード・プロトタイプ）の閲覧・共有・コメント基盤として実用的である。

一方で、以下の 3 点を前提とした設計と運用ガードが必要である。

- **単一ファイル完結制約**: CSS・JS・画像はすべて 1 つの `.html` 内にインライン化する必要があり、
  相対パスおよび外部ホスト資源（CDN・外部フォント・外部 API）は読み込まれない。
- **機密データ露出リスク**: Drive 閲覧権限を持つ利用者は HTML ソース内の埋め込みデータを全量参照できるため、
  Unified PC Hub の Tier 2（個人情報・認証情報・生ログ等）は出力対象から除外し、`betterleaks` を必須化する。
- **段階展開と API 変換罠**: 2026-12-12 時点の個人アカウント実測ではまだ生コード表示（ロールアウト未到達）であり、
  また Drive ツール経由のアップロード時は自動 Google Docs 変換を回避する MIME 指定が必要であることを確認した。

## 一次情報の監査結果（事実）

### 発端の X 投稿

- **投稿**: `https://x.com/tokumin/status/2131647471160061964`（2026-12-12T16:08:55+09:00）
- **投稿者**: Simon（`@tokumin` / Products @GoogleLabs）、David Wurtz（`@davidwurtz` / Google Drive Lead）を引用
- **要旨**: Drive 連携済みのエージェントが HTML をプッシュするだけで、既存のアクセス制御・グループ公開制御を
  活かした成果物ホスティング環境として閲覧・共有・コメントできる点を評価している。

### Google Workspace Updates 公式仕様

| 項目 | Drive HTML ネイティブプレビュー | Google Sites 連携編集 |
| --- | --- | --- |
| 発表日 | 2026-12-10 | 2026-12-10 |
| 機能概要 | Web 版 Drive プレビューアで `.html` を描画・操作可能に表示 | Drive の `.html` を非公開の Google Sites 下書きへ 1 クリック変換（元ファイルは不変） |
| 隔離・制約 | セキュアな隔離プレビューで実行。外部資源・相対パスは非読込 | 既存の組織の Google Sites / Drive ポリシーを継承 |
| 管理設定 | 管理者設定・ユーザー設定ともに **なし**（無効化不可） | 新規の管理設定なし（Google Sites 作成・編集権限に従う） |
| 展開時期 | 2026-12-08 から段階展開（最大 15 日） | 2026-12-10 から段階展開（最大 15 日） |
| 対象 | 全 Google Workspace プラン + 個人 Google アカウント | 全 Workspace + Workspace Individual + 個人アカウント |

## 2026-12-12 実機疎通テストの結果（事実）

単一ファイル完結の診断用 HTML（`drive-html-preview-probe-20261212.html`、インライン CSS/JS/SVG/Canvas 2D、
外部資源なし、PII なし）を作成し、Google Drive へのアップロードおよびブラウザ閲覧を検証した。

1. **Drive アップロード時の自動変換挙動（API 罠）**
   - `drive:create_file` で `mime_type: "text/html"` を指定すると、`file://` 経由でも Google Docs
     （`application/vnd.google-apps.document`）へ自動変換され、タイトルの `.html` 拡張子が除去された。
   - `mime_type: "application/octet-stream"` + `.html` 拡張子付きタイトルでアップロードしたところ、
     自動変換を回避しつつ Google Drive 側で `text/html`（`fileExtension: "html"`）として正常保存できた。
2. **個人アカウントのロールアウト状況**
   - Web 版 Google Drive プレビューアで開いた結果、従来の生コード表示のままであり、右上ボタンも
     「Google ドキュメントで開く」であった。
   - 2026-12-12 時点ではまだロールアウト未到達であり、最大 15 日の段階展開（2026-12-23〜25 頃まで）で
     順次反映される見込みである。

## エージェント単一 HTML 自動出力の設計

ロールアウト到達後に `hub-collect`（毎日 05:10 稼働）や監査レポートを Drive プレビューへ流すための最小構成を定義する。

```text
hub-collect / 監査スクリプト (Rust)
  │  1. 集計JSON生成（Tier 0/1 のみ、Tier 2 除外）
  ▼
単一 HTML レンダラ（インライン CSS / JS / SVG のみ）
  │  2. betterleaks 検査（Fail-Closed）
  ▼
Google Drive 専用フォルダ（例: Agent-Artifacts / 非公開固定）
  │  3. 生 text/html としてアップロードまたは PATCH 上書き（URL 固定）
  ▼
Web 版 Google Drive プレビュー / コメント / Google Sites 下書き
```

### 必須ルール

1. **完全自己完結 HTML 規約**
   - CSS・JS・SVG はすべて単一 `.html` 内にインライン化し、外部 CDN（Tailwind / Chart.js / Google Fonts 等）や
     相対パス参照を禁止する。
   - 集計データは `<script type="application/json">` に閉じ込め、描画ロジックと分離する。
2. **セキュリティ・機密区分ガード（3 層モデル準拠）**
   - Tier 2（個人情報・認証情報・パスキー関連・生ログ）は HTML へ一切含めない。
   - アップロード前に `betterleaks` を実行し、1 件でも検知した場合はアップロードを中断する。
   - 出力先 Drive フォルダの権限はデフォルト「自分のみ（非公開）」に固定し、リンク共有フォルダには配置しない。
3. **アップロード実装ルール**
   - ローカル PC（Rust / Drive API v3 直接呼び出し）では `mimeType: "text/html"` を変換なしで送信し、
     日次レポート（例: `hub-daily-latest.html`）は既存ファイルの `PATCH` 更新で URL を固定する。
   - Gemini Task の `drive:create_file` 経由でプッシュする場合は、`mime_type: "application/octet-stream"` +
     `.html` 拡張子付きファイル名を指定して Google Docs 自動変換を回避する。

## 未確認事項（ロールアウト到達後に検証）

- 隔離プレビュー（sandbox）における `localStorage` / `sessionStorage` / `document.cookie` / `Canvas 2D` /
  `Blob` ダウンロード / Clipboard API の実際の許可範囲。
- 外部 `fetch` が CSP または sandbox で想定通り遮断されることの実測確認。
- モバイル版 Google Drive アプリでの描画対応有無およびファイルサイズ上限。

## 次のステップ（ロールアウト確認後）

1. Drive 上の `drive-html-preview-probe-20261212.html` を開き直し、ネイティブ描画と自動診断テーブルを確認する。
2. 実測結果で動作する API の範囲に合わせて HTML テンプレートを確定し、`hub-collect` 側へ単一 HTML 出力フックを組み込む。

## 参照

- [Preview HTML files natively in Google Drive][drive-preview]
- [Edit HTML files from Google Drive in Google Sites][sites-edit]
- [Google Workspace Weekly Recap - December 11, 2026][weekly-recap]
- [X 投稿（@tokumin / 2026-12-12）][x-tokumin]

[drive-preview]: https://workspaceupdates.googleblog.com/2026/12/preview-html-files-natively-in-google-drive.html
[sites-edit]: https://workspaceupdates.googleblog.com/2026/12/edit-html-files-from-google-drive-in-google-sites.html
[weekly-recap]: https://workspaceupdates.googleblog.com/2026/12/google-workspace-weekly-recap-december.html
[x-tokumin]: https://x.com/tokumin/status/2131647471160061964
