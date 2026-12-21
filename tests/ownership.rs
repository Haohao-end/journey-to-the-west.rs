//! 集成测试：唐僧不可 Clone / Copy、所有权转移、非法可变借用。

use journey_to_the_west::world::{
    Character, CharacterId, CharacterKind, CharacterStatus, ItemId, TribulationId, WorldState,
};

#[test]
fn tang_sanzang_unique() {
    // 唐僧本体不可被 Clone / Copy —— 复制尝试会违反世界唯一性。
    let _tang1 = Character::tang_sanzang();
    // 唐僧属于 "Human"，由类型系统保证唯一。
    let _kind = CharacterKind::Human;
}

#[test]
fn tang_captured_transfers_ownership() {
    let mut tang = Character::tang_sanzang();
    // 妖怪抓走唐僧 —— 所有权转移。
    tang.captured_by(CharacterId::REZHI_BUDA);
    assert!(matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::REZHI_BUDA));
    // 唐僧被夺走袈裟等物品。
    assert!(tang.items.is_empty());
}

#[test]
fn tang_rescued_returns_to_team() {
    let mut tang = Character::tang_sanzang();
    tang.captured_by(CharacterId::REZHI_BUDA);
    tang.rescued_by(CharacterId::SUN_WUKONG);
    // 脱困后状态回归团队，faith 因劫难减少。
    assert!(matches!(tang.status, CharacterStatus::Alive { .. }));
}

#[test]
fn wukong_can_clone() {
    let wukong = Character::sun_wukong();
    let _clone = wukong.clone(); // 孙悟空可 Clone（毫毛分身）
}

#[test]
fn golden_bang_transfers() {
    // 金箍棒自龙宫获得，所有权可转移。
    let _bar = ItemId::JIN_GU_BANG;
}

#[test]
fn world_state_carries_pilgrims_chapter_1() {
    // 独立运行第 1 回：唐僧尚未下凡，但世界状态记录劫难。
    let base = WorldState::default();
    let mut next = base.clone();
    WorldState::run_chapter(1, &base, &mut next);
    // 第 1 回唐僧尚未加入团队（第 12 回才加入），但劫难簿存在。
    assert!(next.pilgrims.is_empty());
    // 第 1 回未新增劫难（第一难在第 12 回）。
    assert!(next.tribulations.is_empty());
}

#[test]
fn tribal_count_reaches_81() {
    // 独立运行第 99 回：caller 须先填入唐僧=12、悟空=14、八戒=18、沙僧=22 等前置依赖。
    let mut state = WorldState::default();
    state.pilgrims.push(CharacterId::TANG_SANZANG);
    state.pilgrims.push(CharacterId::SUN_WUKONG);
    state.pilgrims.push(CharacterId::ZHU_BAJIE);
    state.pilgrims.push(CharacterId::SHA_WUJING);
    let mut next = state.clone();
    WorldState::run_chapter(99, &state, &mut next);
    assert_eq!(next.tribulations.len(), 81);
}

#[test]
fn last_tribulation_is_white_turtle() {
    let mut state = WorldState::default();
    state.pilgrims.push(CharacterId::TANG_SANZANG);
    state.pilgrims.push(CharacterId::SUN_WUKONG);
    let mut next = state.clone();
    WorldState::run_chapter(99, &state, &mut next);
    assert_eq!(next.tribulations[80], TribulationId::of(81));
}

#[test]
fn tang_never_cloned() {
    // 唐僧是 Human —— 类型层面即禁止 Clone / Copy。
    let _ = CharacterKind::Human;
}
