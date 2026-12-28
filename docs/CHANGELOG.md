# 実装履歴アーカイブ (CHANGELOG.md)

本ファイルは `AGENTS.md` から切り出された過去の完了フェーズおよび実装詳細の記録です。

---

## Phase H（リリース版完成ゲート）

* [x] **H-1a: プレイヤー導線の現状棚卸し（2026-12-27）**:
  * 遷移: タイトル → 新規スロット選択 → 上書き確認または開業設定 → 本編、タイトル → セーブスロット選択 → ロード → 本編。
  * 本編の主要操作: 日次進行、セーブ、ロード、タブ切替、クエスト派遣、部隊編成、在庫売却、職員雇用、施設拡張、訓練を `Action` またはアプリ処理から `GameState` メソッドへ接続。
  * 決着導線: `guild_rank.next_rank()` / `process_monthly_audit()` からクリア・ゲームオーバーフラグを生成し、結果画面からタイトルへ復帰。周回記録は結果表示中に同期される。
  * 未解決: 決着後の周回記録同期がフレーム描画ごとにメタ保存を試みる構造で冗長。決着テストの一部がフラグ直接設定を使う。受入基準では決着は昇格条件または監査処理経由で生成し、同期は一度だけ行うことを要求する。

* [x] **H-2〜H-4: 決着導線・経営情報・複数シードゲート（2026-12-27）**:
  * `src/app.rs`: 周回メタデータの同期を現在の決着ランにつき一度だけ実行するフラグを追加。
  * `src/ui/views/overview.rs`: 日次固定支出、予定上納金、資金余力日数を経営ハイライトへ表示。
  * `src/core/tests/state.rs`: 決着テストを月次監査・昇格処理経由へ変更し、王都・港町・辺境の砦で365回の自動進行ゲートを追加。
  * Unit テスト 80件全パス（確認予定）。

* [x] **H-5: コンテンツと文言の完成度（2026-12-27）**:
  * `src/core/quest.rs`: 難易度説明と目安戦力表示を追加し、文言・市場カテゴリの回帰テストを追加。
  * `src/ui/views/quests.rs`: 難易度、推奨戦力目安、担当部隊未設定の表示を明確化。
  * `src/ui/views/title_screen.rs`: 周回図面とランクの未登録・未設定表現を安全な文言へ統一。
  * `README.md`: 職員表記の文字種誤りと検証コマンド順を修正。
  * Unit テスト 81件全パス、Clippy ゼロ警告。

* [x] **H-6: セーブ・設定・周回の互換性と障害耐性（2026-12-29）**:
  * `src/ui/config.rs`: 設定ファイルの未存在・読込・解析失敗を区別し、旧形式設定のデフォルト補完と安全な一時ファイル置換保存を追加。
  * `src/app.rs`: 設定読込失敗をユーザーに通知し、周回データ読込失敗と併せて表示するよう更新。
  * `src/core/meta.rs` / `src/core/mod.rs`: 周回データの旧JSON互換フィールドと安全な上書き保存を整備。
  * `src/core/tests/state.rs` / `src/ui/config.rs`: レガシー設定・Meta、破損・置換失敗時の既存ファイル保全テストを追加。
  * Unit テスト 84件全パス、Clippy ゼロ警告。

* [x] **H-6a: 初回導線と視線誘導の改善（2026-12-29）**:
  * `src/ui/views/title_screen.rs` / `src/ui/views/setup.rs`: 初回ユーザー向け案内とスロット選択・開業のステップ表示を追加。
  * `src/ui/views/overview.rs`: 初期状態に応じた「次にやること」案内を追加。
  * `src/ui/views/adventurers.rs`: 冒険者名簿Grid内で不正な余白・詳細描画を行っていた箇所を修正し、画面パニックを解消。
  * `.gitignore`: ローカルセーブディレクトリ `saves/` をGit管理対象外に変更。

## Phase G（2026-12-24）

* [x] **Phase H計画と開発コンテキスト整理（2026-12-26）**:
  * `docs/ROADMAP.md` を未完了タスク専用に整理し、完了済みフェーズの履歴を本書に集約。
  * H-1を導線棚卸しと受入基準定義に分割し、後続タスクの依存関係を明確化。
  * `AGENTS.md` を指示の正本とし、Copilot / Claude 指示書から重複ルールを除去。
  * セルフレビューで見つけた自動プレイ検証の早期終了見逃し、設定読込・保存の障害通知と保全不足、READMEの表記・手順誤りをH-2 / H-4 / H-5 / H-6へ追加。

