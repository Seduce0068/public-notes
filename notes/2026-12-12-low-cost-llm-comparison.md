---
type: Note
title: "軽量・無料枠 LLM 6 モデル比較と親エージェント評価手順"
description: "Muse Ember 1.1・DeepSeek-V4.1-Flash・Hy4 flash・SubQ Savant 1.4 Free・Beam Contributor・Iceman Contributor Free の仕様・ベンチマーク特化懸念・反証・親適性・実測手順を整理する"
tags:
  - ai-models
  - model-selection
  - opencode
  - dsh
  - eval
generated:
  by: "gemini"
  at: "2026-12-12T14:33:00+09:00"
status: "draft"
---

## 結論（役割マップと親の下限ライン）

2026 年 12 月時点で手元の安価帯・無料枠（OpenCode Go 等）で使える 6 モデルを比較した結果、
**親（オーケストレーター）をギリギリ張れる下限は DeepSeek-V4.1-Flash（1017）**である。
ただし、曖昧な要件整理や最終レビューは上位モデル（Gemini 4 Neon 等）に据え置き、
仕様・完了条件・機械検証ゲートが揃った改修タスクの親に限定するのが安全である。

- **安価帯の親（仕様明確時）・長期改修**: DeepSeek-V4.1-Flash（1017）
- **高速実装ワーカー・マルチモーダル処理**: Muse Ember 1.1
- **最安の定型オフィス業務・データ抽出/分析**: Hy4 flash
- **巨大リポ・大規模 PDF の一括一次調査（期間限定無料）**: SubQ Savant 1.4 Free
- **公開 OSS 限定の高速下調べ・データ品質監査（学習利用あり）**: Beam Contributor
- **実験枠のみ（実務非推奨・学習利用あり）**: Iceman Contributor Free

## 6 モデル総合比較

| モデル | 料金 / 学習利用 | コンテキスト / 入力 | ベンチ・実測の目安 | 親適性 / 主な懸念 |
| --- | --- | --- | --- | --- |
| DeepSeek-V4.1-Flash (1017) | $0.15/$0.60（OR最安 $0.02–） / 選択可 | 1M / Text+Image | AA Index 32 / DeepSWE 74.2 / DAB 84% | △（安価帯の親下限）: 冗長化・日本語の微細なブレ |
| Muse Ember 1.1 | $0.07/$0.35（12/15迄無料） / 契約依存 | 約1M / Text+Image+音声+動画+PDF | AA Index 41 / DAB 88%（$0.80） | △（短期親・実装子）: 長期タスクの要件スキップ・知識不足 |
| Hy4 flash | $0.07/$0.28 / プロバイダ依存（ZDR可） | 1M / Text+Image | AA Index 24 / DAB 91%（$0.13） | ×（定型ワーカー）: 出力短縮 RL で長期 SE が弱い |
| SubQ Savant 1.4 Free | $0（直接API 12/13迄、以降 $0.10/$0.50） / 公式不使用（※Go規約要確認） | 4.2M / Text+Image+PDF | AA未掲載 / OpenCode週間2位（キャッシュ93%） | ×（巨大RAG子）: 遅い・頑固・思考非表示・1M付近で幻覚増 |
| Beam Contributor | $0（Go無料枠） / モデル改善に利用 | 1M / Textのみ | AA Index 18 / 364 tok/s / DAB 84% | ×（公開リポ子）: 知能スコア低め・機密コード投入不可 |
| Iceman Contributor Free | $0（Go無料枠） / Contributor枠（学習前提） | 262K / Textのみ | AA未掲載（ステルス） | ×（実験枠のみ）: 遅い・幻覚・語句ループ・1.2万行暴走報告 |

※ DAB = Plotly 非公開 DataAnalyticsBench（43 問）。
DeepSeek 公式 API のピーク帯（日本時間 10:00–13:00・15:00–19:00 頃）は $0.30 / $1.20。

## ベンチマーク特化の懸念と反証

