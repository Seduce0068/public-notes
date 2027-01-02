# notes 一覧

## 文書一覧

<!-- okf-index:begin -->
| 文書 | 状態 | 概要 |
| --- | --- | --- |
| [エンタープライズ規模別リファレンス構成と 2026〜2027 年統制アップデート](2027-01-02-enterprise-scale-tiers-and-2026-governance-updates.md) | draft | 組織規模 4 段階（規模区分 S〜XL）ごとの採用コンポーネント・境界設計・導入順と、2026〜2027 年の最新ツール統制・FinOps・日本規制要件を整理する。 |
| [MCP 2026-07-28 仕様・2027-03-30 ロードマップと OAuth M2M 動向に基づく pc-bridge-mcp / passkey-gateway ギャップ分析と最適化設計](2027-01-01-mcp-2026-07-28-gap-analysis-and-roadmap.md) | draft | MCP 2026-07-28 仕様・2027-03-30 ロードマップ・OAuth M2M（RFC 9728/9207/8707/SEP-1046/CIMD）・rmcp 動向を一次資料から調査し、pc-bridge-mcp と passkey-gateway の4観点ギャップ分析・優先度判断・実装 PR 候補を整理する。 |
| [systemd --user・cloudflared・ヘッドレス gcloud ADC の詰まりポイントと回避策](2026-12-31-systemd-user-cloudflared-and-headless-gcloud-adc-gotchas.md) | draft | systemd --user の PrivateTmp/NoNewPrivileges と sudo・PTY 互換、logrotate の .bak 残骸、cloudflared 停止タイムアウト、およびヘッドレス端末での gcloud ADC 再認証の失敗知見と検証済み回避策。 |
| [クリエイター向けマルチハーネス再構築と Phase 1 仕様（OKF 権利台帳・納品検品 CLI 設計）](2026-12-30-creator-harness-architecture-and-phase1-spec.md) | draft | 開発者向けマルチハーネス構成をイラストレーター・クリエイター実務へ再設計する方針、Git 3 層ハイブリッド運用、AI 自作ツール安全ループ、および Phase 1 の OKF 最小スキーマと Rust 製納品検品 CLI 雛形設計を記録する。 |
| [家族運用・個人英語塾向け 教材作成・管理ワークフロー設計図](2026-12-30-private-english-school-material-workflow-design.md) | draft | 既存のマルチハーネス基盤を裏方に活用し、非エンジニア講師（家族）がスマホとPC併用で教材作成・管理を無理なく回すためのDrive構成、台帳スキーマ、4種テンプレート、自動検算ゲート、生成パイプラインの全体設計。 |
| [一般WEB小説作者向け公開AIハーネス『ふせん編集室』設計と Hybrid Gate 実機検証記録](2026-12-30-web-novel-ai-harness-fusen-editor-design.md) | draft | AI併用小説における広義の松本人志現象の原因整理、Agyセカンドオピニオンを統合したPhase 1 MVP『ふせん編集室』の設計、Rust製Hybrid Gateの実機E2E検証結果および公開試作リポ立ち上げを記録する。 |
| [運用性・手間削減チェックリストとプラン別スケール構成案（Free / Plus・Go / Pro / Enterprise）](2026-12-28-budget-plan-and-operability-guide.md) | draft | マルチハーネス運用の手作業・ノイズ削減チェックリストと、Google AI Plus・ChatGPT Go のような廉価プランの特典・欠落枠の実態に基づく一般人向け構成案を整理する。 |
| [エンタープライズ向けマルチハーネス導入・段階ロードマップ](2026-12-28-enterprise-adoption-roadmap.md) | draft | 公開テンプレート群を企業環境へ段階導入する際の Phase 0〜3 ロードマップ、各フェーズの Go/No-Go 基準、ライセンス確認の論点を整理する。 |
| [エンタープライズ導入前チェックリスト＆稟議シート雛形](2026-12-28-enterprise-checklist-and-approval-template.md) | draft | 情報区分（Tier）、持ち込み禁止データ、コスト見積もり枠、ライセンス・運用体制・IDE 混在統制を確認するための導入前チェックリストと稟議雛形を提供する。 |
| [エンタープライズ導入向け 既存基盤への差し替えマップ](2026-12-28-enterprise-component-mapping.md) | draft | 公開テンプレート群のコンポーネントを、企業の既存 IdP・ネットワーク・SCM/CI・秘密管理・監視基盤・Copilot Enterprise/IDE 環境へ差し替える対応表を整理する。 |
| [エンタープライズ向け運用・権限分離・監査 Runbook テンプレート](2026-12-28-enterprise-operations-and-sod-runbook.md) | draft | マルチハーネス運用における職務分離（Author ≠ Reviewer）、RACI、Kill Switch 停止手順、Copilot Enterprise 統制境界、patch-gate 更新審査、監査証跡要件を標準化する。 |
| [エンタープライズ向けリファレンス構成案 3 パターン](2026-12-28-enterprise-reference-architectures.md) | draft | 小規模クラウド中心・中規模ハイブリッド/閉域VPN・高規制完全閉域/ローカルLLM併用の 3 パターンと、Copilot Enterprise × IDE 混在環境の境界設計を比較する。 |
| [ミートプロンプト削減・脱コピペ運用設計（人間が読めない長文承認をやめる）](2026-12-28-meat-prompt-reduction-design.md) | draft | 長文のシェル手順・設定変更を人間がコピペ実行するミートプロンプト運用を減らし、審査済みラッパー、影響3行カード、可逆操作の自動化へ寄せる設計指針。 |
| [cursor/plugins/pstack 一次ソース監査と選択的チェリーピック導入記録](2026-12-27-pstack-selective-cherry-pick-rollout.md) | draft | Cursor 公式プラグイン集の pstack（v0.15.51 / 3f7f415）を一次ソース監査し、丸ごと導入ではなく選択的チェリーピックで 7 PR を展開した設計判断と Lean v4.37.1 / TLA+ v1.7.4 の実測知見を記録する。 |
| [Gemini Notebook と Google ドライブ横断コードレビュー経路の比較検証](2026-12-26-gemini-notebook-vs-gdrive-cross-repo-review.md) | draft | 複数リポジトリ横断レビューにおいて、分割 Markdown を投入する Notebook 経路・Google ドライブ生階層を参照する Notebook 経路・ドライブ側の「Gemini に相談」経路を同一プロンプトで比較し、運用方針を確定する。 |
| [Linux 464XLAT (clatd) のロケール・送信元乖離と AdGuard CLI 運用の落とし穴](2026-12-25-clatd-464xlat-locale-ufw-and-adguard-cli-gotchas.md) | draft | IPv4 有線スタールを 464XLAT (clatd + tayga) で恒久迂回する際に踏んだ UFW 非英語ロケール判定バグ、shared モードの送信元固定問題、および AdGuard CLI v1.5.3 の pid-file 欠落・root helper 異常終了の対処知見を整理する。 |
| [ゼロ依存・決定論的 YAML スナップショットテストの設計パターンと 10 リポ展開知見](2026-12-25-deterministic-yaml-snapshot-rollout.md) | draft | Cargo 依存追加や本番ロジック改変を伴わず Rust std のみで UI・HTML・D2・CLI 出力を回帰検証する決定論的 YAML スナップショットテストの標準設計、ハードニング基準、および展開時に踏んだ落とし穴を整理する。 |
| [Linux 開発機のストレージ圧迫要因調査・安全整理パターンと失敗知見](2026-12-25-linux-dev-pc-storage-audit-and-cleanup.md) | draft | syslog 異常膨張・散在する Rust target/・tmpfs 消費・worktree 誤判定などの圧迫要因を安全に解消し再発防止する運用知見を整理する。 |
| [マルチハーネス開発環境のワークスペース統一設計と段階移行パターン](2026-12-25-pc-harness-workspace-unification.md) | draft | 複数 AI コーディングハーネスで分裂した作業ディレクトリを ASCII 単一ルートへ無停止で統合する設計原則と実測で得た失敗知見を整理する。 |
| [突然断の USB 連鎖切断シグナルと移行後 Docker/バックアップ復旧パターン](2026-12-25-sudden-shutdown-and-docker-bind-mount-recovery.md) | draft | OS 痕跡のない突然断を複数コントローラ間の USB 連鎖切断から切り分ける手順と、ワークスペース移行後に再起動で顕在化する Docker バインドマウント・バックアップ欠落の復旧・予防策を整理する。 |
| [Gemini Task の汎用運用パターンとガードレール設計](2026-12-24-gemini-task-operational-patterns.md) | draft | Gemini Task におけるモデル役割分離、全体アーキテクチャ、構造化メール/移譲仕様、VM ガードレール、および公開テンプレート実装への導線を整理する。 |
| [GemBridge (v0.11.2) ソース・セキュリティ監査と現行 Unified PC Hub との比較](2026-12-13-gembridge-security-audit.md) | draft | X 投稿で紹介された Remote MCP ゲートウェイ GemBridge の実装・サプライチェーン・セキュリティ監査結果と、現行 Unified PC Hub を維持する判断・設計参考点 3 件を記録する |
| [GPUI への Modern Web Guidance 適用と CI・MCP テストのポータビリティ知見](2026-12-13-gpui-modern-web-and-ci-learnings.md) | draft | 2026-12-13 に得られた GPUI デスクトップ/WASM UI の性能・UX・アクセシビリティ改善、GitHub Actions 再利用ワークフローの apt_packages 入力パース、および @mozilla/firefox-mcp テストの CI ポータビリティに関する汎用知見を整理する |
| [Google Drive HTML ネイティブプレビュー監査とエージェント自動出力設計](2026-12-12-google-drive-html-preview.md) | draft | 2026年12月10日発表のGoogle Drive HTMLプレビューおよびGoogle Sites連携の一次情報監査、実測結果、単一HTML自動プッシュ設計を整理する |
| [軽量・無料枠 LLM 6 モデル比較と親エージェント評価手順](2026-12-12-low-cost-llm-comparison.md) | draft | Muse Ember 1.1・DeepSeek-V4.1-Flash・Hy4 flash・SubQ Savant 1.4 Free・Beam Contributor・Iceman Contributor Free の仕様・ベンチマーク特化懸念・反証・親適性・実測手順を整理する |
| [DSH 引き継ぎ: Chrome DevTools CLI 導入・安全検証とクロスハーネス PR マージ](2026-12-11-chrome-devtools-cli-setup.md) | draft | エージェント向け Chrome DevTools CLI の調査結果、`<private-repo-agents>` 追加スキルの安全規約、policy-guard ルール案、およびローカル dsh での導入・検証・PR マージ手順をまとめる |
| [Git セキュリティ再発防止案の批判的レビューと P0 実装・DSH 引き継ぎ](2026-12-11-git-hygiene-p0-review.md) | draft | 69 リポジトリ横断監査後の再発防止案を批判的に検証し、P0 対策（hooks・CI・週次監査・台帳生成）の PR 構成と検証手順・残存リスク運用を整理する |
| [Warp Open Factory Spec (OFS) 精査と現行ハーネス構成との差分分析](2026-12-11-open-factory-spec-gap-analysis.md) | draft | Warp が MIT ライセンスで公開した Open Factory Spec (OFS) v0.1 の仕様・スキーマ・全 21 サンプル・第三者実装有無を精査し、`<private-repo-agents>`・dsh-config・policy-guard への取り込み優先度を整理する |
| [コンテキスト圧縮・外部退避の現行ハーネス適用設計（NVIDIA 2論文ベース）](2026-12-10-context-compaction-harness-design.md) | draft | NVIDIAのEoCC/選択的読み込み論文とNOOA自律コンテキスト管理研究を踏まえ、dsh・`<private-repo-agents>`・マルチモデル運用への適用設計と段階的導入手順を整理する |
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