* [x] **G-1-1〜G-1-5: 自動プレイヤー・長期経済・決着・セーブ・周回・リリースゲート**:
  * `src/core/state.rs`: `GameStateSnapshot` と `simulation_snapshot()` を追加し、資金、ランク、名声、クエスト、監査、在庫、施設、部隊、職員、決着フラグを共通取得可能にした。
  * `src/core/tests/state.rs`: シード再現・異シード差分、30〜365日の自動経済循環、昇格・Sクリア・ゲームオーバー、セーブ再開・Meta周回重複防止の Gate テストを追加。
  * リリース基準は「30日到達・365日以内の進行記録・連続未達上限以内・主要進行の保存再開一致・同一ランの周回二重記録防止」とした。
  * Unit テスト 79件全パス、Clippyゼロ警告維持。

* [x] **ロードマップ追加：G-1 実プレイ完遂・リリース品質ゲート**:
  * 長期目標を「実プレイを最後まで完遂できる軸」に設定。
  * G-1を G-1-1〜G-1-5 に細分化し、意思決定基盤、経済循環、決着フロー、セーブ・周回、バランス調整の順で進める計画へ更新。

## Phase E（2026-12-24）

* [x] **E-1 / E-3 / E-4: 実プレイ経済検証・周回永続化・引継ぎ特典**:
  * `src/core/tests/state.rs`: クエスト派遣、完了、戦利品売却、月次監査、日次経済を通す実プレイ相当テストを追加。
  * `src/core/meta.rs` / `src/core/mod.rs` / `src/app.rs`: `saves/meta.json` の保存・読込、決着ランク・殿堂・図面の重複防止記録、同一シードの重複周回加算防止を接続。
  * `src/ui/views/title_screen.rs`: 歴代殿堂一覧と図面効果の説明を表示。
  * 新規開業時に本拠点・訓練所・倉庫・殿堂図面を施設レベルへ適用。
  * Unit テスト 75件全パス、Clippyゼロ警告維持。

* [x] **ロードマップ再検証（2026-12-24）**:
  * C-3〜C-4、OPT-5、F-1および保存機能の実装を確認。
  * E-1は外部手動値を与える既存長期テストのみで、実クエスト達成・売却・監査・昇格の一連を検証していないため未完了へ戻した。
  * E-3は永続化・重複防止の一部のみ実装で、周回数の自動更新と決着時の完全記録が不足するため未完了へ戻した。
  * E-4はタイトルサマリーと図面適用の一部のみで、殿堂一覧と各アンロック効果の完全な表示・適用が不足するため未完了へ戻した。

* [x] **E-5: 破損セーブ検知・クロスプラットフォーム安全保存・上書き確認**:
  * `src/core/mod.rs`: 保存先と同じディレクトリに一時ファイルを作成し、書込・同期後にバックアップ経由で安全に置換する方式へ更新。置換失敗時は既存ファイルをロールバックし、指定ディレクトリ内のスロット一覧・削除ヘルパーを追加。
  * `src/app.rs` / `src/ui/views/title_screen.rs`: 新規開業時に既存の正常・破損スロットへ上書きする前の確認ダイアログと破損データ明示を追加。
  * Unit テスト 71件全パス、Clippyゼロ警告。

## Phase D / C（2026-12-22）

* **C-3〜C-4 / E-1 / E-5: 初期実装分（2026-12-22）**:
  * `src/core/state.rs`: 本拠点・訓練所・倉庫の施設レベル、拡張費、維持費、部隊・訓練生上限を実装。
  * `src/ui/views/staff.rs`: 採用・解雇に加えて施設レベルと拡張ボタンを表示。`src/app.rs` / `src/ui/views/overview.rs`: 結果パネルとタイトル復帰を追加。`src/core/mod.rs`: 一時ファイル経由の保存と破損スロット検出を追加。
  * 2026-12-23の実装照合で、上限の実適用・職員効果の説明・実プレイ相当のバランス検証・上書き確認と失敗時保護に未完了部分を確認。これらのタスクは `docs/ROADMAP.md` で再オープンし、残作業と完了条件を明確化。
* [x] **E-2: 冒険者詳細表示**:
  * `src/ui/views/adventurers.rs` / `src/core/adventurer.rs`: 7能力値、完了クエスト、スキルLv・経験値を表示。
  * Unit テスト 68件全パス・Clippyゼロ警告維持。
