# notes 一覧

## 文書一覧

<!-- okf-index:begin -->
| 文書 | 状態 | 概要 |
| --- | --- | --- |
| [Gemini Task の汎用運用パターンとガードレール設計](2026-12-24-gemini-task-operational-patterns.md) | draft | Gemini Task におけるモデル役割分離、自動実行ターンの非再帰制約、クラウド VM の Git/GitHub ガードレール、およびクォータ配慮の監視パターンを整理する。 |
| [GemBridge (v0.11.2) ソース・セキュリティ監査と現行 Unified PC Hub との比較](2026-12-13-gembridge-security-audit.md) | draft | X 投稿で紹介された Remote MCP ゲートウェイ GemBridge の実装・サプライチェーン・セキュリティ監査結果と、現行 Unified PC Hub を維持する判断・設計参考点 3 件を記録する |
| [GPUI への Modern Web Guidance 適用と CI・MCP テストのポータビリティ知見](2026-12-13-gpui-modern-web-and-ci-learnings.md) | draft | 2026-12-13 に得られた GPUI デスクトップ/WASM UI の性能・UX・アクセシビリティ改善、GitHub Actions 再利用ワークフローの apt_packages 入力パース、および @mozilla/firefox-mcp テストの CI ポータビリティに関する汎用知見を整理する |
| [Google Drive HTML ネイティブプレビュー監査とエージェント自動出力設計](2026-12-12-google-drive-html-preview.md) | draft | 2026年12月10日発表のGoogle Drive HTMLプレビューおよびGoogle Sites連携の一次情報監査、実測結果、単一HTML自動プッシュ設計を整理する |
| [軽量・無料枠 LLM 6 モデル比較と親エージェント評価手順](2026-12-12-low-cost-llm-comparison.md) | draft | Muse Ember 1.1・DeepSeek-V4.1-Flash・Hy4 flash・SubQ Savant 1.4 Free・Beam Contributor・Iceman Contributor Free の仕様・ベンチマーク特化懸念・反証・親適性・実測手順を整理する |
| [DSH 引き継ぎ: Chrome DevTools CLI 導入・安全検証とクロスハーネス PR マージ](2026-12-11-chrome-devtools-cli-setup.md) | draft | エージェント向け Chrome DevTools CLI の調査結果、Seduce0068/agents 追加スキルの安全規約、policy-guard ルール案、およびローカル dsh での導入・検証・PR マージ手順をまとめる |
| [Git セキュリティ再発防止案の批判的レビューと P0 実装・DSH 引き継ぎ](2026-12-11-git-hygiene-p0-review.md) | draft | 69 リポジトリ横断監査後の再発防止案を批判的に検証し、P0 対策（hooks・CI・週次監査・台帳生成）の PR 構成と検証手順・残存リスク運用を整理する |
| [Warp Open Factory Spec (OFS) 精査と現行ハーネス構成との差分分析](2026-12-11-open-factory-spec-gap-analysis.md) | draft | Warp が MIT ライセンスで公開した Open Factory Spec (OFS) v0.1 の仕様・スキーマ・全 21 サンプル・第三者実装有無を精査し、Seduce0068/agents・dsh-config・policy-guard への取り込み優先度を整理する |
| [コンテキスト圧縮・外部退避の現行ハーネス適用設計（NVIDIA 2論文ベース）](2026-12-10-context-compaction-harness-design.md) | draft | NVIDIAのEoCC/選択的読み込み論文とNOOA自律コンテキスト管理研究を踏まえ、dsh・Seduce0068/agents・マルチモデル運用への適用設計と段階的導入手順を整理する |
| [NotebookLM 2026年完全版ガイドの技術調査・設計レビュー向け整理と DSH 引き継ぎ](2026-12-10-notebooklm-2026-guide.md) | draft | えーたん氏（@ai_jitan）のNotebookLM全機能X記事から技術調査・設計レビュー向けカスタム設定とプロンプトを抽出し、muse-hub登録の引き継ぎをまとめる |
| [全 36 リポジトリ横断レビュー・ハーネス 4 軸評価・0 円スターター設計と DSH 引き継ぎ](2026-12-09-harness-review-and-free-starter.md) | draft | 全 36 リポジトリ横断レビューの主要課題、ハーネス 4 軸評価、完全 0 円構築 2 案、およびローカル dsh で実行すべき残タスク一覧を整理する |
| [Thin Core・共通決定論ガード・2軸オーバーレイによる属性別ハーネス設計](2026-12-09-thin-core-harness-overlay.md) | draft | 既存15本のドメイン別ハーネス体系と0円スターター2案を接続し、決定論ガードの共通思想・配置分離・3層アーカイブ・X一次監査知見を整理する |
| [Gemini 系 4 経路のクォータ境界と規約](2026-12-05-gemini-quota-boundaries.md) | draft | Gemini アプリ、Antigravity の Claude 枠と Gemini 枠、Gemini API クレジットは別枠であることを一次資料で確認し、許可される連携と禁止される連携を整理する。 |
| [ハーネス最小行動回帰テスト（5 ケース）](2026-12-05-harness-behavioral-evals.md) | approved | DSH・opencode・Antigravity のモデル・プロファイル・パッチ更新時に確認する最小 5 ケースの行動回帰テスト定義。 |
| [mcpfs による MCP ツール定義のコンテキスト削減](2026-12-05-mcpfs-context-reduction.md) | draft | OpenAI の mcpfs を一次資料と実測で確認し、DSH の MCP ツール定義がプロンプトを圧迫する問題に対して使えるか、制約と適用案を整理する。 |
| [移行先データベースの選定と最新トレンド](2026-10-27-database-selection.md) | draft | オープンソース DB の最新トレンドを整理し、レガシー Java の移行先として Oracle Database 26AI Free を第一候補とする根拠を示す。 |
| [設計書とソースの乖離分析と QA 管理](2026-10-27-gap-analysis-qa.md) | draft | 設計書とソースの乖離を深刻度で分類し、意図が不明なものを QA として管理する方法を整理する。 |
| [Seasar2・JBoss・Excel 設計書で構成されたレガシー Java のモダナイズ方針](2026-10-27-legacy-java-seasar2-jboss-modernization.md) | approved | Seasar2 と JBoss EAP、Excel 設計書のレガシー Java 資産を、延命・段階移行・docs-as-code・CI 自動化で刷新する運用と開発手法を整理する。 |
| [レガシー Java モダナイズの決定事項チェックリスト](2026-10-27-modernization-decision-checklist.md) | draft | Spring Boot + Doma 3 + Markdown 化を前提に、移行プロジェクトで決めるべき技術・データ・運用の項目を優先度別に整理する。 |
| [Excel 生成と PDF 出力の帳票移行方針](2026-10-27-report-migration.md) | draft | システムが Excel を生成し業務側が PDF 出力する現行フローを、直接 PDF 生成と帳票分類で移行する方針を整理する。 |
| [さくらのクラウドを前提とした移行アーキテクチャ](2026-10-27-sakura-cloud-architecture.md) | draft | さくらのクラウドの VM、DB アプライアンス、AppRun、オブジェクトストレージを使った移行構成と制約を整理する。 |
| [レガシー Java のテスト方式とエビデンス運用](2026-10-27-test-strategy.md) | draft | Web アプリと Java GUI の両方を想定し、テスト仕様書、テストコード、エビデンス、フレームワーク選定を整理する。 |
| [MiniMax M3.1 Flash と DeepSeek V4.1 Flash の比較](2026-10-19-minimax-m31-flash-vs-deepseek-v41-flash.md) | draft | OpenCode Console で提供される 2 つのフラッシュ系モデルの仕様・ベンチマーク・価格を比較し、用途別の使い分け基準を整理した検討メモ |
<!-- okf-index:end -->
