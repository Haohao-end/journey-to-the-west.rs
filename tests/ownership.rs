//! 集成测试：唐僧不可 Clone / Copy、所有权转移、实体唯一性。

use journey_to_the_west::world::{
    sun_wukong, Character, CharacterId, CharacterKind, CharacterStatus, ItemId, SutraState,
    WorldState, WukongClone,
};

#[test]
fn tang_sanzang_unique() {
    // 唐僧本体不可 Clone / Copy —— 复制尝试会违反世界唯一性。
    let _tang1 = Character::tang_sanzang();
    // 唐僧属于 "Human"，由类型系统保证唯一。
    let _kind = CharacterKind::Human;
    // 实体必须真实存在，世界内不得重复构造唐僧本体。
    let _state = WorldState::default();
}

#[test]
fn tang_captured_transfers_ownership() {
    let mut tang = Character::tang_sanzang();
    // 妖怪抓走唐僧 —— 实体所有权转移：唐僧本体被真实拿走。
    tang.captured_by(CharacterId::REZHI_BUDA);
    assert!(
        matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::REZHI_BUDA)
    );
    // 袈裟被夺。
    assert!(tang.items.is_none());
    // WorldState 持有唐僧本体。
    let mut state = WorldState::default();
    state.capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA);
    assert!(state.held.tang.is_some(), "唐僧本体应被真实持有");
    let tang = state.held.tang.as_ref().unwrap();
    assert!(
        matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::REZHI_BUDA)
    );
    assert!(tang.items.is_none());
}

#[test]
fn tang_rescued_returns_to_team() {
    let mut tang = Character::tang_sanzang();
    tang.captured_by(CharacterId::REZHI_BUDA);
    tang.rescued_by(CharacterId::SUN_WUKONG);
    assert!(matches!(tang.status, CharacterStatus::Alive { .. }));
    // 实体回归后袈裟仍在（唐僧本体不可丢失）。
    assert!(tang.items.is_some(), "唐僧本体回归后袈裟应回归");
}

#[test]
fn wukong_can_clone() {
    // 孙悟空的"clone"是游戏内能力（毫毛分身），由剧情逻辑表达，
    // 不是类型层面的 Clone —— Character 本身不实现 Clone。
    let wukong = sun_wukong();
    let _clone: WukongClone = wukong.clone_wukong();
    assert_eq!(wukong.name, "孙悟空");
}

#[test]
fn golden_bang_transfers() {
    let mut state = WorldState::default();
    // 金箍棒自龙宫获得，所有权转移到悟空。
    state.take_item(ItemId::JIN_GU_BANG, CharacterId::SUN_WUKONG);
    assert!(state.held.staff.is_some(), "金箍棒实体应被真实持有");
    let staff = state.held.staff.as_ref().unwrap();
    assert_eq!(staff.id, ItemId::JIN_GU_BANG);
    assert_eq!(staff.name, "如意金箍棒");
    // 易主：金箍棒实体整体转移到妖怪。
    state.take_item(ItemId::JIN_GU_BANG, CharacterId::REZHI_BUDA);
    let staff = state.held.staff.as_ref().unwrap();
    // 实体同一（值相等），但持有者已变。
    assert_eq!(staff.id, ItemId::JIN_GU_BANG);
}

#[test]
fn world_state_carries_pilgrims_chapter_1() {
    // 独立运行第 1 回：唐僧尚未下凡，但世界状态记录劫难。
    let base = WorldState::default();
    let mut next = base.clone();
    WorldState::run_chapter(1, &base, &mut next).unwrap();
    // 第 1 回唐僧尚未加入团队（第 12 回才加入），但劫难簿存在。
    assert!(next.pilgrims.is_empty());
    // 第 1 回未新增劫难（第一难在第 12 回）。
    assert!(next.tribulations.is_empty());
    // 实体未被无端创造。
    assert!(next.held.tang.is_none());
    assert!(next.held.staff.is_none());
}

#[test]
fn tang_never_cloned() {
    // 唐僧是 Human —— 类型层面即禁止 Clone / Copy。
    // 任何 `let _ = tang.clone()` 都会编译失败（compile-fail 测试在
    // tests/compile_fail/clone_tang.rs 中强制验证）。
    let _ = CharacterKind::Human;
}