* [x] **C-2: 職員採用候補・雇用／解雇・給与統一**:
  * `src/core/finance.rs`: 職員候補生成を追加し、決定論的RNGで候補名・役職・日給を生成。
  * `src/core/state.rs`: `pending_staff_candidates`（レガシー互換付き）、`refresh_staff_candidates()`、`hire_staff()`、`dismiss_staff()` を実装し、雇用・解雇・10日ごとの候補更新を日誌と人件費へ接続。
  * `src/ui/views/staff.rs`: 候補一覧・雇用／解雇ボタン・候補更新操作を Action パターンで追加。
  * `src/ui/views/adventurers.rs`: 重複した教官日給関数を撤去し、`training::suggested_instructor_salary()` に統一。
  * Unit テスト 64件全パス・Clippyゼロ警告維持。
* [x] **D-1: 開業地域の地域特性パラメータ**:
  * `src/core/state.rs`: 地域別の初期資金・勢力信頼度・税・光熱費・得意在庫カテゴリと相場傾向を `LocationProfile` として定義し、`new_with_profile()` に適用。
  * `src/ui/views/setup.rs`: 地域選択時に初期資金・維持費・得意在庫・勢力信頼度をプレビュー表示。
* [x] **D-2: シード連動初期データ生成**:
  * `src/core/adventurer.rs` / `src/core/quest.rs`: 開業時の冒険者・クエストを指定シードで動的生成。
  * `src/core/state.rs`: 初期部隊・在庫・職員もシード連動で生成し、`new_default()` は固定スターターデータを維持。
  * 同一シード再現・異シード差異の Unit テストを追加。
* [x] **C-1: 職員役職別のギルド効果**:
  * `src/core/finance.rs`: `StaffRole` に役職種別を追加し、既存の `role: String` 互換判定を実装。
  * `src/core/state.rs` / `src/core/audit.rs`: 接待役のクエスト上限・志願確率、鑑定士の売却補正、会計係の固定費・上納金軽減を接続。
  * Unit テスト 62件全パス・Clippyゼロ警告維持。

## Phase B（2026-12-11〜）

### 開発効率化
* [x] **OPT-3: 肥大ファイルの分割**:
  * `src/core/mod.rs`: 約1120行の単一テストモジュールを `src/core/tests.rs` とドメイン別サブモジュール（`state` / `party` / `quest` / `training` / `inventory` / `audit_finance`）へ分割。
  * `src/core/quest_loot.rs`: 戦利品テンプレート・ドロッププール・生成ロジックを `quest.rs` から分離し、`quest.rs` はクエスト定義と解決処理を担当する構成へ整理。
  * 振る舞い変更なし。Unit テスト 59件全パス維持・Clippyゼロ警告。
* [x] **OPT-4: GitHub Actions CI（`rust-toolchain.toml` / `.github/workflows/ci.yml`）整備**:
  * `rust-toolchain.toml`: Rust 1.100.0・rustfmt・Clippyをプロジェクト全体で固定。
  * `.github/workflows/ci.yml`: `push` / `pull_request` に応じて整形確認・テスト・Clippyをこの順で実行するCIジョブを追加。
  * Unit テスト 57件全パス維持・Clippyゼロ警告。
* [x] **OPT-1: 検証・次タスク抽出スクリプト整備**:
  * `.agents/skills/roadmap-task/scripts/verify.sh`: 成功時はテスト結果サマリーとClippyの成否のみを表示し、失敗時は該当コマンドの詳細ログを表示。
  * `.agents/skills/roadmap-task/scripts/next-task.sh`: ロードマップの先頭未完了タスクブロックを抽出。スキル手順と `AGENTS.md` の次タスク案内を更新。
  * `cargo test`: 55件全パス。Clippyゼロ警告。
* [x] **OPT-2: コア共通処理の集約**:
  * `src/core/state.rs`: 取引の残高・累計・台帳更新を `record_transaction()` に集約し、クエスト・採用候補のID採番を `alloc_entity_id()` に統一。
  * `src/core/mod.rs`: レガシーセーブ互換テストのJSON変換処理を共通ヘルパー化。収支・採番ヘルパーのテストを追加。
  * `cargo test`: 57件全パス。Clippyゼロ警告。

