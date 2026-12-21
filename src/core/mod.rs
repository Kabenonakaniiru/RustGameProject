pub mod adventurer;
pub mod audit;
pub mod finance;
pub mod guild_rank;
pub mod inventory;
pub mod meta;
pub mod party;
pub mod quest;
pub mod state;
pub mod training;

pub use adventurer::{Adventurer, AdventurerStatus, DeathCause, Skill, SkillType, Stats};
pub use audit::{
    AUDIT_PERIOD_DAYS, AuditReport, AuditResult, MAX_CONSECUTIVE_FAILURES, MonthlyAudit,
};
pub use finance::Staff;
pub use guild_rank::{
    FactionTrustRequirement, FactionTrustStatus, GuildRank, PromotionRequirement,
};
pub use inventory::{InventoryItem, InventoryValuation, MarketTrend};
pub use meta::{HallOfFameAdventurer, MetaState};
pub use party::{MAX_PARTY_MEMBERS, Party};
pub use quest::{
    ClientFaction, Quest, QuestDifficulty, QuestOutcomeType, QuestReport, QuestResolution,
};
pub use state::GameState;
pub use training::{Instructor, TrainingDojo};

use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

/// セーブスロットの定数
pub const SAVE_SLOT_COUNT: usize = 5;
pub const SAVE_DIR: &str = "saves";

/// セーブスロットのサマリー情報（タイトル画面での一覧表示用）
#[derive(Debug, Clone)]
pub struct SaveSlotInfo {
    pub slot: usize,       // スロット番号 (1〜5)
    pub file_path: String, // ファイルパス
    pub guild_name: String,
    pub master_name: String,
    pub location: String,
    pub day: u32,
    pub guild_rank: String,
}

/// 指定ディレクトリ内のスロットファイルパスを返す
#[must_use]
pub fn slot_file_path_in_dir(dir: impl AsRef<Path>, slot: usize) -> std::path::PathBuf {
    dir.as_ref().join(format!("slot{slot:02}.json"))
}

/// 指定スロット番号のセーブファイルパスを返す
#[must_use]
pub fn slot_file_path(slot: usize) -> String {
    format!("{SAVE_DIR}/slot{slot:02}.json")
}

/// 全スロットのセーブ情報一覧を返す（空スロットは除外）
#[must_use]
pub fn list_save_slots() -> Vec<SaveSlotInfo> {
    let mut slots = Vec::new();
    for slot in 1..=SAVE_SLOT_COUNT {
        let path = slot_file_path(slot);
        if let Ok(state) = load_game(&path) {
            slots.push(SaveSlotInfo {
                slot,
                file_path: path,
                guild_name: state.guild_name.clone(),
                master_name: state.master_name.clone(),
                location: state.location.clone(),
                day: state.day,
                guild_rank: format!("{:?}", state.guild_rank),
            });
        }
    }
    slots
}

/// ゲーム状態を指定ディレクトリ内の指定スロット番号に JSON として保存
pub fn save_game_to_slot_in_dir(
    state: &GameState,
    slot: usize,
    dir: impl AsRef<Path>,
) -> Result<(), std::io::Error> {
    let dir = dir.as_ref();
    std::fs::create_dir_all(dir)?;
    let path = slot_file_path_in_dir(dir, slot);
    save_game(state, &path)
}

/// ゲーム状態を指定スロット番号に JSON として保存
pub fn save_game_to_slot(state: &GameState, slot: usize) -> Result<(), std::io::Error> {
    save_game_to_slot_in_dir(state, slot, SAVE_DIR)
}

/// 指定スロット番号から JSON を読み込み
pub fn load_game_from_slot(slot: usize) -> Result<GameState, std::io::Error> {
    let path = slot_file_path(slot);
    load_game(&path)
}

/// 指定スロットのセーブファイルを削除
pub fn delete_save_slot(slot: usize) -> Result<(), std::io::Error> {
    let path = slot_file_path(slot);
    if Path::new(&path).exists() {
        std::fs::remove_file(&path)?;
    }
    Ok(())
}

/// ゲーム状態を指定パスに JSON として保存
pub fn save_game(state: &GameState, path: impl AsRef<Path>) -> Result<(), std::io::Error> {
    let file = File::create(path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, state).map_err(std::io::Error::other)?;
    Ok(())
}

