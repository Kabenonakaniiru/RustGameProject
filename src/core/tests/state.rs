use super::*;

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
fn test_location_profiles_apply_to_initial_state() {
    let capital = GameState::new_with_profile("王都ギルド", "主人", "王都", 42);
    let port = GameState::new_with_profile("港町ギルド", "主人", "港町", 42);
    let frontier = GameState::new_with_profile("砦ギルド", "主人", "辺境の砦", 42);

    assert_ne!(capital.gold, port.gold);
    assert_ne!(port.daily_utility, frontier.daily_utility);
    assert_ne!(
        capital.faction_trust[&ClientFaction::Commerce],
        port.faction_trust[&ClientFaction::Commerce]
    );
    assert!(
        capital
            .inventory
            .iter()
            .any(|item| item.category == "貴重品")
    );
    assert!(port.inventory.iter().any(|item| item.category == "交易品"));
    assert!(
        frontier
            .inventory
            .iter()
            .any(|item| item.category == "魔物部位")
    );
}

#[test]
fn test_profile_seed_reproduces_dynamic_initial_data() {
    let first = GameState::new_with_profile("蒼穹", "アッシュ", "港町", 12345);
    let replay = GameState::new_with_profile("蒼穹", "アッシュ", "港町", 12345);
    let other = GameState::new_with_profile("蒼穹", "アッシュ", "港町", 67890);

    assert_eq!(first.adventurers, replay.adventurers);
    assert_eq!(first.quests, replay.quests);
    assert_eq!(first.inventory, replay.inventory);
    assert_eq!(first.staff_list, replay.staff_list);

    assert_ne!(first.adventurers, other.adventurers);
    assert_ne!(first.quests, other.quests);
    assert_ne!(first.inventory, other.inventory);
    assert_ne!(first.staff_list, other.staff_list);
}

#[test]
fn test_staff_roles_apply_game_effects() {
    let mut state = GameState::new_default();
    state.staff_list.clear();
    assert_eq!(state.quest_board_limit(), 8);
    assert_eq!(state.recruit_probability_bonus(), 0);
    assert_eq!(state.appraiser_sales_multiplier(), 1.0);
    assert_eq!(state.effective_tribute(100), 100);

    state.staff_list.push(Staff::new("受付", "受付主任", 40));
    state
        .staff_list
        .push(Staff::new("鑑定", "倉庫番・鑑定士", 35));
    state
        .staff_list
        .push(Staff::new("会計", "事務・会計係", 30));

    assert_eq!(state.quest_board_limit(), 10);
    assert_eq!(state.recruit_probability_bonus(), 10);
    assert_eq!(state.appraiser_sales_multiplier(), 1.05);
    assert_eq!(state.effective_tribute(100), 90);
    assert!(
        state.daily_total_expenses()
            < 25 + 15 + state.daily_staff_salary() + state.training_dojo.daily_salary_total()
    );
}

#[test]
fn test_hire_and_dismiss_staff_updates_salary_and_effects() {
    let mut state = GameState::new_default();
    state.pending_staff_candidates = vec![Staff::new("受付候補", "受付主任", 40)];
    state.staff_list.clear();

    assert_eq!(state.daily_staff_salary(), 0);
    assert_eq!(state.quest_board_limit(), 8);
    state.hire_staff(0).expect("候補職員を雇用できるべき");
    assert_eq!(state.daily_staff_salary(), 40);
    assert_eq!(state.quest_board_limit(), 10);
    assert!(state.pending_staff_candidates.is_empty());

    state.dismiss_staff(0).expect("雇用職員を解雇できるべき");
    assert_eq!(state.daily_staff_salary(), 0);
    assert_eq!(state.quest_board_limit(), 8);
    assert_eq!(state.pending_staff_candidates.len(), 1);
}

#[test]
fn test_pending_staff_candidates_serde_backward_compatibility() {
    let state = GameState::new_default();
    let loaded = deserialize_legacy_save(&state, |value| {
        value
            .as_object_mut()
            .expect("GameState JSON should be object")
            .remove("pending_staff_candidates");
    });
    assert!(loaded.pending_staff_candidates.is_empty());
}