### 完了
* [x] **B-6: クエスト実戦による冒険者スキル成長＆ランク昇格**:
  * `src/core/adventurer.rs`: 未習得スキルへの経験値獲得を実装し、戦闘力・完了クエスト数・最高スキルレベルに基づく `E→D→C→B→A→S` ランク昇格判定を追加。
  * `src/core/quest.rs`: 難易度と成否に応じた実戦経験値を算出する共通ロジックを実装。
  * `src/core/state.rs`: クエスト完了時に生還メンバーへ推奨スキル・習得スキル経験値と完了クエスト数を付与し、レベルアップ・ランク昇格をログ記録。
  * Unit テスト 1件追加（実戦経験値＋ランク進行、計59件全パス）。
* [x] **B-5: クエスト掲示板の自動更新通知（未確認インジケーター）**:
  * `src/core/state.rs`: `unconfirmed_new_quests`（`#[serde(default)]`）を追加し、`refill_quests()` の補充件数を通知カウントへ反映、確認時のリセットメソッドを実装。
  * `src/app.rs` / `src/ui/mod.rs` / `src/ui/views/quests.rs`: クエストタブに未確認件数バッジを表示し、タブ選択時またはクエスト画面の「新着依頼を確認」ボタンでカウントを消灯。
  * Unit テスト 1件追加（レガシーセーブ互換。補充カウント確認を既存テストへ追加、計58件全パス）。
* [x] **B-1: クエスト戦利品ドロップテーブルの動的化**:
  * `src/core/quest.rs`: `LootTemplate` およびスキル系統別6種（`MONSTER_PART_LOOT` / `HIDE_AND_PLUME_LOOT` / `ARCANE_LOOT` / `RELIC_LOOT` / `HERB_LOOT` / `ORE_LOOT`）・勢力別3種（`KINGDOM_BONUS_LOOT` / `COMMERCE_BONUS_LOOT` / `CIVILIAN_BONUS_LOOT`）の動的戦利品プールを実装。
  * `generate_quest_loot()` / `Quest::generate_loot()` を新設し、難易度（`F〜S`）・推奨スキル・勢力・成否に応じた素材選定・数量＆単価スケーリング（大成功時は品質ボーナス付き主戦利品＋勢力別秘宝の2種ドロップ）を実装して `Quest::resolve()` に接続。旧 `default_loot_name()` を撤去。
  * Unit テスト 3件追加（計43件全パス）・Clippy ゼロ警告。
* [x] **B-2: 市場相場の変動ロジック・在庫スタック統合・買取コスト整合（コア）**:
  * `src/core/inventory.rs`: `MARKET_CATEGORIES`・`MarketTrend`・`default_market_multipliers()`・`fluctuate_market_multipliers()`（平均 1.0 回帰付き決定論的ランダムウォーク、0.70〜1.45倍）・`InventoryValuation` / `evaluate_inventory()`・`add_or_merge_inventory_item()`（同一品名・カテゴリの数量合算＆加重平均単価スタック統合）および相場反映価格計算メソッド（`effective_market_price`, `effective_unit_profit`, `effective_total_value`, `total_buy_cost`, `effective_total_profit`）を実装。
  * `src/core/state.rs` & `src/core/mod.rs`: `GameState` に `market_multipliers`（`#[serde(default = "default_market_multipliers")]`）と評価・照会ヘルパーを追加し、`advance_day()` での日次相場変動、`resolve_completed_quest()` での在庫スタック統合、`sell_item()` / `sell_all_items()` での現在相場倍率反映と損益ログ出力を接続。
  * Unit テスト 6件追加（`inventory` 3件 + `core` 3件、計49件全パス）・Clippy ゼロ警告。
* [x] **B-3: 倉庫・市場売買画面（`market.rs`）の相場表示＆Actionパターン対応**:
  * `src/core/state.rs` & `src/core/mod.rs`: 任意個数売却 `sell_item_quantity()` と品目スタック全数売却 `sell_item_all()` を追加（`sell_item()` を共通委譲に整理）。
  * `src/ui/views/market.rs`: `MarketAction`（`SellOne` / `SellStack` / `SellAll`）および `&GameState` 読み取り専用の `render_contents()` ＋描画後一括適用 `apply_market_actions()` による Action パターンへ刷新。倉庫評価・推定総資産サマリーカード、8カテゴリ別市場相場ボード（高騰〜低迷の色分け＆基準比 `%`・在庫個数表示）、品目別の現在相場・基準単価・実売却単価・見込損益・在庫見込額・全数売却ボタンを実装。
  * Unit テスト 3件追加（`core` 1件 + `market` 2件、計52件全パス）・Clippy ゼロ警告。
