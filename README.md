# 冒険者ギルド経営シミュレーション

プレイヤーは冒険者ギルドを運営し、クエスト派遣、戦利品売買、職員雇用、施設拡張、月次監査、ギルドランク昇格を通して最終ランクSを目指すRust製デスクトップゲームです。完全ローカル・オフラインで動作します。

## 主な機能

- 冒険者の募集・編成・クエスト派遣・スキル成長
- 難易度・勢力・成否別の戦利品生成
- 市場相場変動、在庫スタック、個別・全在庫売却
- 职員の採用・解雇、役職効果、施設拡張
- 訓練所、教官、部隊上限、倉庫容量
- 月次監査、上納金、ギルドランク昇格、クリア・ゲームオーバー
- JSONセーブスロット、破損スロット検出、上書き確認、安全保存
- 周回共有メタデータと殿堂

## 技術構成

| 項目 | 内容 |
|---|---|
| 言語 | Rust 2024 Edition |
| GUI | eframe / egui |
| 保存形式 | serde / serde_json（JSON） |
| 乱数 | rand_pcg / Pcg64 |
| アーキテクチャ | `src/core` と `src/ui` の分離 |

## ディレクトリ

- `src/core/`: ゲームロジック、データモデル、セーブ、テスト
- `src/ui/`: eframeライフサイクル、egui画面、設定
- `docs/ROADMAP.md`: 優先タスク
- `docs/CHANGELOG.md`: 実装履歴
- `AGENTS.md`: 開発規約と正本情報

## 起動・検証

```bash
cargo run
cargo test
cargo fmt --all
cargo clippy --all-targets -- -D warnings
```

完全検証は以下を使用します。

```bash
./.agents/skills/roadmap-task/scripts/verify.sh
```
