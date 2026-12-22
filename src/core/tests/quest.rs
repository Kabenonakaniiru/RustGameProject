use super::*;
use crate::core::quest;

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