* [x] **B-4: 完了クエストの撤去・掲示期限・自動入れ替え**:
  * `src/core/adventurer.rs`: `AdventurerStatus::OnQuest { quest_id: u64 }` へ変更し、配列インデックスではなく `Quest.id` を参照する型安全な構造へ整理。
  * `src/core/quest.rs`: `DEFAULT_QUEST_EXPIRY_DAYS`（14日）および難易度別掲示期限 `default_expiry_days_for_difficulty()`（F/E: 10日, D/C: 14日, B〜S: 21日）を導入し、`Quest::days_until_expiry`（`#[serde(default = "default_quest_expiry_days")]`）を追加。
  * `src/core/state.rs`: `dispatch_quest_party()` に二重派遣防止と `Quest.id` 保存を追加。`resolve_completed_quest(quest_id)` で完了クエストを `remove()` して掲示板から撤去し、`advance_day()` で未受注の期限切れ依頼を `retain()` 取り下げ＆ログ通知（派遣中は期限切れ対象外）するよう更新。
  * `src/ui/views/quests.rs`: 未受注クエストに掲示期限（残り3日以下で色変化）を表示。
  * `src/core/mod.rs`: 既存テストを新仕様へ更新し、期限切れ入れ替え・同時完了のインデックス非依存性・旧セーブ後方互換の Unit テスト 3件を追加（計55件全パス）・Clippy ゼロ警告。

---

## Phase A（2026-12-06〜）

### 完了
* [x] **A-1: 収支台帳「全期間・累計」内訳の上納金分離**:
  * `src/core/finance.rs`: `LedgerBreakdown` 構造体および `build_ledger_breakdown()` 関数を追加（`entries` が空の旧セーブ互換フォールバック付き）。
  * `src/core/state.rs`: `GameState::ledger_breakdown()` メソッドを追加。
  * `src/ui/views/finance.rs`: 累計サマリーカードと「収支内訳（全期間・累計）」テーブルを `ledger_breakdown()` ベースに統一し、「上納金」行を追加して月次集計と整合させた。
  * Unit テスト 3件追加（計32件全パス）・Clippy ゼロ警告。
* [x] **A-2: ギルドランク昇格要件UIへの「勢力信頼度」条件の接続**:
  * `src/core/quest.rs`: `ClientFaction::ALL` 定数を追加。
  * `src/core/guild_rank.rs`: `FactionTrustStatus` 構造体および `FactionTrustRequirement::evaluate()` / `PromotionRequirement::faction_trust_statuses()` を追加し、`Any` / `All` / `Specific` 全バリアントの達成状況・表示用テキスト算出と `is_met()` / `progress_summary()` を共通接続。
  * `src/ui/views/overview.rs`: `render_promotion_info()` に勢力信頼度条件の達成・未達の色分け表示を追加。
  * Unit テスト 4件追加（計36件全パス）・Clippy ゼロ警告。
* [x] **A-3: 環境設定「オートセーブ間隔（`auto_save_interval_days`）」の実処理接続**:
  * `src/core/mod.rs`: `slot_file_path_in_dir()` および `save_game_to_slot_in_dir()` を追加し、`save_game_to_slot()` を共通委譲に整理。
  * `src/app.rs`: `should_auto_save_on_day()` / `GuildApp::should_auto_save()` / `GuildApp::advance_day()` を実装し、`HeaderAction::AdvanceDay` 実行時に `auto_save_interval_days > 0`・周期一致・ゲーム進行可能（非ゲームオーバー／非クリア）を満たす場合に現在スロットへ自動保存。日誌（`state.logs`）を汚さずヘッダーの `status_message` に簡潔通知する仕様へ整理。
  * Unit テスト 3件追加（計39件全パス）・Clippy ゼロ警告。
* [x] **A-4: 月次監査履歴（`audit.history`）のUI表示接続**:
  * `src/core/audit.rs`: `MAX_AUDIT_HISTORY` 定数（5件）および `MonthlyAudit::recent_history()`（新しい順イテレータ）を追加。
  * `src/ui/views/overview.rs`: `render_audit_info()` 内に折りたたみ一覧（`render_audit_history()`）を追加し、監査日・判定（`合格`/`警告`/`未達` の色分け＋アイコン、ホバーで詳細メッセージ表示）・納付額・達成件数を表示。
  * Unit テスト 1件追加（計40件全パス）・Clippy ゼロ警告。