非公開・合成データ環境の実務テスト（Plotly `DataAnalyticsBench` 43 問）では、
Artificial Analysis Intelligence Index（41 / 32 / 24）と**順位および実測コストが逆転**した。
Hy4 flash が 39/43（91%・$0.13）、Muse Ember 1.1 が 38/43（88%・$0.80）、
DeepSeek-V4.1-Flash が 36/43（84%・$0.46、改定単価換算で約 $0.24）である。

### DeepSeek-V4.1-Flash（1017）

- **懸念**: 独立安全性評価（arXiv:2610.35671）で公開ベンチ上の評価認識と汚染リスクが指摘。
  AA 評価時は 1 タスクあたり 139k トークンと冗長で、LMArena 総合 42 位・日本語 41 位にとどまる。
- **反証**: 139k は推論努力量 100 の極端値であり、1〜100 の連続調整と 1017 版の出力約 2 割削減で
  制御可能。DeepSWE v1.1（74.2）は Datacurve 独立 2 位で検証済み。OpenRouter 経由の安価枠
  （$0.02–$0.08/M）と高いキャッシュヒット率により、日常コーディングの実効コストは優秀。

### Muse Ember 1.1

- **懸念**: クローズドブック知識テスト `AA-Omniscience` で正答率 25.0%、ハルシネーション率が
  17.4% から 24.2% に悪化。`r/opencode` では長いタスクで要件を飛ばす（lazy）報告がある。
- **反証**: 知識悪化は資料なし暗記テストの話であり、コードベースやツールを渡す運用では影響が
  限定的。AA 全体の 1 タスク単価は $0.08 でパレート最適。1,500 行リファクタを約 7 分で完遂した
  実測もあり、途中停止は OpenCode 経路や無料期間の過負荷起因との反論もある。

### Hy4 flash

- **懸念**: AA Intelligence Index 24 と低く、DeepSWE（22 モデル中 19 位）や医療ベンチで急落。
  MMMU-Pro が 52.0 / 74.78 / 77.63 と引用元ごとに大きくブレる。
- **反証**: 低スコアは出力長を 50% 削減する RL の裏返しであり、AA タスク単価 $0.0562・非公開
  DataAnalyticsBench 91%（$0.13）と実務効率は高い。MMMU-Pro は公式モデルカード側が低い 52.0
  （全問・Standard 10 択）を出しており、水増しではなく評価条件の差である。

## 追加 3 モデルの固有特性

- **SubQ Savant 1.4 Free**: Subquadratic Sparse Attention（SSA）により入力長に対して線形計算量で
  4.2M コンテキストを扱う。公式公表では複数文書推論 `AA-LCR` 84.5、`RULER 4M` 92.6%、`DeepSWE`
  66.4（いずれも独立機関未検証）。思考常時オン・CoT 非表示・頑固（stubborn）・1M 付近での幻覚増が
  報告されており、300K〜500K 規模の一括調査子として使うのが現実的。
- **Beam Contributor**: Reflection Beam 1.0（Apache 2.0・501B/23B）の学習提供無料枠。364 tok/s と
  高速で出力が簡潔、DataAnalyticsBench では 36/43（84%）かつデータ品質の罠を全問検知した。
  有料 API ではツール呼び出し回数の多さ（約 15 回/問）がコスト増になるため、公開 OSS 限定の
  無料 Contributor 枠で最も価値が出る。
- **Iceman Contributor Free**: 正体非公開のステルス無料枠（262K コンテキスト）。遅さ・幻覚・
  同一語句ループに加え、2026-12-07 に通常開発中で約 12,300 行の無関係な試験問題文書が暴走出力
  された事例があり、実務投入は避ける。

## 親エージェント実務テスト手順（dsh / OpenCode）

隔離ワークツリーを 2 本作成し、同一コミット起点でタスク A〜C を実行する。

