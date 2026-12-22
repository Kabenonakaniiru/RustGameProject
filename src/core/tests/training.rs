use super::*;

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