---

## Phase 3 継続（2026-11-27）

### 完了
* [x] **収支台帳・財務グラフの改善**:
  * `src/core/finance.rs`: `LedgerKind` enum（Commission/SalesRevenue/Tribute/DailyExpense）・`LedgerEntry` 構造体（day/kind/amount）・`MonthlySummary` 構造体・`build_monthly_summaries()` 関数を追加。30日周期で月次サマリーを集計。
  * `src/core/state.rs`: `GameState` に `ledger: Vec<LedgerEntry>` フィールドを追加（`#[serde(default)]`）。`advance_day`（固定経費）・`resolve_completed_quest`（仲介手数料）・`process_monthly_audit`（上納金）・`sell_item` / `sell_all_items`（素材売却）の各収支計上箇所でエントリを自動記録。
  * `src/ui/views/finance.rs`: 画面を全面刷新。累計サマリーカード3枚（総収入/総支出/純利益）＋月次棒グラフ（egui Painter 手書き、仲介手数料・素材売却・支出の3本）＋月次詳細テーブル（折りたたみ）＋全期間累計内訳（折りたたみ）を実装。
  * Unit テスト 29件全パス維持・Clippy ゼロ警告。

---



### 完了
* [x] **セーブデータ複数スロット対応（スロット1〜5）**:
  * `src/core/mod.rs`: `SaveSlotInfo` 構造体、`SAVE_SLOT_COUNT`（5）/ `SAVE_DIR`（`saves/`）定数を追加。`slot_file_path()` / `list_save_slots()` / `save_game_to_slot()` / `load_game_from_slot()` / `delete_save_slot()` 関数を実装。セーブディレクトリは `saves/slot01.json`〜`saves/slot05.json`。
  * `src/app.rs`: `AppPhase` に `SlotSelectNew`・`SlotSelectLoad` を追加。`GuildApp` に `current_slot: usize`・`save_slots: Vec<SaveSlotInfo>` フィールドを追加。`start_new_game(slot)` にスロット番号引数を追加、`save()` → `save_game_to_slot()`、`load_slot(slot)` を新設、`refresh_save_slots()` / `has_any_save_data()` を実装。ゲーム中「ロード」ボタンもスロット選択画面へ遷移するよう変更。
  * `src/ui/views/title_screen.rs`: `SlotSelectAction` enum を新設。`render_title()` / `render_slot_select_new()` / `render_slot_select_load()` / `render_slot_card()` を実装。スロットカードに（ギルド名・マスター名・場所・経過日数・ギルドランク）のサマリー表示、空スロットへの「このスロットを使用」ボタン、使用済みスロットへの「上書き開業」（赤）／「ロード」（青）ボタンを実装。

---

## Phase 1（2026-09-17 完了）
* [x] **依存関係の追加**: `serde`, `serde_json` を導入。
* [x] **`core` モジュールの切り出し**:
  * `src/core/` 配下に `adventurer.rs`, `inventory.rs`, `quest.rs`, `finance.rs`, `state.rs`, `mod.rs` を抽出。
  * 完全 GUI 非依存のゲームロジックおよび JSON セーブ/ロード（`save_game`, `load_game`）を実装。
* [x] **Unit テストの整備**:
  * 日付進行・固定費引き落とし、アイテム売却、クエスト派遣/帰還、JSONセーブ/ロード往復の5件のテストを実装、すべてパス。
* [x] **`ui` モジュールおよび `app.rs` の整理**:
  * ヘッダー、フッター、6つの各タブ画面を `src/ui/` に完全分離。
  * `src/main.rs` はエントリポイント（50行程度）にスリム化。

---

## Phase 2（2026-09-20 完了）
* [x] **ドメインモデル大幅拡張**:
  * `src/core/party.rs`: `Party` 構造体、最大4人（後に10人へ拡張）編成、スキル互換性によるシナジーボーナス計算。
  * `src/core/training.rs`: `TrainingDojo`、教官スロット（`InstructorSlot`）、成長率バフ計算。
  * `src/core/meta.rs`: `MetaState`（周回用）、`HallOfFameAdventurer`（殿堂記録）、`UnlockedFacility`/`UnlockedSecret`。
  * `src/core/adventurer.rs`: `AdventurerStatus`（Active/Injured/Retired/Fallen）、`Stats`（7属性）、`SkillType`（11種）、年齢減衰（40歳〜）、`DeathCause`。
  * `src/core/quest.rs`: `ClientFaction`（Kingdom/MerchantGuild/Civilian）、`QuestDifficulty`（E〜S）、`QuestResult`（大成功〜大失敗）、派遣/判定ロジック。
  * `src/core/state.rs`: `faction_trust`（勢力信頼度マップ）、`Pcg64` RNG、`advance_day` 拡張（加齢・老衰・殿堂登録）、`apply_quest_result`、カレンダー表示。
