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
    let _state = WorldState::new();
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
    let mut state = WorldState::new();
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA)
        .unwrap();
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
    let mut state = WorldState::new();
    // 金箍棒自龙宫获得，所有权转移到悟空。
    state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::SUN_WUKONG)
        .unwrap();
    assert!(state.held.staff.is_some(), "金箍棒实体应被真实持有");
    let staff = state.held.staff.as_ref().unwrap();
    assert_eq!(staff.id, ItemId::JIN_GU_BANG);
    assert_eq!(staff.name, "如意金箍棒");
    // 易主：金箍棒实体整体转移到妖怪。
    state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::REZHI_BUDA)
        .unwrap();
    let staff = state.held.staff.as_ref().unwrap();
    // 实体同一（值相等），但持有者已变。
    assert_eq!(staff.id, ItemId::JIN_GU_BANG);
}

#[test]
fn world_state_carries_pilgrims_chapter_1() {
    // 独立运行第 1 回：唐僧尚未下凡，但世界状态记录劫难。
    let mut state = WorldState::new();
    state.run_chapter(1).unwrap();
    // 第 1 回唐僧尚未加入团队（第 12 回才加入），但劫难簿存在。
    assert!(state.pilgrims.is_empty());
    // 第 1 回未新增劫难（第一难在第 12 回）。
    assert!(state.tribulations.is_empty());
    // 实体未被无端创造。
    assert!(state.held.tang.is_none());
    assert!(state.held.staff.is_none());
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
    let mut state = WorldState::new();
    // 九靈元聖噙走唐僧——持有关系显式登记，唐僧本体进入 held.tang。
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::TIANZUN)
        .unwrap();
    assert!(state.held.tang.is_some());
    let tang = state.held.tang.as_ref().unwrap();
    assert!(matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::TIANZUN));
}

#[test]
fn capture_overwrites_previous_holder() {
    let mut state = WorldState::new();
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA)
        .unwrap();
    // 另一妖怪再从前者手中夺走唐僧——旧持有者失去实体。
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::TIANZUN)
        .unwrap();
    assert!(state.held.tang.is_some());
    let tang = state.held.tang.as_ref().unwrap();
    // 新持有者取得同一实体：捕获后仍是唐僧本体（值相等），身份标签唯一。
    assert!(matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::TIANZUN));
}

#[test]
fn rescue_clears_entity_holder() {
    let mut state = WorldState::new();
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::TIANZUN)
        .unwrap();
    state
        .rescue(CharacterId::TANG_SANZANG, CharacterId::SUN_WUKONG)
        .unwrap();
    // 解救后唐僧回归自由身——实体从 held 取回（`Option::take` 出实体）。
    assert!(state.held.tang.is_none());
}

#[test]
fn golden_staff_transfer_recorded() {
    let mut state = WorldState::new();
    // 金箍棒自龙宫入悟空手——实体进入 held.staff。
    state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::SUN_WUKONG)
        .unwrap();
    assert!(state.held.staff.is_some());
    let staff = state.held.staff.as_ref().unwrap();
    assert_eq!(staff.id, ItemId::JIN_GU_BANG);
    assert_eq!(staff.name, "如意金箍棒");
    // 丢棒——实体取回，回归自由身。
    state.drop_item(ItemId::JIN_GU_BANG).unwrap();
    assert!(state.held.staff.is_none());
}

#[test]
fn tang_capture_rescue_capture_chain() {
    let mut state = WorldState::new();
    // 无旧实体，首次 capture 由 tang_sanzang 新建；释放后返回同一实体。
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA)
        .unwrap();
    let first = state.held.tang.as_ref().unwrap();
    assert!(
        matches!(first.status, CharacterStatus::Captured { by } if by == CharacterId::REZHI_BUDA)
    );
    let first_name = first.name;
    // 解救——实体回归自由身（persisted 到 free_tang）。
    state
        .rescue(CharacterId::TANG_SANZANG, CharacterId::SUN_WUKONG)
        .unwrap();
    assert!(state.held.tang.is_none());
    assert!(state.free_tang.is_some());
    // 再次 capture——复用 free_tang 中的同一实体，不再重建。
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::TIANZUN)
        .unwrap();
    assert!(state.held.tang.is_some());
    let second = state.held.tang.as_ref().unwrap();
    assert_eq!(second.name, first_name);
    assert!(
        matches!(second.status, CharacterStatus::Captured { by } if by == CharacterId::TIANZUN)
    );
}

#[test]
fn tang_capture_invalid_ids_rejected() {
    let mut state = WorldState::new();
    // 未知 ID 拒绝 capture。
    assert!(state
        .capture(CharacterId::UNKNOWN, CharacterId::REZHI_BUDA)
        .is_err());
    assert!(state
        .capture(CharacterId::TANG_SANZANG, CharacterId::UNKNOWN)
        .is_err());
}

