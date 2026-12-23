use super::*;

#[test]
fn test_party_member_limit_can_exceed_default_limit() {
    let mut party = Party::new(1, "拡張小隊");
    for id in 1..=12 {
        assert!(party.add_member_with_limit(id, 12).is_ok());
    }
    assert_eq!(party.member_ids.len(), 12);
    assert!(party.add_member_with_limit(13, 12).is_err());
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