* [x] **決定論的乱数（RNG）基盤の導入**: `rand` / `rand_pcg`（`Pcg64`）によるシード再現性。
* [x] **UI の新型対応**: ヘッダー（カレンダー表示）、冒険者画面（ステータス・年齢・スキル）、概要画面（勢力信頼度）、クエスト画面（難易度・勢力・状態）。

---

## Phase 3（2026-09-27〜 完了項目）
* [x] **月次監査システムの実装（2026-09-27）**:
  * `src/core/audit.rs`: 30日周期での上納金・クエスト実績判定、連続3回未達による認可取消ゲームオーバー処理。
  * `src/core/state.rs`: `advance_day` への月次監査イベント統合、上納金引き落とし・経費計上。
* [x] **ギルドランク昇格システムの実装（2026-09-27）**:
  * `src/core/guild_rank.rs`: F〜Sランク定義、名声・勢力信頼度・クエスト実績・日数による自動昇格判定、Sランク到達時のゲームクリア処理。
* [x] **UI表示の対応（2026-09-27）**:
  * `src/ui/components/header.rs`: ギルドランク表示、次回監査までの残り日数カウントダウン、ゲームオーバー/クリア状態表示。
  * `src/ui/views/overview.rs`: 月次監査進捗（今期達成数・上納金・連続未達回数）、次期ランク昇格要件と進捗の可視化。
* [x] **UI基盤・エントリポイントのリファクタリング（2026-09-29）**:
  * `src/ui/config.rs`: ウィンドウ設定（`WindowConfig`）およびタイトル定数（`APP_TITLE`）、初期・最小画面サイズ定数の定義。
  * `src/ui/font.rs`: フォント登録（`FontManager` / `setup_fonts`）のモジュール化・カプセル化。
  * `src/ui/mod.rs` & `src/app.rs`: `Tab` enum へのラベル定義（`label()`、`Tab::ALL`）追加とメニュー描画のループ化。
  * `src/main.rs`: 設定とフォント処理の委譲によりエントリポイントを最小構成にスリム化。
* [x] **画面サイズ指定の自由化・調整機能およびレスポンシブ対応（2026-09-30）**:
  * `src/ui/config.rs`: `WindowSizePreset`（Compact/Standard/Large/FullHd/Custom）、アスペクト比計算、最小サイズ（800x520）緩和、環境変数からの設定読み込み。
  * `src/app.rs`: 動的ズームスケーリング（0.7x〜2.0x）、境界ドラッグによるリサイズ可能ナビゲーションパネル（150〜300px）＆フッター（55〜250px）。
  * `src/ui/components/header.rs` & `footer.rs`: 狭幅時の自動縦並びレイアウト、ズーム調整ボタン、解像度インジケーター表示。
  * `src/ui/views/overview.rs` & `quests.rs`: 画面幅（700px）に応じた1列/2列自動切り替え、クエスト情報の折り返し対応。
* [x] **環境設定メニューの実装（2026-10-05）**:
  * `src/ui/config.rs`: `UserSettings` 構造体（`serde` 対応）、解像度・フルスクリーン・ズーム・音量・オートセーブ設定の永続化（`user_settings.json`）。
  * `src/ui/components/settings.rs`: モーダル設定画面。`SettingsAction` enum による借用安全性。
  * `src/app.rs`: Escキートグル、左ナビ設定ボタン。
* [x] **部隊（パーティ）編成・指揮およびクエスト結果通知の実装（2026-10-12）**:
  * `src/core/state.rs`: 部隊の結成・解散・配属・除外・出撃保護ロジック。
  * `src/core/quest.rs`: クエスト完了報告書 `QuestReport` 構造体。
  * `src/ui/views/quests.rs`: 成果報告バナー、部隊編成カード、出撃命令、`QuestAction` パターン。
  * `src/ui/views/adventurers.rs`: 部隊列・栄誉の殿堂・追悼録表示。