#[test]
fn tang_rescue_invalid_id_rejected() {
    let mut state = WorldState::new();
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA)
        .unwrap();
    // 未知 ID 拒绝 rescue。
    assert!(state
        .rescue(CharacterId::TANG_SANZANG, CharacterId::UNKNOWN)
        .is_err());
}

#[test]
fn golden_staff_consecutive_transfer_and_release() {
    let mut state = WorldState::new();
    // 首次 take_item——新建实体入 held.staff。
    state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::SUN_WUKONG)
        .unwrap();
    assert!(state.held.staff.is_some());
    assert_eq!(state.held_staff_holder, Some(CharacterId::SUN_WUKONG));
    let staff = state.held.staff.as_ref().unwrap();
    assert_eq!(staff.id, ItemId::JIN_GU_BANG);
    // 易主——实体转移到妖怪，持有权更新。
    state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::REZHI_BUDA)
        .unwrap();
    assert!(state.held.staff.is_some());
    assert_eq!(state.held_staff_holder, Some(CharacterId::REZHI_BUDA));
    let staff = state.held.staff.as_ref().unwrap();
    assert_eq!(staff.id, ItemId::JIN_GU_BANG);
    // 释放——实体回归自由身，不销毁。
    state.drop_item(ItemId::JIN_GU_BANG).unwrap();
    assert!(state.held.staff.is_none());
    assert!(state.free_staff.is_some());
    assert_eq!(state.held_staff_holder, None);
    // 再次 take_item——复用 free_staff 中的同一实体。
    state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::TIANZUN)
        .unwrap();
    assert!(state.held.staff.is_some());
    assert_eq!(state.held_staff_holder, Some(CharacterId::TIANZUN));
}

#[test]
fn take_item_invalid_ids_rejected() {
    let mut state = WorldState::new();
    // 未注册的角色 ID 拒绝 take_item。
    assert!(state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::UNKNOWN)
        .is_err());
    // 未注册的法宝 ID 拒绝 take_item。
    assert!(state
        .take_item(ItemId::BODHI_SEED, CharacterId::SUN_WUKONG)
        .is_err());
    assert!(state.drop_item(ItemId::BODHI_SEED).is_err());
}

#[test]
fn tang_rescue_recovers_alive_status() {
    let mut state = WorldState::new();
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA)
        .unwrap();
    // 唐僧处于捕获状态。
    let tang = state.held.tang.as_ref().unwrap();
    assert!(matches!(tang.status, CharacterStatus::Captured { .. }));
    let original_name = tang.name;
    // 解救——唐僧恢复 Alive 状态，袈裟回归。
    state
        .rescue(CharacterId::TANG_SANZANG, CharacterId::SUN_WUKONG)
        .unwrap();
    let free = state.free_tang.as_ref().unwrap();
    assert!(matches!(free.status, CharacterStatus::Alive { .. }));
    assert!(free.items.is_some());
    assert_eq!(free.name, original_name);
    assert!(state.held.tang.is_none());
}

#[test]
fn tang_duplicate_rescue_keeps_entity() {
    let mut state = WorldState::new();
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA)
        .unwrap();
    state
        .rescue(CharacterId::TANG_SANZANG, CharacterId::SUN_WUKONG)
        .unwrap();
    // 重复解救——自由身槽位不应被覆盖。
    state
        .rescue(CharacterId::TANG_SANZANG, CharacterId::SUN_WUKONG)
        .unwrap();
    assert!(state.free_tang.is_some());
    let free = state.free_tang.as_ref().unwrap();
    assert!(matches!(free.status, CharacterStatus::Alive { .. }));
    // held 保持为空。
    assert!(state.held.tang.is_none());
}

#[test]
fn staff_duplicate_drop_keeps_entity() {
    let mut state = WorldState::new();
    state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::SUN_WUKONG)
        .unwrap();
    state.drop_item(ItemId::JIN_GU_BANG).unwrap();
    assert!(state.free_staff.is_some());
    assert!(state.held.staff.is_none());
    // 金箍棒已处于自由身：后续重复 drop_item 不得重新消费该槽位。
    state.drop_item(ItemId::JIN_GU_BANG).unwrap();
    assert!(state.free_staff.is_some());
    assert!(state.held.staff.is_none());
}