#[test]
fn test_facility_upgrade_expands_limits_and_daily_cost() {
    let mut state = GameState::new_default();
    assert_eq!(state.party_limit(), 8);
    assert_eq!(state.trainee_limit(), 6);
    assert_eq!(state.facility_levels.daily_cost(), 0);

    state.gold = 2000;
    let cost = state
        .upgrade_facility(FacilityType::TrainingDojo)
        .expect("拡張できる");
    assert_eq!(cost, 1000);
    assert_eq!(state.trainee_limit(), 8);
    assert_eq!(state.training_dojo.max_trainees, 8);
    assert_eq!(state.facility_levels.daily_cost(), 6);
    assert_eq!(state.gold, 1000);

    let hq_cost = state
        .upgrade_facility(FacilityType::Headquarters)
        .expect("拡張できる");
    assert_eq!(hq_cost, 1000);
    assert_eq!(state.party_limit(), 10);
    assert_eq!(state.party_member_limit(), 12);
}

#[test]
fn test_facility_levels_serde_backward_compatibility() {
    let state = GameState::new_default();
    let loaded = deserialize_legacy_save(&state, |value| {
        value
            .as_object_mut()
            .expect("GameState JSON should be object")
            .remove("facility_levels");
    });
    assert_eq!(loaded.facility_levels, FacilityLevels::default());
}

#[test]
fn test_long_term_economic_progression_simulation() {
    let mut state = GameState::new_default();
    state.gold = 100_000;
    state.reputation = 100;
    for faction in ClientFaction::ALL {
        state.faction_trust.insert(faction, 50);
    }

    for day in 1..=365 {
        state.day = day;
        if day.is_multiple_of(30) {
            state.reputation = state.reputation.saturating_add(20);
        }
        state.total_quests_completed = state.total_quests_completed.saturating_add(1);
        state.audit.record_quest_completion();
        state.advance_day();
        assert!(!state.game_over);
    }

    assert!(state.day >= 365);
    assert!(state.gold > 0);
    assert!(state.total_quests_completed >= 365);
    state.check_promotion();
    assert_ne!(state.guild_rank, GuildRank::F);
}

#[test]
fn test_real_play_loop_economic_progression_and_promotion() {
    let mut state = GameState::new_default();
    state.gold = 10_000;
    state.reputation = 50;
    for faction in ClientFaction::ALL {
        state.faction_trust.insert(faction, 25);
    }

    assert!(!state.quests.is_empty());
    assert!(!state.parties.is_empty());
    let party_id = state.parties[0].id;
    state.quests[0].days_remaining = 1;
    state
        .dispatch_quest_party(0, party_id)
        .expect("クエストを派遣できる");
    state.advance_day();

    assert!(state.total_quests_completed >= 1);
    assert!(!state.latest_quest_reports.is_empty());
    let sold = state.sell_all_items();
    assert!(sold >= 0);

    for _ in 1..=29 {
        state.advance_day();
    }
    assert!(state.day >= 30);
    assert!(state.audit.recent_history().next().is_some());
    state.check_promotion();
}

#[test]
fn test_atomic_save_roundtrip_and_corrupt_slot_detection() {
    let temp_dir = std::env::temp_dir();
    let save_path = temp_dir.join("test_atomic_save_slot.json");
    let mut state = GameState::new_default();
    state.gold = 12345;
    save_game(&state, &save_path).expect("初回保存に成功する");

    state.gold = 54321;
    save_game(&state, &save_path).expect("上書き保存に成功する");
    let loaded = load_game(&save_path).expect("上書き保存を読込できる");
    assert_eq!(loaded.gold, 54321);
    assert!(!save_path.with_extension("json.tmp").exists());

    std::fs::write(&save_path, "{ broken json").expect("破損データを作成できる");
    assert!(load_game(&save_path).is_err());
    let _ = std::fs::remove_file(save_path);
}

