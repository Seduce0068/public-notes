---
type: Note
title: "Git セキュリティ再発防止案の批判的レビューと P0 実装・DSH 引き継ぎ"
description: "69 リポジトリ横断監査後の再発防止案を批判的に検証し、P0 対策（hooks・CI・週次監査・台帳生成）の PR 構成と検証手順・残存リスク運用を整理する"
tags:
  - git
  - github
  - security
  - ci-cd
  - dsh-handoff
generated:
  by: "gemini"
  at: "2026-12-11T21:15:00+09:00"
status: "draft"
---

## 概要

管理下 69 リポジトリの監査（High 5 / Medium 7 / Low 5 / Critical 0、稼働中実 credential 無し）を
受けた再発防止案を批判的にレビューし、実装可能な P0 対策を 3 リポジトリへ分割して PR 化した。
本ノートでは主要な指摘、30 日ロードマップ、失敗モード対応表、検証手順、および残存リスクの
許容運用を記録する。

## 関連 PR（クロスハーネスでレビュー・マージ対象）

- 再利用可能ワークフロー（`security-gates.yml`）:
  [Seduce0068/workflows#4](https://github.com/Seduce0068/workflows/pull/4)
- P0 ローカルフック・CI ゲート・PR テンプレート:
  [Seduce0068/policy-guard#7](https://github.com/Seduce0068/policy-guard/pull/7)
- 週次監査・台帳生成・bootstrap・systemd timer:
  [Seduce0068/dsh-config#2](https://github.com/Seduce0068/dsh-config/pull/2)

## 当初案に対する主要な批判点（抜粋）

1. **サーバー側強制力の不足**:
   ローカルフックは `--no-verify` や Web UI 編集で迂回可能。
   GitHub アカウント標準の無料機能（`Keep my email addresses private` ＋
   `Block command line pushes that expose my email`）を最優先で有効化すべき。
2. **固有 PII パターンのリポジトリ同梱リスク**:
   実ホスト名・`<tailnet>`・`<ipv6-prefix>`・`<user>`・`a***@g***.com`・組織 ID の正規表現を
   公開リポジトリへ直書きすると内部構成の露出源になる。
   リポジトリ内には汎用構造パターンのみ置き、固有リストはローカル外出し
   （`~/.config/git-hygiene/pii-patterns.txt`、`chmod 600`）と GitHub Secret
   （`HYGIENE_PII_PATTERNS`）へ分離する。
3. **無料プランの private リポジトリ制約**:
   個人無料プランでは private リポの Ruleset / Push Protection が利用できない。
   無料維持時は「ローカルフック＋週次監査＋public 昇格前の fresh mirror 検査」を必須ゲート化し、
   private Ruleset が必須なら GitHub Pro（月額 $4）を検討する。
4. **CI の全履歴スキャン・OCR ブロッキングの過剰設計**:
   PR/push 時は差分範囲のみ高速検査し、全履歴スキャンは週次へ分離する。
   tesseract OCR は小文字を見落とすためブロッキング判定から外し、Step Summary による
   目視レビュー補助へ格下げする。
5. **誤検知放置による `--no-verify` 常態化と Tier 未分類**:
   69 件を `tier1`（公開アクティブ）／`tier2`（private アクティブ）／`tier3`（fork・archive・backup）に
   分類し、既知誤検知は `.betterleaksignore` や理由付き `# hygiene-allow:` で解消する。

## 30 日ロードマップ

| 期間 | 優先度 | 作業内容 | 概算工数 | 依存関係 |
| :--- | :--- | :--- | :--- | :--- |
| Day 1–2 | P0-A | GitHub メール非公開＋CLI push ブロック有効化、Tier 分類台帳生成、固有 PII 外出し、`.git/config` 棚卸し | 2.5h | なし |
| Day 3–5 | P0-B | グローバル `core.hooksPath` 導入、hooks 負のテスト、passkey リポ誤検知解消、dirty 4 件整理 | 4.0h | P0-A |
| Day 6–7 | P0-C | Tier 1 公開リポへ `security-gates.yml` 展開、`gh run list` 実走確認、公開 Ruleset 適用 | 3.0h | P0-B |
| Week 2 | P1-A | `repo-hygiene-audit` と systemd user timer 稼働、事故時 Runbook 更新（承認ゲート明記） | 4.0h | P0-A |
| Week 3 | P1-B | `bootstrap-repo.sh` 整備、PR テンプレート展開、デモ用プロファイル作成 | 3.0h | P0-B/C |
| Week 4 | P1-C | Tier 2（private）展開、GitHub Pro 要否判断、初回フル監査 | 3.0h | P1-A/B |

## 失敗モード → 対策の対応表

| # | 失敗モード | 主対策（防ぐ） | 副対策（検知・復旧） |
| :--- | :--- | :--- | :--- |
| 1 | author だけでなく committer の実メールを見落とした | GitHub CLI push ブロック＋`pre-commit`（`git var`）＋`pre-push`（`%ae %ce`） | CI と週次 `repo-hygiene-audit` |
| 2 | main のみ force push し旧ブランチ・旧タグが再流入 | Runbook（**承認後に実行**: `--all`/`--tags` 分離 push＋fresh clone 検証） | `pre-push` タグ解決＋fresh mirror 監査 |
| 3 | OCR（tesseract）が小文字を落とし目視で発見 | デモ用プロファイル分離＋撮影時マスク＋PR 目視チェックリスト | `pre-commit` 画像警告＋CI 非ブロッキング OCR 補助 |
| 4 | 作業 clone の `git log --all` が stale ref を含む | 公開検証は常に `git clone --mirror` / `git ls-remote` を使用 | `repo-hygiene-audit` の fresh mirror 強制化 |
| 5 | CI workflow 配置後の Actions 実走確認漏れ | 完了条件（DoD）にテスト PR＋`gh run list` / `gh run watch` を必須化 | 週次監査での実行状態確認 |
| 6 | 共有タグ `v1` 移動による SHA 固定利用者への影響 | 公開リポのタグ保護＋公開済みタグ原則不変ポリシー | 移動時は**承認後に実行**＋リリースノート告知 |
| 7 | ローカル専用 ref・backup・未 push が pull を阻害 | 69 リポの Tier 分類（backup の push URL 無効化・ローカル 8 件隔離） | 棚卸しスクリプトによる定期確認 |

## 検証コマンド（実行順・非破壊）

```bash
# 1. ローカル git 設定の棚卸しと GitHub メール設定確認
git config --global user.useConfigOnly true
git config --list --show-origin | grep -E 'user\.(name|email)|core\.hooksPath'
gh api user/emails --jq '.[] | {email, primary, visibility}'

# 2. 固有 PII パターン配置（git 管理外・600 権限）
mkdir -p ~/.config/git-hygiene/hooks ~/.config/git-hygiene/templates
chmod 700 ~/.config/git-hygiene
touch ~/.config/git-hygiene/pii-patterns.txt
chmod 600 ~/.config/git-hygiene/pii-patterns.txt

# 3. 台帳生成とローカル棚卸し（PR マージ後）
~/.local/bin/generate-repo-inventory ~/src
cat ~/.config/git-hygiene/repos.tsv

# 4. 週次監査の単体ドライランと systemd timer 有効化
~/.local/bin/repo-hygiene-audit "<owner>/<repo>"
systemctl --user daemon-reload
systemctl --user enable --now repo-hygiene-audit.timer
```

> **破壊的操作に関する注意**: 履歴書換（`git filter-repo`）、force push、既存タグの付け替えは
> 対象リポジトリと影響範囲を確認した上で**必ず承認後に実行**すること。

## 残存リスクと許容運用

- **fork・GH Archive・GitHub キャッシュ**: 完全消去は不可。露出した `<host>`・`<tailnet>`・組織 ID は
  公開済み識別子とみなし、ACL・IAM・MFA など秘匿に依存しないアクセス制御を徹底する。
- **無料プラン private リポの Ruleset 不在**: `private -> public` 昇格前に `repo-hygiene-audit` を
  必須実行し、違反 0 件を確認してから公開する。
- **ローカル専用 8 件・dirty 4 件**: グローバル `core.hooksPath` で将来の初回 push を自動遮断しつつ、
  `generate-repo-inventory` で月次棚卸しを継続する。