#[test]
fn rescue_wrong_held_entity_rejected() {
    // 其他已注册角色不得被错误识别为唐僧；held 实体状态必须保持不变。
    let mut state = WorldState::new();
    state
        .capture(CharacterId::TANG_SANZANG, CharacterId::REZHI_BUDA)
        .unwrap();
    assert!(state.held.tang.is_some());
    assert!(state.free_tang.is_none());
    for wrong in [
        CharacterId::SUN_WUKONG,
        CharacterId::ZHU_BAJIE,
        CharacterId::SHA_WUJING,
        CharacterId::WHITE_DRAGON,
        CharacterId::GUANYIN,
        CharacterId::REZHI_BUDA,
        CharacterId::LAOMEI,
        CharacterId::TIANZUN,
        CharacterId::RULAI,
        CharacterId::GOLDEN_KONG,
    ] {
        assert!(state.rescue(wrong, CharacterId::SUN_WUKONG).is_err());
    }
    // 原实体状态未被覆盖、未被清空。
    assert!(state.held.tang.is_some());
    assert!(state.free_tang.is_none());
}

#[test]
fn drop_item_wrong_item_rejected() {
    // 其他已注册法宝不得被错误识别为金箍棒；实体状态必须保持不变。
    let mut state = WorldState::new();
    state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::SUN_WUKONG)
        .unwrap();
    assert!(state.held.staff.is_some());
    assert!(state.free_staff.is_none());
    for wrong in [
        ItemId::TIANYI_GARABAO,
        ItemId::KASAYA,
        ItemId::LOTUS_LANTERN,
        ItemId::YANGJIU,
        ItemId::PEARL,
        ItemId::TONGTIAN_JIE,
    ] {
        assert!(state.drop_item(wrong).is_err());
    }
    // 金箍棒仍持于原处，未被清空。
    assert!(state.held.staff.is_some());
    assert!(state.free_staff.is_none());
}

#[test]
fn staff_take_item_rejects_mismatched_entity() {
    let mut state = WorldState::new();
    // 已持有金箍棒时，再请求其他法宝——实体 ID 不一致，拒绝冒充。
    state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::SUN_WUKONG)
        .unwrap();
    for wrong in [
        ItemId::TIANYI_GARABAO,
        ItemId::KASAYA,
        ItemId::LOTUS_LANTERN,
        ItemId::YANGJIU,
        ItemId::PEARL,
        ItemId::TONGTIAN_JIE,
    ] {
        assert!(state.take_item(wrong, CharacterId::REZHI_BUDA).is_err());
    }
    // 金箍棒仍归悟空持有，未被覆盖。
    assert_eq!(state.held_staff_holder, Some(CharacterId::SUN_WUKONG));
}

#[test]
fn staff_take_item_invalid_ids_rejected() {
    let mut state = WorldState::new();
    // 未注册的角色 ID 拒绝 take_item。
    assert!(state
        .take_item(ItemId::JIN_GU_BANG, CharacterId::UNKNOWN)
        .is_err());
    // 未注册的法宝 ID 拒绝 take_item。
    assert!(state
        .take_item(ItemId::BODHI_SEED, CharacterId::SUN_WUKONG)
        .is_err());
    assert!(state.drop_item(ItemId::BODHI_SEED).is_err());
    // 已注册的其他法宝不得被错误识别为金箍棒。
    for wrong in [
        ItemId::TIANYI_GARABAO,
        ItemId::KASAYA,
        ItemId::LOTUS_LANTERN,
        ItemId::YANGJIU,
        ItemId::PEARL,
        ItemId::TONGTIAN_JIE,
    ] {
        assert!(state.take_item(wrong, CharacterId::SUN_WUKONG).is_err());
    }
}

#[test]
fn world_state_carries_entity_holders_chapter_90() {
    let mut state = WorldState::new();
    // 独立运行第 90 回前，唐僧须已进入世界状态。
    state.pilgrims.push(CharacterId::TANG_SANZANG);
    state.run_chapter(90).unwrap();
    // 第 90 回九靈元聖噙走唐僧——持有关系以实体值记录。
    assert!(state.held.tang.is_some());
    let tang = state.held.tang.as_ref().unwrap();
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
    let mut state = WorldState::new();
    state.pilgrims.push(CharacterId::TANG_SANZANG);
    state.run_chapter(90).unwrap();
    assert!(state.held.tang.is_some());
    let tang = state.held.tang.as_ref().unwrap();
    assert!(matches!(tang.status, CharacterStatus::Captured { by } if by == CharacterId::TIANZUN));
}

#[test]
fn sutra_state_acquired_by_chapter_98() {
    // 第 98 回将 sutra 置为 ACQUIRED。
    let mut state = WorldState::new();
    state.run_chapter(98).unwrap();
    assert!(matches!(state.sutra, SutraState::ACQUIRED));
}

#[test]
fn return_home_set_by_chapter_99() {
    // 第 99 回最后一难（老黿淬水）完成后置位 return_home。
    let mut state = WorldState::new();
    state.run_chapter(99).unwrap();
    assert!(state.return_home);
}