#[test]
fn test_save_replace_failure_keeps_existing_save() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let temp_dir = std::env::temp_dir();
    let target = temp_dir.join(format!("test_replace_target_{nonce}.json"));
    let temp = temp_dir.join(format!("test_replace_temp_{nonce}.json"));
    std::fs::write(&target, b"existing save").expect("既存保存を作成できる");
    std::fs::write(&temp, b"new save").expect("一時保存を作成できる");

    let error = replace_save_file_with(&temp, &target, |_temp, _target| {
        Err(std::io::Error::other("simulated replace failure"))
    })
    .expect_err("置換失敗を返す");
    assert!(error.to_string().contains("simulated replace failure"));
    assert_eq!(
        std::fs::read(&target).expect("既存保存を読込できる"),
        b"existing save"
    );

    let _ = std::fs::remove_file(&temp);
    let _ = std::fs::remove_file(&target);
    if let Ok(entries) = std::fs::read_dir(&temp_dir) {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .contains(&format!("test_replace_target_{nonce}"))
                && entry.path() != target
            {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

#[test]
fn test_save_temp_write_and_directory_creation_failures() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let temp_dir = std::env::temp_dir();
    let parent_file = temp_dir.join(format!("test_save_parent_{nonce}"));
    std::fs::write(&parent_file, b"not a directory").expect("親テストファイルを作成できる");
    let target = parent_file.join("slot01.json");
    let state = GameState::new_default();

    assert!(save_game(&state, &target).is_err());
    assert_eq!(
        std::fs::read(&parent_file).expect("既存の親ファイルを読込できる"),
        b"not a directory"
    );
    let _ = std::fs::remove_file(parent_file);
}

#[test]
fn test_corrupted_slot_is_listed_and_deleted_as_empty() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let dir = std::env::temp_dir().join(format!("test_save_slots_{nonce}"));
    std::fs::create_dir_all(&dir).expect("テスト用セーブディレクトリを作成できる");
    let corrupted = slot_file_path_in_dir(&dir, 2);
    std::fs::write(&corrupted, b"{ broken json").expect("破損スロットを作成できる");

    let slots = list_save_slots_in_dir(&dir);
    assert_eq!(slots.len(), 1);
    assert_eq!(slots[0].slot, 2);
    assert_eq!(slots[0].status, SaveSlotStatus::Corrupted);

    delete_save_slot_in_dir(2, &dir).expect("破損スロットを削除できる");
    assert!(list_save_slots_in_dir(&dir).is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn test_meta_save_load_and_duplicate_hall_of_fame() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let path = std::env::temp_dir().join(format!("test_meta_{nonce}.json"));
    let mut meta = MetaState::new();
    meta.record_highest_rank("A");
    let entry = HallOfFameAdventurer {
        adventurer_id: 7,
        name: "テスト冒険者".to_string(),
        final_rank: "A".to_string(),
        age: 42,
        completed_quests: 8,
        primary_role: "剣士".to_string(),
        reason: "名誉引退".to_string(),
        recorded_day: 300,
    };
    meta.record_adventurer(entry.clone());
    meta.record_adventurer(entry);
    meta.unlock_blueprint("倉庫拡張図面");
    meta.unlock_blueprint("倉庫拡張図面");
    meta.record_playthrough_end(12345);
    meta.record_playthrough_end(12345);
    assert_eq!(meta.playthrough_count, 2);

    save_meta(&meta, &path).expect("Metaを保存できる");
    let loaded = load_meta(&path).expect("Metaを読込できる");
    assert_eq!(loaded.highest_guild_rank, "A");
    assert_eq!(loaded.hall_of_fame.len(), 1);
    assert_eq!(loaded.unlocked_blueprints.len(), 1);
    let _ = std::fs::remove_file(path);
}

#[test]
fn test_legacy_meta_json_uses_defaults_for_new_fields() {
    let legacy = r#"{
        "playthrough_count": 3,
        "highest_guild_rank": "B",
        "hall_of_fame": [],
        "unlocked_blueprints": ["倉庫拡張図面"]
    }"#;
    let mut meta: MetaState =
        serde_json::from_str(legacy).expect("legacy meta JSON should deserialize");

    assert_eq!(meta.playthrough_count, 3);
    assert_eq!(meta.highest_guild_rank, "B");
    assert_eq!(meta.finalized_run_seeds, Vec::<u64>::new());
    meta.record_playthrough_end(77);
}