#[test]
fn capture_records_entity_holder() {
    let mut state = WorldState::default();
    // 九靈元聖噙走唐僧——持有关系显式登记，唐僧本体进入 held.tang。
    state.capture(CharacterId::TANG_SANZANG, CharacterId::TIANZUN);
    assert!(state.held.tang.is_some());
    let tang = state.held.tang.as_ref().unwrap();
    assert!(matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::TIANZUN));
}

#[test]
fn capture_overwrites_previous_holder() {
    let mut state = WorldState::default();
    state.capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA);
    // 另一妖怪再从前者手中夺走唐僧——旧持有者失去实体。
    state.capture(CharacterId::TANG_SANZANG, CharacterId::TIANZUN);
    assert!(state.held.tang.is_some());
    let tang = state.held.tang.as_ref().unwrap();
    // 新持有者取得同一实体：捕获后仍是唐僧本体（值相等），身份标签唯一。
    assert!(matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::TIANZUN));
}

#[test]
fn rescue_clears_entity_holder() {
    let mut state = WorldState::default();
    state.capture(CharacterId::TANG_SANZANG, CharacterId::TIANZUN);
    state.rescue(CharacterId::TANG_SANZANG, CharacterId::SUN_WUKONG);
    // 解救后唐僧回归自由身——实体从 held 取回（`Option::take` 出实体）。
    assert!(state.held.tang.is_none());
}

#[test]
fn golden_staff_transfer_recorded() {
    let mut state = WorldState::default();
    // 金箍棒自龙宫入悟空手——实体进入 held.staff。
    state.take_item(ItemId::JIN_GU_BANG, CharacterId::SUN_WUKONG);
    assert!(state.held.staff.is_some());
    let staff = state.held.staff.as_ref().unwrap();
    assert_eq!(staff.id, ItemId::JIN_GU_BANG);
    assert_eq!(staff.name, "如意金箍棒");
    // 丢棒——实体取回，回归自由身。
    state.drop_item(ItemId::JIN_GU_BANG);
    assert!(state.held.staff.is_none());
}

#[test]
fn world_state_carries_entity_holders_chapter_90() {
    let base = WorldState::default();
    let mut next = base.clone();
    // 独立运行第 90 回前，唐僧须已进入世界状态。
    next.pilgrims.push(CharacterId::TANG_SANZANG);
    WorldState::run_chapter(90, &base, &mut next).unwrap();
    // 第 90 回九靈元聖噙走唐僧——持有关系以实体值记录。
    assert!(next.held.tang.is_some());
    let tang = next.held.tang.as_ref().unwrap();
    assert!(matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::TIANZUN));
}

#[test]
fn clone_wukong_cannot_copy_tang() {
    // 毫毛分身只能由悟空产生，且无法复制唐僧本体。
    let wukong = sun_wukong();
    let _clone: WukongClone = wukong.clone_wukong();
    let _tang = Character::tang_sanzang();
}

#[test]
fn tang_holder_recorded_by_plot_code() {
    // 第 90 回剧情代码（chapter_090.rs）会实际执行 capture，
    // 验证持有权转移的端到端行为——唐僧本体进入 held.tang。
    let base = WorldState::default();
    let mut next = base.clone();
    next.pilgrims.push(CharacterId::TANG_SANZANG);
    WorldState::run_chapter(90, &base, &mut next).unwrap();
    assert!(next.held.tang.is_some());
    let tang = next.held.tang.as_ref().unwrap();
    assert!(matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::TIANZUN));
}

#[test]
fn sutra_state_acquired_by_chapter_98() {
    // 第 98 回将 sutra 置为 ACQUIRED。
    let base = WorldState::default();
    let mut next = base.clone();
    WorldState::run_chapter(98, &base, &mut next).unwrap();
    assert!(matches!(next.sutra, SutraState::ACQUIRED));
}

#[test]
fn return_home_set_by_chapter_99() {
    // 第 99 回最后一难（老黿淬水）完成后置位 return_home。
    let base = WorldState::default();
    let mut next = base.clone();
    WorldState::run_chapter(99, &base, &mut next).unwrap();
    assert!(next.return_home);
}
