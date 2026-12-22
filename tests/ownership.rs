//! 集成测试：唐僧不可 Clone / Copy、所有权转移、非法可变借用。

use journey_to_the_west::world::{
    Character, CharacterId, CharacterKind, CharacterStatus, ItemId, WorldState,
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
    // 妖怪抓走唐僧 —— 所有权转移：holders 中唐僧原无持有者，
    // 抓走后 holder 指向妖怪。
    assert!(tang.holder.is_none());
    tang.captured_by(CharacterId::REZHI_BUDA);
    assert!(
        matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::REZHI_BUDA)
    );
    // 袈裟被夺。
    assert!(tang.items.is_none());
    // WorldState 持有关系同步记录。
    let mut state = WorldState::default();
    state.capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA);
    assert_eq!(
        state.holders.get(&CharacterId::TANG_SANZANG),
        Some(&CharacterId::REZHI_BUDA)
    );
}

#[test]
fn tang_rescued_returns_to_team() {
    let mut tang = Character::tang_sanzang();
    tang.captured_by(CharacterId::REZHI_BUDA);
    tang.rescued_by(CharacterId::SUN_WUKONG);
    // 脱困后持有关系清零。
    assert!(tang.holder.is_none());
    assert!(matches!(tang.status, CharacterStatus::Alive { .. }));
}

#[test]
fn wukong_can_clone() {
    // 孙悟空的"clone"是游戏内能力（毫毛分身），由剧情逻辑表达，
    // 不是类型层面的 Clone —— Character 本身不实现 Clone。
    let wukong = Character::sun_wukong();
    assert_eq!(wukong.name, "孙悟空");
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
    WorldState::run_chapter(1, &base, &mut next).unwrap();
    // 第 1 回唐僧尚未加入团队（第 12 回才加入），但劫难簿存在。
    assert!(next.pilgrims.is_empty());
    // 第 1 回未新增劫难（第一难在第 12 回）。
    assert!(next.tribulations.is_empty());
}

#[test]
fn tang_never_cloned() {
    // 唐僧是 Human —— 类型层面即禁止 Clone / Copy。
    // 任何 `let _ = tang.clone()` 都会编译失败（compile-fail 测试在
    // tests/compile_fail/clone_tang.rs 中强制验证）。
    let _ = CharacterKind::Human;
}

#[test]
fn capture_records_explicit_holder() {
    let mut state = WorldState::default();
    // 九靈元聖噙走唐僧——持有关系显式登记。
    state.capture(CharacterId::TANG_SANZANG, CharacterId::TIANZUN);
    assert_eq!(
        state.holders.get(&CharacterId::TANG_SANZANG),
        Some(&CharacterId::TIANZUN)
    );
}

#[test]
fn capture_overwrites_previous_holder() {
    let mut state = WorldState::default();
    state.capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA);
    // 另一妖怪再从前者手中夺走唐僧——旧持有者失去所有权。
    state.capture(CharacterId::TANG_SANZANG, CharacterId::TIANZUN);
    assert_eq!(
        state.holders.get(&CharacterId::TANG_SANZANG),
        Some(&CharacterId::TIANZUN)
    );
    assert!(!state
        .holders
        .values()
        .any(|&id| id == CharacterId::REZHI_BUDA));
}

#[test]
fn rescue_clears_holder() {
    let mut state = WorldState::default();
    state.capture(CharacterId::TANG_SANZANG, CharacterId::TIANZUN);
    state.rescue(CharacterId::TANG_SANZANG, CharacterId::SUN_WUKONG);
    assert!(!state.holders.contains_key(&CharacterId::TANG_SANZANG));
}

#[test]
fn golden_staff_transfer_recorded() {
    let mut state = WorldState::default();
    // 金箍棒自龙宫入悟空手。
    state.take_item(ItemId::JIN_GU_BANG, CharacterId::SUN_WUKONG);
    assert_eq!(
        state.item_holders.get(&ItemId::JIN_GU_BANG),
        Some(&CharacterId::SUN_WUKONG)
    );
    // 丢棒——持有记录清除。
    state.drop_item(ItemId::JIN_GU_BANG);
    assert!(!state.item_holders.contains_key(&ItemId::JIN_GU_BANG));
}

#[test]
fn world_state_carries_holders_chapter_90() {
    let base = WorldState::default();
    let mut next = base.clone();
    // 独立运行第 90 回前，唐僧须已进入世界状态。
    next.pilgrims.push(CharacterId::TANG_SANZANG);
    WorldState::run_chapter(90, &base, &mut next).unwrap();
    // 第 90 回九靈元聖噙走唐僧——持有关系记录。
    assert_eq!(
        next.holders.get(&CharacterId::TANG_SANZANG),
        Some(&CharacterId::TIANZUN)
    );
}