/// 指定パスの JSON からゲーム状態を読み込み
pub fn load_game(path: impl AsRef<Path>) -> Result<GameState, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let state = serde_json::from_reader(reader).map_err(std::io::Error::other)?;
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deserialize_legacy_save(
        state: &GameState,
        update_json: impl FnOnce(&mut serde_json::Value),
    ) -> GameState {
        let mut value = serde_json::to_value(state).expect("Should serialize");
        update_json(&mut value);
        let legacy_json = serde_json::to_string(&value).expect("Should re-serialize");
        serde_json::from_str(&legacy_json).expect("Should deserialize legacy save")
    }

    #[test]
    fn test_advance_day_expenses() {
        let mut state = GameState::new_default();
        let initial_gold = state.gold;
        let expenses = state.daily_total_expenses();

        state.advance_day();

        assert_eq!(state.day, 2);
        assert_eq!(state.gold, initial_gold - expenses);
        assert_eq!(state.total_expenses, expenses);
    }

    #[test]
    fn test_entity_id_allocator_returns_unique_sequential_ids() {
        let mut state = GameState::new_default();

        assert_eq!(state.alloc_entity_id(), 100);
        assert_eq!(state.alloc_entity_id(), 101);
        assert_eq!(state.next_entity_id, 102);
    }

    #[test]
    fn test_sell_single_and_all_items() {
        let mut state = GameState::new_default();
        let initial_gold = state.gold;
        let target_item = state.inventory[0].clone();
        let initial_count = target_item.count;

        let revenue = state.sell_item(0).expect("Item should exist");
        assert_eq!(revenue, target_item.market_price);
        assert_eq!(state.gold, initial_gold + revenue);
        assert_eq!(state.inventory[0].count, initial_count - 1);

        let total_earn = state.sell_all_items();
        assert!(total_earn > 0);
        assert!(state.inventory.is_empty());
    }

    #[test]
    fn test_party_max_10_members_and_synergy() {
        let state = GameState::new_default();
        let mut large_party = Party::new(10, "大遠征隊");

        // 冒険者を11人用意して追加を試みる
        for i in 1..=10 {
            assert!(large_party.add_member(i).is_ok());
        }
        assert_eq!(large_party.member_ids.len(), MAX_PARTY_MEMBERS);

        // 11人目は上限オーバーでエラー
        assert!(large_party.add_member(11).is_err());

        // 統率スキル持ち（アレン: id 1, leadership 15, Tactics Lv2）がいる場合といない場合のシナジー比較
        let synergy_with_leader = large_party.calculate_effective_synergy(&state.adventurers);

        // アレンを除外した場合（統率不足で烏合の衆ペナルティ）
        large_party.remove_member(1);
        let synergy_without_leader = large_party.calculate_effective_synergy(&state.adventurers);

        // 指揮官がいる方が実効連携値が高い
        assert!(synergy_with_leader > synergy_without_leader);
    }

    #[test]
    fn test_quest_dispatch_and_party_resolution() {
        let mut state = GameState::new_default();

        // クエスト1（id=1, 所要1日）にパーティ1（第一遊撃小隊）を派遣
        let quest_id = state.quests[0].id;
        let initial_quest_count = state.quests.len();
        let res = state.dispatch_quest_party(0, 1);
        assert!(res.is_ok());

        assert!(state.quests[0].is_dispatched);
        assert_eq!(state.quests[0].days_remaining, 1);
        assert_eq!(
            state.adventurers[0].status,
            AdventurerStatus::OnQuest { quest_id }
        );
        // 既に派遣中のクエストへの二重派遣は拒否される
        assert!(state.dispatch_quest_party(0, 1).is_err());

        // 1日経過 -> クエスト完了・報酬精算・掲示板から撤去
        state.advance_day();

        assert_eq!(state.quests.len(), initial_quest_count - 1);
        assert!(state.quests.iter().all(|q| q.id != quest_id));
        // クエスト完了後、メンバーは待機中に復帰
        assert_eq!(state.adventurers[0].status, AdventurerStatus::Standby);
        // 報酬手数料により所持金がプラス（経費引き落とし後でも十分補填）
        assert!(state.total_commission > 0);
        assert!(state.reputation > 45); // 名声獲得
        let allen = &state.adventurers[0];
        assert_eq!(allen.completed_quests, 1);
        let sword_skill = allen
            .skills
            .iter()
            .find(|skill| skill.skill_type == adventurer::SkillType::Swordsmanship)
            .expect("アレンは剣術を習得しているべき");
        assert!(sword_skill.exp > 0, "クエスト達成で剣術経験値が増えるべき");
    }

    #[test]
    fn test_adventurer_rank_progression_by_quest_metrics() {
        let mut adventurer = adventurer::Adventurer::new(
            900,
            "成長テスト",
            "E",
            20,
            80,
            adventurer::Stats::new(400, 80, 60, 50, 50, 20, 15),
            vec![adventurer::Skill::new(
                adventurer::SkillType::Swordsmanship,
                3,
            )],
        );

        adventurer.completed_quests = 2;
        assert_eq!(
            adventurer.update_rank_by_progress(),
            Some(("E".to_string(), "D".to_string()))
        );

        adventurer.completed_quests = 5;
        adventurer.gain_skill_exp(adventurer::SkillType::Swordsmanship, 400);
        assert_eq!(
            adventurer.update_rank_by_progress(),
            Some(("D".to_string(), "C".to_string()))
        );
    }

    #[test]
    fn test_training_dojo_instructor_mentorship() {
        let mut state = GameState::new_default();

        // アレン（剣術Lv4）を引退させ、教官として道場に配置
        let mut retired_allen = state.adventurers[0].clone();
        retired_allen.status = AdventurerStatus::Retired;
        let instructor = Instructor::from_retired_adventurer(&retired_allen, 50);
        assert_eq!(instructor.specialty_skill, SkillType::Swordsmanship);
        state.training_dojo.add_instructor(instructor);

        // 新人クルト（id 5）を訓練生として道場に登録
        assert!(state.training_dojo.enroll_trainee(5).is_ok());

        let kuruto_initial_sword_lvl = state.adventurers[4].skill_level(SkillType::Swordsmanship);
        assert_eq!(kuruto_initial_sword_lvl, 0); // 初期は剣術なし

        // 1日進める（道場での日次修練が実行される）
        state.advance_day();

        // クルトが教官から剣術の指導を受け、スキルを新規習得
        assert!(state.adventurers[4].skill_level(SkillType::Swordsmanship) >= 1);
    }

    #[test]
    fn test_enroll_and_graduate_trainee() {
        let mut state = GameState::new_default();

        // クルト（id=5, 待機中）を訓練生に登録
        let trainee_id = state.adventurers[4].id;
        assert!(state.enroll_trainee(trainee_id).is_ok());

        // ステータスが Training に変わっていること
        assert!(matches!(
            state.adventurers[4].status,
            AdventurerStatus::Training
        ));
        // 訓練所の trainee_ids に含まれること
        assert!(state.training_dojo.is_trainee(trainee_id));

        // 重複登録は失敗
        assert!(state.enroll_trainee(trainee_id).is_err());

        // 卒業で待機中に戻る
        assert!(state.remove_trainee(trainee_id).is_ok());
        assert!(matches!(
            state.adventurers[4].status,
            AdventurerStatus::Standby
        ));
        assert!(!state.training_dojo.is_trainee(trainee_id));
    }

    #[test]
    fn test_deceased_instructor_auto_removed() {
        let mut state = GameState::new_default();

        // エレナ（index=1）を引退させ教官として雇用
        let elena_id = state.adventurers[1].id;
        state.adventurers[1].status = AdventurerStatus::Retired;
        state
            .hire_as_instructor(elena_id, 50)
            .expect("教官採用に成功するべき");
        assert!(state.training_dojo.is_instructor(elena_id));

        // 寿命を次の advance_day() で超えるよう設定
        state.adventurers[1].age = 81;
        state.adventurers[1].natural_lifespan = 82;
        for _ in 0..364 {
            state.day += 1;
        }
        state.advance_day(); // 82歳到達 → 老衰永眠

        // 教官リストから自動除外されること
        assert!(!state.training_dojo.is_instructor(elena_id));
    }

    #[test]
    fn test_aging_and_lifespan_death() {
        let mut state = GameState::new_default();
        let initial_str = state.adventurers[0].stats.strength;

        // 冒険者の年齢を44歳に引き上げ
        state.adventurers[0].age = 44;

        // 364日進める（まだ年を越さない）
        for _ in 0..364 {
            state.day += 1;
        }
        // 365日目に advance_day()
        state.advance_day();

        // 45歳に加齢し、身体能力の減衰が始まる
        assert_eq!(state.adventurers[0].age, 45);
        assert!(state.adventurers[0].stats.strength <= initial_str);

        // 寿命に到達した冒険者の老衰永眠テスト
        state.adventurers[1].age = 81;
        state.adventurers[1].natural_lifespan = 82;

        // 次の年の境界まで進める
        for _ in 0..364 {
            state.day += 1;
        }
        state.advance_day();

        // 82歳に達して老衰永眠となり、殿堂（Hall of Fame）に登録される
        assert!(matches!(
            state.adventurers[1].status,
            AdventurerStatus::Fallen {
                cause: DeathCause::NaturalDeath,
                ..
            }
        ));
        assert!(!state.hall_of_fame.is_empty());
        assert_eq!(state.hall_of_fame[0].name, "エレナ");
    }

    #[test]
    fn test_quest_auto_refill() {
        let mut state = GameState::new_default();
        // 初期クエスト数を確認（5件）
        let initial_quest_count = state.quests.len();
        assert_eq!(initial_quest_count, 5);

        // 全クエストをクリア
        state.quests.clear();
        assert!(state.quests.is_empty());

        // day を5の倍数より少し前にセット（day=6にして次の補充タイミングはday=10）
        state.day = 6;

        // 3日進める（day=7,8,9 → まだ補充なし）
        for _ in 0..3 {
            state.advance_day();
        }
        assert!(state.quests.is_empty(), "day=9時点ではまだ補充されないべき");

        // day=10 → 10 % 5 == 0 で補充が実行される
        state.advance_day();
        assert!(!state.quests.is_empty(), "クエストが補充されるべき");
        assert_eq!(
            state.unconfirmed_new_quests,
            state.quests.len() as u32,
            "補充件数ぶん未確認カウントが増加するべき"
        );
        state.acknowledge_new_quests();
        assert_eq!(
            state.unconfirmed_new_quests, 0,
            "確認後は未確認が0になるべき"
        );
    }

    #[test]
    fn test_unconfirmed_new_quests_serde_backward_compatibility() {
        let state = GameState::new_default();
        let loaded = deserialize_legacy_save(&state, |value| {
            value
                .as_object_mut()
                .expect("GameState JSON should be object")
                .remove("unconfirmed_new_quests");
        });
        assert_eq!(loaded.unconfirmed_new_quests, 0);
    }

    #[test]
    fn test_recruit_generation_and_acceptance() {
        let mut state = GameState::new_default();
        let initial_adv_count = state.adventurers.len();

        // 名声を高めて志願者確率を最大化
        state.reputation = 200;

        // 7日進める（7日目に maybe_generate_recruit が実行）
        for _ in 0..7 {
            state.advance_day();
        }

        // pending_recruits の状態に応じてテスト
        let recruits_len = state.pending_recruits.len();

        if recruits_len > 0 {
            let recruit_name = state.pending_recruits[0].name.clone();
            state.accept_recruit(0).expect("採用に成功するべき");
            assert_eq!(state.adventurers.len(), initial_adv_count + 1);
            assert!(
                state
                    .adventurers
                    .last()
                    .is_some_and(|a| a.name == recruit_name)
            );

            if !state.pending_recruits.is_empty() {
                let prev_len = state.pending_recruits.len();
                state.decline_recruit(0).expect("見送りに成功するべき");
                assert_eq!(state.pending_recruits.len(), prev_len - 1);
            }
        }
        // 範囲外インデックスへの採用はエラー
        assert!(state.accept_recruit(999).is_err());
    }

    #[test]
    fn test_retire_and_hire_as_instructor() {
        let mut state = GameState::new_default();

        // アレン（ID 1）を引退させる
        assert!(state.retire_adventurer(1).is_ok());
        let allen = state.adventurers.iter().find(|a| a.id == 1).unwrap();
        assert_eq!(allen.status, AdventurerStatus::Retired);

        // 引退済みの冒険者を再引退しようとするとエラー
        assert!(state.retire_adventurer(1).is_err());

        // 教官として雇用
        assert!(state.hire_as_instructor(1, 50).is_ok());
        assert_eq!(state.training_dojo.instructors.len(), 1);
        assert_eq!(state.training_dojo.instructors[0].adventurer_id, Some(1));

        // 重複雇用不可
        assert!(state.hire_as_instructor(1, 50).is_err());

        // 未引退の冒険者は教官にできない（エレナ ID 2）
        assert!(state.hire_as_instructor(2, 50).is_err());

        // 教官解雇
        assert!(state.dismiss_instructor(1).is_ok());
        assert!(state.training_dojo.instructors.is_empty());
    }

    #[test]
    fn test_save_and_load_roundtrip() {
        let mut state = GameState::new_default();
        state.day = 120;
        state.gold = 77777;
        state.reputation = 150;
        state.add_log("セーブデータ検証ログ");

        let temp_dir = std::env::temp_dir();
        let temp_file = temp_dir.join("test_save_game_data.json");

        save_game(&state, &temp_file).expect("Save should succeed");
        let loaded = load_game(&temp_file).expect("Load should succeed");

        assert_eq!(state.guild_name, loaded.guild_name);
        assert_eq!(state.master_name, loaded.master_name);
        assert_eq!(state.location, loaded.location);
        assert_eq!(state.day, loaded.day);
        assert_eq!(state.gold, loaded.gold);
        assert_eq!(state.guild_rank, loaded.guild_rank);
        assert_eq!(state.reputation, loaded.reputation);
        assert_eq!(state.adventurers.len(), loaded.adventurers.len());
        assert_eq!(state.parties.len(), loaded.parties.len());
        assert_eq!(state.faction_trust, loaded.faction_trust);
        assert_eq!(state.logs, loaded.logs);

        let _ = std::fs::remove_file(temp_file);
    }

    #[test]
    fn test_game_state_profile_initialization() {
        // デフォルト初期化
        let default_state = GameState::new_default();
        assert_eq!(default_state.guild_name, "冒険者ギルド");
        assert_eq!(default_state.master_name, "ギルドマスター");
        assert_eq!(default_state.location, "王都");
        assert_eq!(default_state.rng_seed, 42);

        // プロファイル指定初期化
        let custom_state =
            GameState::new_with_profile("蒼穹の冒険者ギルド", "アシュレイ", "港町", 12345);
        assert_eq!(custom_state.guild_name, "蒼穹の冒険者ギルド");
        assert_eq!(custom_state.master_name, "アシュレイ");
        assert_eq!(custom_state.location, "港町");
        assert_eq!(custom_state.rng_seed, 12345);
        assert!(
            custom_state
                .logs
                .iter()
                .any(|l| l.contains("蒼穹の冒険者ギルド") && l.contains("港町"))
        );
        assert!(custom_state.logs.iter().any(|l| l.contains("アシュレイ")));
    }

    #[test]
    fn test_monthly_audit_pass_and_game_over() {
        let mut state = GameState::new_default();
        state.gold = 10000; // 30日間の固定費（145G/日）を支払える十分な資金
        // Fランク: 月次上納金 100G, クエスト完了要件 1件
        assert_eq!(state.guild_rank, GuildRank::F);
        assert_eq!(state.guild_rank.monthly_tribute(), 100);
        assert_eq!(state.guild_rank.monthly_quest_requirement(), 1);

        // 1件クエストを完了させる（記録）
        state.audit.record_quest_completion();

        // 30日進める
        for _ in 0..29 {
            state.advance_day();
        }
        assert_eq!(state.day, 30);
        assert_eq!(state.audit.consecutive_failures, 0);
        // 30日目の監査で上納金100Gが引き落とされている（日次経費引き落としも加味）
        assert_eq!(state.audit.last_audit_day, 30);
        assert_eq!(state.audit.history.len(), 1);
        assert_eq!(state.audit.history[0].result, AuditResult::Pass);

        // 今度はクエスト完了数0件、資金も0Gにして3回連続未達にさせる
        state.gold = 0;
        // 60日目（1回目未達）
        for _ in 0..30 {
            state.advance_day();
        }
        assert_eq!(state.audit.consecutive_failures, 1);
        assert!(!state.game_over);

        // 90日目（2回目未達）
        for _ in 0..30 {
            state.advance_day();
        }
        assert_eq!(state.audit.consecutive_failures, 2);
        assert!(!state.game_over);

        // 120日目（3回目未達 → ゲームオーバー）
        for _ in 0..30 {
            state.advance_day();
        }
        assert_eq!(state.audit.consecutive_failures, 3);
        assert!(state.game_over);
    }

    #[test]
    fn test_guild_rank_promotion() {
        let mut state = GameState::new_default();
        assert_eq!(state.guild_rank, GuildRank::F);

        // Eランク昇格条件: 名声50, クエスト累計5件, 経過日数15日, 信頼度いずれか15以上
        state.reputation = 60;
        state.total_quests_completed = 6;
        state.faction_trust.insert(ClientFaction::Kingdom, 20);

        // まだ15日未満なので昇格しない
        state.check_promotion();
        assert_eq!(state.guild_rank, GuildRank::F);

        // 15日目まで進める
        for _ in 0..14 {
            state.advance_day();
        }
        // 15日目の advance_day で昇格チェックが自動発火
        assert_eq!(state.guild_rank, GuildRank::E);
    }

    #[test]
    fn test_party_management_and_quest_report() {
        let mut state = GameState::new_default();

        // 1. 新部隊を結成
        let new_party_id = state
            .create_party("第二精鋭分隊")
            .expect("Party creation should succeed");
        assert_eq!(state.parties.len(), 2);
        assert_eq!(state.parties[1].id, new_party_id);
        assert_eq!(state.parties[1].name, "第二精鋭分隊");

        // 2. 待機中冒険者（ID 5: クルト）を配属
        assert!(state.parties[1].member_ids.is_empty());
        state
            .add_party_member(new_party_id, 5)
            .expect("Should add Kuruto to party");
        assert_eq!(state.parties[1].member_ids, vec![5]);
        assert_eq!(
            state.get_adventurer_party(5).map(|p| p.id),
            Some(new_party_id)
        );

        // 3. 既に第一遊撃小隊に所属している冒険者（ID 1: アレン）を二重配属しようとするとエラー
        let dup_res = state.add_party_member(new_party_id, 1);
        assert!(dup_res.is_err());

        // 4. メンバー除外
        state
            .remove_party_member(new_party_id, 5)
            .expect("Should remove member");
        assert!(state.parties[1].member_ids.is_empty());

        // 5. 部隊解散
        state
            .disband_party(new_party_id)
            .expect("Should disband empty standby party");
        assert_eq!(state.parties.len(), 1);

        // 6. クエスト派遣と完了報告の生成
        assert!(state.latest_quest_reports.is_empty());
        let party_id = state.parties[0].id;
        state
            .dispatch_quest_party(0, party_id)
            .expect("Dispatch should succeed");
        assert!(state.is_party_on_quest(party_id));

        // 派遣中の部隊は解散できない
        assert!(state.disband_party(party_id).is_err());

        // クエスト所要日数分進めて完了
        let days = state.quests[0].days_required;
        for _ in 0..days {
            state.advance_day();
        }

        // 完了報告（QuestReport）が生成されていること
        assert_eq!(state.latest_quest_reports.len(), 1);
        let report = &state.latest_quest_reports[0];
        assert_eq!(report.quest_title, "ゴブリンの森の掃討");
        assert_eq!(report.party_name, "第一遊撃小隊");

        // レポートクリアの検証
        state.clear_quest_reports();
        assert!(state.latest_quest_reports.is_empty());
    }

    #[test]
    fn test_party_leader_identification() {
        let mut state = GameState::new_default();
        let first_party_id = state.parties[0].id;

        // 初期パーティには先頭にアレン（ID 1）がいる
        assert_eq!(state.parties[0].leader_id(), Some(1));
        let leader = state
            .get_party_leader(first_party_id)
            .expect("Should have a leader");
        assert_eq!(leader.name, "アレン");

        // 新規空パーティを結成
        let empty_party_id = state.create_party("第三分隊").expect("Should succeed");
        let empty_party = state
            .parties
            .iter()
            .find(|p| p.id == empty_party_id)
            .unwrap();
        assert_eq!(empty_party.leader_id(), None);
        assert!(state.get_party_leader(empty_party_id).is_none());

        // 待機中のクルト（ID 5）を配属するとクルトが代表者になる
        state
            .add_party_member(empty_party_id, 5)
            .expect("Should add Kuruto");
        let new_party = state
            .parties
            .iter()
            .find(|p| p.id == empty_party_id)
            .unwrap();
        assert_eq!(new_party.leader_id(), Some(5));
        let kuruto_leader = state
            .get_party_leader(empty_party_id)
            .expect("Should have Kuruto");
        assert_eq!(kuruto_leader.name, "クルト");
    }

    #[test]
    fn test_ledger_breakdown_separates_tribute_and_matches_monthly_summaries() {
        use finance::{LedgerEntry, LedgerKind, build_ledger_breakdown, build_monthly_summaries};

        let entries = vec![
            LedgerEntry::new(2, LedgerKind::DailyExpense, 100),
            LedgerEntry::new(5, LedgerKind::Commission, 300),
            LedgerEntry::new(10, LedgerKind::SalesRevenue, 150),
            LedgerEntry::new(30, LedgerKind::Tribute, 200),
            LedgerEntry::new(31, LedgerKind::DailyExpense, 120),
            LedgerEntry::new(45, LedgerKind::Commission, 250),
            LedgerEntry::new(60, LedgerKind::Tribute, 220),
        ];

        let breakdown = build_ledger_breakdown(&entries, 0, 0, 0);
        assert_eq!(breakdown.commission, 550);
        assert_eq!(breakdown.sales_revenue, 150);
        assert_eq!(breakdown.daily_expense, 220);
        assert_eq!(breakdown.tribute, 420);
        assert_eq!(breakdown.total_income(), 700);
        assert_eq!(breakdown.total_expense(), 640);
        assert_eq!(breakdown.net(), 60);

        // 月次サマリー合計と完全一致すること
        let monthly = build_monthly_summaries(&entries);
        assert_eq!(
            monthly.iter().map(|s| s.commission).sum::<i64>(),
            breakdown.commission
        );
        assert_eq!(
            monthly.iter().map(|s| s.sales_revenue).sum::<i64>(),
            breakdown.sales_revenue
        );
        assert_eq!(
            monthly.iter().map(|s| s.daily_expense).sum::<i64>(),
            breakdown.daily_expense
        );
        assert_eq!(
            monthly.iter().map(|s| s.tribute).sum::<i64>(),
            breakdown.tribute
        );
        assert_eq!(
            monthly
                .iter()
                .map(finance::MonthlySummary::total_expense)
                .sum::<i64>(),
            breakdown.total_expense()
        );
    }

    #[test]
    fn test_ledger_breakdown_empty_ledger_fallback() {
        use finance::build_ledger_breakdown;

        let breakdown = build_ledger_breakdown(&[], 400, 250, 900);
        assert_eq!(breakdown.commission, 400);
        assert_eq!(breakdown.sales_revenue, 250);
        assert_eq!(breakdown.daily_expense, 900);
        assert_eq!(breakdown.tribute, 0);
        assert_eq!(breakdown.total_income(), 650);
        assert_eq!(breakdown.total_expense(), 900);
        assert_eq!(breakdown.net(), -250);
    }

    #[test]
    fn test_game_state_ledger_breakdown_with_monthly_audit() {
        use finance::build_monthly_summaries;

        let mut state = GameState::new_default();
        state.gold = 5000;
        state.sell_item(0);
        state
            .dispatch_quest_party(0, 1)
            .expect("Dispatch should succeed");

        // 30日目の月次監査（上納金発生）まで進める
        for _ in 0..29 {
            state.advance_day();
        }
        assert_eq!(state.day, 30);

        let breakdown = state.ledger_breakdown();
        assert!(breakdown.daily_expense > 0);
        assert!(breakdown.tribute > 0);
        assert_eq!(breakdown.total_expense(), state.total_expenses);
        assert_eq!(breakdown.commission, state.total_commission);
        assert_eq!(breakdown.sales_revenue, state.total_sales_revenue);
        // 固定経費と上納金が分離されていること
        assert!(breakdown.daily_expense < state.total_expenses);

        let monthly = build_monthly_summaries(&state.ledger);
        assert_eq!(monthly.len(), 1);
        assert_eq!(monthly[0].daily_expense, breakdown.daily_expense);
        assert_eq!(monthly[0].tribute, breakdown.tribute);
        assert_eq!(monthly[0].commission, breakdown.commission);
        assert_eq!(monthly[0].sales_revenue, breakdown.sales_revenue);
    }

    #[test]
    fn test_faction_trust_requirement_any() {
        use std::collections::HashMap;

        // 空マップは未達（0扱い）
        let empty = HashMap::new();
        let empty_status = FactionTrustRequirement::Any.evaluate(&empty, 15);
        assert!(!empty_status.is_met);
        assert_eq!(empty_status.current, 0);
        assert_eq!(empty_status.required, 15);

        // 負値のみの場合は最大値を維持して未達
        let mut negative = HashMap::new();
        negative.insert(ClientFaction::Kingdom, -10);
        negative.insert(ClientFaction::Commerce, -4);
        let neg_status = FactionTrustRequirement::Any.evaluate(&negative, 15);
        assert!(!neg_status.is_met);
        assert_eq!(neg_status.current, -4);

        // いずれか1勢力が基準以上なら達成
        let mut met = HashMap::new();
        met.insert(ClientFaction::Kingdom, 10);
        met.insert(ClientFaction::Commerce, 22);
        met.insert(ClientFaction::Civilian, 5);
        let met_status = FactionTrustRequirement::Any.evaluate(&met, 15);
        assert!(met_status.is_met);
        assert_eq!(met_status.current, 22);
        assert_eq!(met_status.label, "勢力信頼度（いずれか1勢力）");
        assert!(met_status.summary_text.contains("最大 22 / 15 pt"));
    }

    #[test]
    fn test_faction_trust_requirement_all() {
        use std::collections::HashMap;

        // 2/3勢力のみ基準以上 → 未達（最小値を報告）
        let mut partial = HashMap::new();
        partial.insert(ClientFaction::Kingdom, 70);
        partial.insert(ClientFaction::Commerce, 65);
        partial.insert(ClientFaction::Civilian, 45);
        let partial_status = FactionTrustRequirement::All.evaluate(&partial, 60);
        assert!(!partial_status.is_met);
        assert_eq!(partial_status.current, 45);
        assert_eq!(partial_status.required, 60);
        assert_eq!(partial_status.label, "勢力信頼度（全勢力）");
        assert!(partial_status.summary_text.contains("最低 45 / 60 pt"));
        assert!(partial_status.summary_text.contains("2/3勢力達成"));

        // 全勢力が基準以上 → 達成
        partial.insert(ClientFaction::Civilian, 60);
        let met_status = FactionTrustRequirement::All.evaluate(&partial, 60);
        assert!(met_status.is_met);
        assert_eq!(met_status.current, 60);
        assert!(met_status.summary_text.contains("3/3勢力達成"));

        // 未登録勢力がある場合は0扱いとなり未達
        let mut missing = HashMap::new();
        missing.insert(ClientFaction::Kingdom, 80);
        missing.insert(ClientFaction::Commerce, 80);
        let missing_status = FactionTrustRequirement::All.evaluate(&missing, 60);
        assert!(!missing_status.is_met);
        assert_eq!(missing_status.current, 0);
        assert!(missing_status.summary_text.contains("2/3勢力達成"));
    }

    #[test]
    fn test_faction_trust_requirement_specific() {
        use std::collections::HashMap;

        let mut trust = HashMap::new();
        trust.insert(ClientFaction::Kingdom, 12);
        trust.insert(ClientFaction::Commerce, 50);

        let req = FactionTrustRequirement::Specific(ClientFaction::Kingdom);
        let unmet = req.evaluate(&trust, 25);
        assert!(!unmet.is_met);
        assert_eq!(unmet.current, 12);
        assert_eq!(unmet.required, 25);
        assert!(unmet.label.contains(ClientFaction::Kingdom.name()));
        assert!(unmet.summary_text.contains("12 / 25 pt"));

        trust.insert(ClientFaction::Kingdom, 25);
        let met = req.evaluate(&trust, 25);
        assert!(met.is_met);
        assert_eq!(met.current, 25);
        assert!(met.summary_text.contains("25 / 25 pt"));
    }

    #[test]
    fn test_promotion_progress_summary_and_is_met_consistency() {
        use std::collections::HashMap;

        let req_e = PromotionRequirement::for_rank(GuildRank::E).unwrap();
        let mut trust = HashMap::new();
        trust.insert(ClientFaction::Kingdom, -5);
        trust.insert(ClientFaction::Commerce, 10);
        trust.insert(ClientFaction::Civilian, 20);

        let statuses = req_e.faction_trust_statuses(&trust);
        assert_eq!(statuses.len(), 1);
        assert!(statuses[0].is_met);
        assert!(req_e.is_met(50, &trust, 5, 15));

        let summary = req_e.progress_summary(80, &trust, 3, 10);
        assert_eq!(summary.len(), 4);
        assert_eq!(summary[0], ("総合名声".to_string(), 50, 50));
        assert_eq!(summary[1], ("クエスト完了数".to_string(), 3, 5));
        assert_eq!(summary[2], ("経過日数".to_string(), 10, 15));
        assert_eq!(
            summary[3],
            ("勢力信頼度（いずれか1勢力）".to_string(), 15, 15)
        );

        // 信頼度が負値の場合、progress_summary 上は 0 にクランプされ is_met は false
        let mut neg_trust = HashMap::new();
        neg_trust.insert(ClientFaction::Kingdom, -5);
        assert!(!req_e.is_met(100, &neg_trust, 10, 30));
        let neg_summary = req_e.progress_summary(100, &neg_trust, 10, 30);
        assert_eq!(
            neg_summary[3],
            ("勢力信頼度（いずれか1勢力）".to_string(), 0, 15)
        );

        // All 条件 (Aランク) の進捗サマリー
        let req_a = PromotionRequirement::for_rank(GuildRank::A).unwrap();
        let mut a_trust = HashMap::new();
        a_trust.insert(ClientFaction::Kingdom, 70);
        a_trust.insert(ClientFaction::Commerce, 40);
        a_trust.insert(ClientFaction::Civilian, 65);
        assert!(!req_a.is_met(1200, &a_trust, 150, 400));
        let a_summary = req_a.progress_summary(1200, &a_trust, 150, 400);
        assert_eq!(a_summary[3], ("勢力信頼度（全勢力）".to_string(), 40, 60));

        // Specific 条件を含むカスタム要件
        let custom_req = PromotionRequirement {
            target_rank: GuildRank::C,
            required_reputation: 100,
            min_faction_trust: vec![(
                FactionTrustRequirement::Specific(ClientFaction::Commerce),
                30,
            )],
            required_total_quests: 10,
            required_min_days: 30,
        };
        assert!(custom_req.is_met(100, &a_trust, 10, 30));
        let custom_summary = custom_req.progress_summary(100, &a_trust, 10, 30);
        assert_eq!(
            custom_summary[3],
            (
                format!("勢力信頼度（{}）", ClientFaction::Commerce.name()),
                30,
                30
            )
        );
    }

    #[test]
    fn test_market_fluctuation_and_multiplier_sell_pricing() {
        use finance::LedgerKind;

        let mut state = GameState::new_default();
        let initial_valuation = state.inventory_valuation();
        assert_eq!(
            initial_valuation.total_effective_value,
            initial_valuation.total_base_value
        );

        // 15日経過すると市場相場が変動し、在庫評価額も基準額と変化する
        for _ in 0..15 {
            state.advance_day();
        }
        assert!(
            inventory::MARKET_CATEGORIES
                .iter()
                .any(|&cat| (state.market_multiplier(cat) - 1.0).abs() > f64::EPSILON)
        );

        // 特定の相場倍率を設定して 1個売却 と 一括売却 の金額・利益整合を検証
        state
            .market_multipliers
            .insert("魔物部位".to_string(), 1.30);
        state
            .market_multipliers
            .insert("魔導素材".to_string(), 0.75);
        state
            .market_multipliers
            .insert("薬草・植物".to_string(), 1.20);
        state
            .market_multipliers
            .insert("毛皮・皮革".to_string(), 1.00);

        // 先頭アイテム: ゴブリンの爪 (魔物部位, buy=30, market=65, count=12)
        let first_item = state.inventory[0].clone();
        let expected_unit = first_item.effective_market_price(1.30); // round(65 * 1.30) = 85
        assert_eq!(expected_unit, 85);
        assert_eq!(state.effective_item_sell_price(&first_item), expected_unit);

        let gold_before_single = state.gold;
        let single_rev = state.sell_item(0).expect("Item should exist");
        assert_eq!(single_rev, expected_unit);
        assert_eq!(state.gold, gold_before_single + expected_unit);
        assert_eq!(state.total_sales_revenue, expected_unit);

        // 残在庫の一括売却が評価サマリーと完全一致すること
        let expected_bulk = state.inventory_valuation().total_effective_value;
        let gold_before_bulk = state.gold;
        let bulk_rev = state.sell_all_items();
        assert_eq!(bulk_rev, expected_bulk);
        assert_eq!(state.gold, gold_before_bulk + expected_bulk);
        assert!(state.inventory.is_empty());

        let ledger_sales: i64 = state
            .ledger
            .iter()
            .filter(|e| e.kind == LedgerKind::SalesRevenue)
            .map(|e| e.amount)
            .sum();
        assert_eq!(ledger_sales, single_rev + bulk_rev);
        assert_eq!(state.total_sales_revenue, single_rev + bulk_rev);
    }

    #[test]
    fn test_quest_loot_stacks_with_existing_inventory() {
        let mut state = GameState::new_default();
        state.gold = 20000;

        // 複数回のクエスト完了・補充を跨いでも同名・同カテゴリが重複行にならない
        let completed_before = state.total_quests_completed;
        for _ in 0..25 {
            // 負傷者がいたら回復させて同じパーティで再出撃できるようにする
            for adv in &mut state.adventurers {
                if matches!(adv.status, AdventurerStatus::Injured { .. }) {
                    adv.status = AdventurerStatus::Standby;
                }
            }
            if !state.is_party_on_quest(1)
                && let Some(idx) = state.quests.iter().position(|q| !q.is_dispatched)
            {
                state
                    .dispatch_quest_party(idx, 1)
                    .expect("Dispatch should succeed");
            }
            state.advance_day();
            if state.total_quests_completed >= completed_before + 5 {
                break;
            }
        }
        assert!(state.total_quests_completed >= completed_before + 3);

        let mut seen = std::collections::HashSet::new();
        for item in &state.inventory {
            let key = (item.name.clone(), item.category.clone());
            assert!(
                seen.insert(key),
                "Duplicate inventory stack detected for {} ({})",
                item.name,
                item.category
            );
        }
    }

    #[test]
    fn test_market_multipliers_serde_backward_compatibility() {
        let state = GameState::new_default();
        let loaded = deserialize_legacy_save(&state, |value| {
            value
                .as_object_mut()
                .expect("GameState JSON should be object")
                .remove("market_multipliers");
        });
        assert_eq!(
            loaded.market_multipliers,
            inventory::default_market_multipliers()
        );
        assert_eq!(loaded.market_trend("魔物部位"), MarketTrend::Normal);
    }

    #[test]
    fn test_quest_board_expiry_and_turnover() {
        let mut state = GameState::new_default();
        // 掲示板を8件の未受注クエストで満杯にする（自動補充の上限）
        while state.quests.len() < 8 {
            let new_id = state.alloc_entity_id();
            let q = quest::generate_quest(new_id, state.guild_rank, &mut state.rng);
            state.quests.push(q);
        }
        assert_eq!(state.quests.len(), 8);

        // 先頭クエスト（所要1日）を派遣中にして、掲示期限が1でも期限切れ撤去されないことを確認
        let dispatched_id = state.quests[0].id;
        state.quests[0].days_until_expiry = 1;
        // 2件目（未受注）は期限1日で翌日取り下げ予定
        let expiring_id = state.quests[1].id;
        state.quests[1].days_until_expiry = 1;
        // それ以外の未受注クエストも短めに設定し、自動入れ替えが止まらないことを検証
        for q in state.quests.iter_mut().skip(2) {
            q.days_until_expiry = 2;
        }

        state
            .dispatch_quest_party(0, 1)
            .expect("Dispatch should succeed");
        // day=1 -> day=2: dispatched_idは完了撤去、expiring_idは期限切れ撤去、残り6件はdays_until_expiry=1
        state.advance_day();
        assert!(state.quests.iter().all(|q| q.id != dispatched_id));
        assert!(state.quests.iter().all(|q| q.id != expiring_id));
        assert!(state.logs.iter().any(|l| l.contains("【依頼取消】")));
        assert_eq!(state.quests.len(), 6);

        // 4日進めて day=6（途中で day=5 の自動補充が走り、放置依頼も入れ替わる）
        for _ in 0..4 {
            state.advance_day();
        }
        assert!(
            !state.quests.is_empty(),
            "期限切れ後に新規依頼が補充されるべき"
        );
        assert!(
            state.quests.iter().all(|q| q.id >= 100),
            "期限切れの古い依頼が新規依頼と入れ替わっているべき"
        );
    }

    #[test]
    fn test_multiple_simultaneous_quest_completions_safe_by_id() {
        let mut state = GameState::new_default();
        // クルト（ID 5）で第2部隊を作成し、1日クエスト2件へ同時出撃（配列インデックスずれ検証）
        let p2_id = state
            .create_party("第二単独班")
            .expect("Should create party 2");
        state
            .add_party_member(p2_id, 5)
            .expect("Should add Kurt to party 2");

        let q1_id = state.quests[0].id; // 所要1日
        let q2_id = state.quests[3].id; // 所要1日
        let remaining_before = state.quests.len();

        state.dispatch_quest_party(0, 1).expect("Dispatch party 1");
        state
            .dispatch_quest_party(3, p2_id)
            .expect("Dispatch party 2");
        assert_eq!(
            state.adventurers[0].status,
            AdventurerStatus::OnQuest { quest_id: q1_id }
        );
        assert_eq!(
            state.adventurers[4].status,
            AdventurerStatus::OnQuest { quest_id: q2_id }
        );

        // 1日経過で2件同時に完了撤去されてもインデックスずれせず両方精算・復帰する
        state.advance_day();
        assert_eq!(state.quests.len(), remaining_before - 2);
        assert!(state.quests.iter().all(|q| q.id != q1_id && q.id != q2_id));
        assert_eq!(state.latest_quest_reports.len(), 2);
        for adv_id in [1u64, 2, 3, 4, 5] {
            let adv = state.adventurers.iter().find(|a| a.id == adv_id).unwrap();
            assert!(
                !matches!(adv.status, AdventurerStatus::OnQuest { .. }),
                "{} が派遣中のまま残っている",
                adv.name
            );
        }
    }

    #[test]
    fn test_quest_expiry_serde_backward_compatibility() {
        let state = GameState::new_default();
        let loaded = deserialize_legacy_save(&state, |value| {
            let quests = value
                .get_mut("quests")
                .and_then(serde_json::Value::as_array_mut)
                .expect("quests should be array");
            for quest in quests {
                quest
                    .as_object_mut()
                    .expect("quest should be object")
                    .remove("days_until_expiry");
            }
        });
        assert!(
            loaded
                .quests
                .iter()
                .all(|q| q.days_until_expiry == quest::DEFAULT_QUEST_EXPIRY_DAYS)
        );
    }

    #[test]
    fn test_sell_item_quantity_and_sell_item_all() {
        let mut state = GameState::new_default();
        state
            .market_multipliers
            .insert("魔物部位".to_string(), 1.20);

        let initial_len = state.inventory.len();
        let item = state.inventory[0].clone();
        let expected_unit = item.effective_market_price(1.20);
        let gold_before = state.gold;

        // 3個売却
        let rev_partial = state.sell_item_quantity(0, 3).expect("Should sell 3 units");
        assert_eq!(rev_partial, expected_unit * 3);
        assert_eq!(state.inventory[0].count, item.count - 3);
        assert_eq!(state.gold, gold_before + rev_partial);

        // 残りを全数売却すると行ごと削除される
        let remaining = state.inventory[0].count;
        let rev_rest = state.sell_item_all(0).expect("Should sell remaining stack");
        assert_eq!(rev_rest, expected_unit * i64::from(remaining));
        assert_eq!(state.inventory.len(), initial_len - 1);
        assert_eq!(state.total_sales_revenue, rev_partial + rev_rest);

        // 範囲外や数量0は None
        assert_eq!(state.sell_item_quantity(999, 1), None);
        assert_eq!(state.sell_item_quantity(0, 0), None);
        assert_eq!(state.sell_item_all(999), None);
    }
}