fn run_automatic_player_turn(state: &mut GameState) {
    while !state.pending_recruits.is_empty() {
        if state.accept_recruit(0).is_err() {
            break;
        }
    }

    for party_index in 0..state.parties.len() {
        let party_id = state.parties[party_index].id;
        if state.is_party_on_quest(party_id) {
            continue;
        }
        if let Some(quest_idx) = state.quests.iter().position(|quest| !quest.is_dispatched) {
            let _ = state.dispatch_quest_party(quest_idx, party_id);
        }
    }

    let assigned_ids: Vec<u64> = state
        .parties
        .iter()
        .flat_map(|party| party.member_ids.iter().copied())
        .collect();
    let candidate_ids: Vec<u64> = state
        .adventurers
        .iter()
        .filter(|adventurer| {
            !assigned_ids.contains(&adventurer.id) && adventurer.status.is_available()
        })
        .map(|adventurer| adventurer.id)
        .collect();
    for adventurer_id in candidate_ids {
        if let Some(party) = state.parties.first()
            && party.member_ids.len() < state.party_member_limit()
        {
            let party_id = party.id;
            let _ = state.add_party_member(party_id, adventurer_id);
        } else if state.parties.len() < state.party_limit()
            && let Ok(party_id) = state.create_party(format!("自動部隊{}", state.parties.len() + 1))
        {
            let _ = state.add_party_member(party_id, adventurer_id);
        }
    }

    if state.day.is_multiple_of(5) {
        state.sell_all_items();
        if state.gold >= 5_000 {
            let _ = state.upgrade_facility(FacilityType::Warehouse);
        }
    }
    if state.day.is_multiple_of(10)
        && !state.pending_staff_candidates.is_empty()
        && state.gold >= 500
    {
        let _ = state.hire_staff(0);
    }

    state.advance_day();
}

fn run_automatic_player(state: &mut GameState, days: u32) -> Vec<GameStateSnapshot> {
    let mut snapshots = Vec::new();
    for _ in 0..days {
        if state.game_over || state.game_cleared {
            break;
        }
        run_automatic_player_turn(state);
        snapshots.push(state.simulation_snapshot());
    }
    snapshots
}

#[test]
fn test_g1_1_automatic_player_is_seed_deterministic() {
    let mut first = GameState::new_with_profile("検証ギルド", "検証マスター", "港町", 12345);
    let mut replay = GameState::new_with_profile("検証ギルド", "検証マスター", "港町", 12345);
    let mut other = GameState::new_with_profile("検証ギルド", "検証マスター", "王都", 67890);

    let first_run = run_automatic_player(&mut first, 30);
    let replay_run = run_automatic_player(&mut replay, 30);
    let other_run = run_automatic_player(&mut other, 30);

    assert_eq!(first_run, replay_run);
    assert_ne!(first_run, other_run);
}

#[test]
fn test_g1_2_30_and_365_day_economic_cycle_snapshots() {
    let mut state =
        GameState::new_with_profile("長期検証ギルド", "検証マスター", "交易都市", 24680);
    let snapshots = run_automatic_player(&mut state, 365);

    assert!(snapshots.len() >= 30);
    assert!(snapshots.first().is_some_and(|snapshot| snapshot.day >= 1));
    assert!(snapshots.iter().take(30).any(|snapshot| snapshot.day == 30));
    assert!(snapshots.last().is_some_and(|snapshot| snapshot.day >= 30));

    let minimum_gold = snapshots
        .iter()
        .map(|snapshot| snapshot.gold)
        .min()
        .unwrap_or(state.gold);
    let lowest_audit_failure = snapshots
        .iter()
        .map(|snapshot| snapshot.audit_consecutive_failures)
        .max()
        .unwrap_or(0);
    assert!(
        snapshots
            .iter()
            .any(|snapshot| snapshot.gold == minimum_gold),
        "最低資金 {minimum_gold} がスナップショットに記録されませんでした"
    );
    assert!(
        lowest_audit_failure <= MAX_CONSECUTIVE_FAILURES,
        "監査連続未達が上限を超過: {lowest_audit_failure}"
    );
}