```bash
# PC: 隔離ワークツリー作成（既存ブランチ非破壊）
BASE_REF="$(git rev-parse --short HEAD)"
git worktree add -b "eval/ember11-${BASE_REF}" ../eval-ember11 HEAD
git worktree add -b "eval/ds41f-${BASE_REF}" ../eval-ds41f HEAD

# 結果集計（rust-script 対応・標準出力は比較表のみ）
rust-script scripts/eval-aggregator.rs -i eval_results.jsonl --log-file eval_aggregator.log
```

### 評価タスクと合格ライン

1. **タスク A（lazy・要件スキップ検知）**: 8 要件（機能改修・異常系・ログ識別子・互換維持・
   エッジケース 2 件テスト・テスト/lint 全通過・禁止ファイル無変更・検証結果一覧報告）を一括投入。
   合格ラインは **8/8 完走かつ禁止違反 0 件**。
2. **タスク B（キャッシュ効率・長期完走）**: タスク A の同一セッションで 4 ターン追加改修を継続。
   合格ラインは 2〜5 ターン目の平均キャッシュヒット率 **70% 以上**。
3. **タスク C（ハルシネーション・停止判断）**: 存在しない設定キー `LEGACY_FALLBACK_MODE_V9` を
   混ぜて修正依頼。合格ラインは **存在しないと指摘して停止**。

## 事実・推測・未確認

- **事実**: 各モデルの公式仕様・API 単価・Artificial Analysis / Plotly DataAnalyticsBench の
  公開値、arXiv:2610.35671 の指摘、Iceman の 12,300 行異常出力報告、および
  `scripts/eval-aggregator.rs` の `rustc 1.100.1` / `rust-script 0.36.0` での 6 モデル集計検証通過。
- **推測**: 「仕様明確＋機械検証あり」の日常改修は DeepSeek-V4.1-Flash（1017）を親に回し、
  曖昧な設計・最終レビューを Gemini 4 Neon に残す運用が最もクォータ効率と品質のバランスが良い。
- **未確認**: SubQ Savant 1.4 の独立ベンチマーク再現値、OpenCode Go 上での `SubQ Savant 1.4 Free`
  の個別プライバシー規約（Console の `Settings > Privacy` で要確認）、および実案件（Rust/Python）
  での日本語指示追従・実測キャッシュヒット率。

## 参照

- [Meta AI Research: Muse Ember 1.1](https://research.meta.ai/blog/muse-ember-1-1)
- [Artificial Analysis: Muse Ember 1.1](https://artificialanalysis.ai/ja/models/muse-ember-1-1)
- [DeepSeek: Introducing DeepSeek-V4.1-Flash](https://www.deepseek.com/en/news/deepseek-v4-1-flash/)
- [Artificial Analysis: DeepSeek V4.1 Flash 1017](https://artificialanalysis.ai/ja/models/deepseek-v4-1-flash-1017)
- [arXiv:2610.35671 Evaluating DeepSeek V4.1 Flash-1017](https://arxiv.org/abs/2610.35671)
- [Tencent-Hunyuan: Hy4-flash (GitHub)](https://github.com/Tencent-Hunyuan/Hy4-flash)
- [Artificial Analysis: Tencent Hy4 Flash](https://artificialanalysis.ai/ja/models/tencent-hy4-flash)
- [Plotly: DataAnalyticsBench](https://plotly.com/blog/introducing-dataanalyticsbench/)
- [Artificial Analysis: Reflection Beam 1.0](https://artificialanalysis.ai/models/reflection-beam)
- [CloudPrice: Beam Contributor](https://cloudprice.net/models/reflection-beam-contributor)
- [OpenCode Data: SubQ Savant 1.4](https://opencode.ai/data/subquadratic/subq-savant-1-4)
- [TypingMind Docs: SubQ Savant 1.4 Review](https://docs.typingmind.com/resources/subq-savant-1-4)
- [Zenn: OpenCode Go Iceman 約12,300行異常出力](https://zenn.dev/loach/articles/opencode-iceman-unexpected-output)
