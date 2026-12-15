# reports 一覧

## 文書一覧

<!-- okf-index:begin -->
| 文書 | 状態 | 概要 |
| --- | --- | --- |
| [Beam Contributor 未確認事項の切り分け（Task C 遅延要因と reasoningEfforts 伝達検証）](2026-12-13-beam-contributor-deep-dive.md) | draft | `opencode-go / beam-contributor` のタスク C 1,046 秒の主因を一次ログと再現 1 回で定量的に切り分け、reasoningEfforts の low / high / max 受理・伝達を 1 ターン検証とタスク C（low）1 回で確認した結果 |
| [dsh reasoningEffort A/B 実測（Muse Ember 1.1 Free high/max・DeepSeek-V4.1-Flash high）](2026-12-12-effort-ab-eval.md) | draft | dsh --profile headless で reasoningEffort を変えた 3 条件を逐次実測し、既存デフォルト実測 2 行と比較する。effort 伝達に必要な llm-pi-ai の設定要件と dsh-config への推奨も記録する |
| [iceman-contributor-free の invalid Responses continuation 切り分け](2026-12-12-iceman-dsh-compat-check.md) | draft | reasoning_details の index 飛びが 400 を招くことを送信ペイロードの再送実験で特定し、openai-responses 経路では 3 連続ツール呼び出しが成功することを実測する |
| [Iceman Contributor Free（Responses 経路）の親エージェント実測（タスク A〜C）](2026-12-12-iceman-responses-abc-eval.md) | draft | opencode-go-responses 経路へ移した iceman-contributor-free で pricing-core 918cb5b のタスク A〜C を逐次実測し、旧 completions 経路の中断行を補完する |
| [dsh 直結 6 モデルの親エージェント実測（タスク A〜C）](2026-12-12-parent-agent-abc-eval-dsh-6models.md) | draft | OpenCode Console 認証を dsh から直接使い、6 モデルを 1 本ずつ逐次実行してトークン・キャッシュヒット率・要件達成・停止判定を実測し、既存 OpenCode 実行との差分を記録する |
| [Muse Ember 1.1 と DeepSeek-V4.1-Flash-1017 の親エージェント実測（タスク A〜C）](2026-12-12-parent-agent-abc-eval.md) | draft | 隔離 worktree 2 本で各モデル単体にタスク A〜C を逐次実行し、トークン・キャッシュヒット率・要件達成数・停止判定を実測した結果 |
| [エージェント品質ゲートと rule/skill eval の環境適用](2026-12-09-agent-quality-gate-eval.md) | draft | software factory 投稿を deterministic gate と eval プロトコルへ変換し、1 repo で検証した結果 |
| [DSH 公開を 0 円で行うための無料サービス調査](2026-12-02-free-service-options-for-dsh-exposure.md) | draft | Tailscale なし・IPv4 のみのクライアントから DSH に到達するため、無料トンネル・無料サブドメイン・無料 VPS・無料 TLS を比較し、0 円で成立する構成と隠れコストを整理した調査報告 |
| [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md) | draft | antigravity / deepai / zcode / opencode / dsh / qoder / cursor の設定移行を容易化する共通正本・アダプタ構成と runbook の設計提案 |
| [DSH の TUI 核・Zed ACP・Web 2 インスタンス統合の影響範囲調査](2026-11-29-dsh-acp-tui-consolidation-impact.md) | draft | TUI 核 Web UI 仮説、Zed ACP で使える IDE 機能、dsh web 統合時の変更対象と受け入れ条件を出典付きで整理した調査報告 |
| [DSH の接続方式・Web/TUI の軽量性・スマホ接続の調査](2026-11-29-dsh-connection-architecture.md) | draft | DSH 0.2.3-alpha.2 の実行時構成と同梱資料を照合し、接続方式、TUI の有無と軽量性、スマホ接続可否を整理した調査報告 |
| [DSH プラグイン導入時のホットリロード調査](2026-11-28-dsh-plugin-hot-reload.md) | draft | DSH 0.2.2-rc.5 の web プロファイルを対象に、再起動・新規セッションなしでプラグインを反映させる仕組みと限界を、ローカル実測と一次情報で調査した報告 |
| [DSH / OpenCode プラグイン導入調査](2026-11-27-dsh-opencode-plugin-survey.md) | draft | 2026-11-27 時点のローカル環境実測と一次情報をもとに、DSH と OpenCode へ導入すべきプラグインを絞り込んだ調査報告 |
| [AIエージェント時代の秘密・機微情報管理のベストプラクティス調査](2026-11-24-ai-agent-secrets-management-best-practices.md) | draft | 2026年11月時点の一次情報をもとに、エージェント認証・動的シークレット・実行時制御・ローカル保管・規制要件を横断調査した |
| [シェル言語別 AI エージェント誤り率の実測](2026-11-23-shell-agent-mistake-rate.md) | approved | bash / zsh / nushell / dash の4シェルに15問ずつ出題し、隔離環境で誤り率を計測した |
| [Apache HTTP Server 2.4.44 から 2.4.69 への破壊的変更調査報告](2026-10-30-apache-httpd-2-4-44-to-2-4-69-breaking-changes.md) | review | Apache HTTP Server 2.4.44 から 2.4.69 までの公式 CHANGES_2.4 を精査し、設定・プロトコル・ビルド要件の後方互換性を損なう変更を重要度別に分類して移行対応を整理した調査報告。 |
| [opencodego モデルルーティング調査報告: サブエージェント別割り当て](2026-10-25-opencodego-model-routing.md) | review | OpenCode Go 加入環境の全モデル候補をコスト・速度・精度・役割適正の4軸で評価し、サブエージェント5種とグローバルデフォルトのモデル割り当てを決定・適用した調査報告。 |
<!-- okf-index:end -->