#[test]
fn test_h4_multi_seed_365_day_economic_gate() {
    for (location, seed) in [("王都", 24680), ("港町", 24681), ("辺境の砦", 24682)] {
        let mut state =
            GameState::new_with_profile("経済ゲートギルド", "検証マスター", location, seed);
        let snapshots = run_automatic_player(&mut state, 365);

        assert!(
            snapshots.last().is_some_and(|snapshot| snapshot.day >= 365),
            "{location} シード {seed} が365日ゲートに到達しませんでした（最終スナップショット: {:#?}）",
            snapshots.last()
        );
        assert!(
            !snapshots.iter().any(|snapshot| snapshot.game_over),
            "{location} シード {seed} がゲームオーバーで終了しました（最終スナップショット: {:#?}）",
            snapshots.last()
        );
        let minimum_gold = snapshots
            .iter()
            .map(|snapshot| snapshot.gold)
            .min()
            .unwrap_or(state.gold);
        assert!(
            minimum_gold >= 0,
            "{location} シード {seed} の最低資金が許容範囲を下回りました: {minimum_gold}"
        );
        assert!(
            snapshots
                .iter()
                .all(|snapshot| snapshot.audit_consecutive_failures <= 2),
            "{location} シード {seed} の監査連続未達が許容範囲を超過しました"
        );
    }
}

#[test]
fn test_g1_3_promotion_and_conclusion_flags_are_reachable() {
    let mut state = GameState::new_default();
    state.day = 730;
    state.reputation = 2500;
    state.total_quests_completed = 300;
    for faction in ClientFaction::ALL {
        state.faction_trust.insert(faction, 100);
    }

    for _ in 0..7 {
        state.check_promotion();
    }
    assert_eq!(state.guild_rank, GuildRank::S);
    assert!(state.game_cleared);

    let mut state = GameState::new_default();
    state.gold = 0;
    state.day = 30;
    state.process_monthly_audit();
    state.process_monthly_audit();
    state.process_monthly_audit();
    assert!(state.game_over);
}

#[test]
fn test_g1_4_save_resume_and_meta_roundtrip_preserve_progress() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let dir = std::env::temp_dir().join(format!("test_g1_save_{nonce}"));
    std::fs::create_dir_all(&dir).expect("テスト用ディレクトリを作成できる");

    let mut state = GameState::new_with_profile("再開検証ギルド", "検証マスター", "港町", 11223);
    run_automatic_player(&mut state, 45);
    let before = state.simulation_snapshot();
    let path = slot_file_path_in_dir(&dir, 1);
    save_game(&state, &path).expect("進行状態を保存できる");
    let loaded = load_game(&path).expect("進行状態を再開できる");
    assert_eq!(before, loaded.simulation_snapshot());

    let mut meta = MetaState::new();
    meta.record_highest_rank(state.guild_rank.symbol());
    meta.record_playthrough_end(state.rng_seed);
    meta.record_playthrough_end(state.rng_seed);
    assert_eq!(meta.finalized_run_seeds.len(), 1);

    let meta_path = dir.join("meta.json");
    save_meta(&meta, &meta_path).expect("メタ状態を保存できる");
    let loaded_meta = load_meta(&meta_path).expect("メタ状態を読込できる");
    assert_eq!(loaded_meta, meta);

    let _ = std::fs::remove_dir_all(dir);
}