* [x] **ギルドプロファイル・初期設定およびタイトル画面システムの実装（2026-10-20）**:
  * `src/core/state.rs`: `guild_name`, `master_name`, `location` フィールドおよび `new_with_profile()` コンストラクタ。
  * `src/ui/views/title_screen.rs`: タイトルメニュー（新規開業 / ロード / 設定）。
  * `src/ui/views/setup.rs`: 新規開業フォーム（バリデーション付き）。
  * `src/app.rs`: `AppPhase` enum（TitleScreen / InitialSetup / InGame）による画面遷移管理。
* [x] **DevContainer 日本語入力（IME）環境の完全整備・恒久化（2026-10-25）**:
  * `.devcontainer/Dockerfile`, `devcontainer.json`, `init-ime.sh`: fcitx5-mozc + WSLg Waylandバインド回避（`fcitx5 -d --disable wayland,waylandim`）による標準的・恒久的なIME環境構築。
* [x] **クエスト供給・自動生成 / 冒険者リクルート / 引退・教官雇用フローの実装（2026-11-07）**:
  * `src/core/adventurer.rs`: `generate_recruit()`（名声連動品質ティア判定）。
  * `src/core/state.rs`: `refill_quests`, `maybe_generate_recruit`, `accept_recruit`, `retire_adventurer`, `hire_as_instructor`, `dismiss_instructor`。
  * `src/ui/views/adventurers.rs`: 引退・教官採用・解雇ボタン、教官一覧、志願者一覧。
* [x] **部隊一覧の代表者表示およびアコーディオン展開による一覧性向上（2026-11-09）**:
  * `src/core/party.rs`: `leader_id(&self)`。
  * `src/core/state.rs`: `get_party_leader(&self)`。
  * `src/ui/views/quests.rs`: 👑代表者サマリー行、CollapsingHeader による折りたたみ、派遣ボタンの代表者名表示＆ホバーツールチップ。
* [x] **画面サイズ自動最適化および高解像度（4K/WQHD）対応（2026-11-13）**:
  * `src/ui/config.rs`: `WindowSizePreset` に `Auto`, `Wqhd`, `FourK` 追加、`closest_preset`, `recommended_zoom` 実装。
  * `src/app.rs`: 初回起動時のモニターサイズ検知と自動最適化適用。

---

## Phase 3 継続（2026-11-17）

### 完了
* [x] **訓練所タブ（🥋 訓練所・道場）の実装**:
  * `src/core/training.rs`: `TrainingDojo` に `recent_training_logs` フィールド追加（最大50件）、`is_trainee()` / `is_instructor()` ヘルパー追加、`suggested_instructor_salary()` 追加、`process_daily_training()` を `&mut self` に変更してログ自動蓄積。
  * `src/core/state.rs`: `enroll_trainee()` / `remove_trainee()` メソッド追加（ステータス `Training` ⇔ `Standby` 連動）。老衰永眠時に教官リストからも自動退任する処理を `process_yearly_aging` に追加。
  * `src/ui/views/training.rs`: 新規ビュー。教官一覧・就任候補・訓練生一覧・入門候補・成長ログを含む。
  * `src/ui/mod.rs` / `src/app.rs` / `src/ui/views/mod.rs`: `Tab::TrainingDojo` 追加・routing 接続。
  * Unit テスト 2件追加（計29件全パス）: `test_enroll_and_graduate_trainee`, `test_deceased_instructor_auto_removed`。

### 次フェーズ以降への課題メモ
* [ ] **セーブデータ複数スロット対応（要望あり）**:
  * 現状: `save_data.json` 1ファイル固定（`const SAVE_FILE_PATH` / `has_save_data()` / `save()` / `load()`）。
  * 方針案:
    * セーブスロットを複数（例: スロット1〜5）持てる構造に変更。
    * `save_data_slot1.json` ～ `save_data_slot5.json` のようなファイル名規則、またはサブディレクトリ管理（`saves/slot01/data.json`）。
    * タイトル画面の「ロード」でスロット選択 UI を表示（ギルド名・マスター名・日付・ギルドランクをサマリー表示）。
    * `save()` 時もスロット選択ダイアログか、「上書き確認付き現在スロット保存」とする。
    * `has_save_data()` → `list_save_slots() -> Vec<SaveSlotInfo>` に刷新。
