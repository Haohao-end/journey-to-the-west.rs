//! 集成测试：百回顺序执行、九十九处相邻章节衔接、八十一难真实完成、
//! 五圣成真的前置条件核验。

use journey_to_the_west::world::{CharacterId, SutraState, TribulationId, WorldState};

/// 完整百回顺序执行：从默认状态开始，逐章运行 1..=100，
/// 终点状态必须完整——八十一难记录、团队五人、抵达长安。
#[test]
fn all_100_chapters_run_sequentially_end_in_complete_state() {
    let mut state = WorldState::default();
    for chapter in 1..=100 {
        let initial = state.clone();
        WorldState::run_chapter(chapter, &initial, &mut state)
            .unwrap_or_else(|e| panic!("第 {} 回运行失败：{}", chapter, e));
    }

    // 八十一难真实完成。
    assert_eq!(
        state.tribulations.len(),
        81,
        "劫难簿应有 81 难，实际 {}",
        state.tribulations.len()
    );
    // 劫难簿去重（分发器登记有重复保护）。
    let mut sorted = state.tribulations.clone();
    sorted.sort();
    assert_eq!(sorted, (1..=81).map(TribulationId::of).collect::<Vec<_>>());

    // 取经团队完整：唐僧、悟空、八戒、沙僧、白龙马。
    assert!(state.pilgrims.contains(&CharacterId::TANG_SANZANG));
    assert!(state.pilgrims.contains(&CharacterId::SUN_WUKONG));
    assert!(state.pilgrims.contains(&CharacterId::ZHU_BAJIE));
    assert!(state.pilgrims.contains(&CharacterId::SHA_WUJING));
    assert!(state.pilgrims.contains(&CharacterId::WHITE_DRAGON));
    assert_eq!(state.pilgrims.len(), 5);

    // 长安已抵达（第 100 回还朝登记）。
    assert!(state.locations.iter().any(|l| l.contains("長安")));

    // 五圣成真的事实已记录。
    assert!(state.knowledge.iter().any(|k| k.contains("五圣成真")));
}

/// 第 100 回不得凭空通过：缺少前置条件（真经 / 返程）时
/// 必须返回错误。
#[test]
fn chapter_100_fails_without_prerequisites() {
    // 劫难簿完整合法 + 团队完整 + 返程已置位，但 sutra 为 PENDING。
    let mut state = WorldState::default();
    for id in 1..=81 {
        state.tribulations.push(TribulationId::of(id));
    }
    for id in [
        CharacterId::TANG_SANZANG,
        CharacterId::SUN_WUKONG,
        CharacterId::ZHU_BAJIE,
        CharacterId::SHA_WUJING,
        CharacterId::WHITE_DRAGON,
    ] {
        state.pilgrims.push(id);
    }
    state.return_home = true;

    let mut next = state.clone();
    let err =
        WorldState::run_chapter(100, &state, &mut next).expect_err("无前置条件时第 100 回不得通过");
    // 前置校验顺序：劫难簿 → 最后一难 → 团队 → 真经 → 返程。
    // 劫难簿、团队、返程均已满足，真经为 PENDING → 在真经处失败。
    assert!(err.contains("真经"), "错误应提及真经前置条件：{}", err);
}

/// 真经与返程均已置位、劫难簿完整但团队不完整时，第 100 回必须失败。
#[test]
fn chapter_100_requires_complete_team() {
    let mut state = WorldState::default();
    for id in 1..=81 {
        state.tribulations.push(TribulationId::of(id));
    }
    // 仅有唐僧、悟空，缺八戒、沙僧、白龙马。
    state.pilgrims.push(CharacterId::TANG_SANZANG);
    state.pilgrims.push(CharacterId::SUN_WUKONG);
    state.sutra = SutraState::ACQUIRED;
    state.return_home = true;

    let mut next = state.clone();
    let err =
        WorldState::run_chapter(100, &state, &mut next).expect_err("团队不完整时第 100 回不得通过");
    assert!(err.contains("团队"), "错误应提及团队前置条件：{}", err);
}

/// 劫难簿完整、团队完整、真经已取得，但返程状态为 false 时，第 100 回必须失败。
#[test]
fn chapter_100_requires_return_home() {
    let mut state = WorldState::default();
    for id in 1..=81 {
        state.tribulations.push(TribulationId::of(id));
    }
    for id in [
        CharacterId::TANG_SANZANG,
        CharacterId::SUN_WUKONG,
        CharacterId::ZHU_BAJIE,
        CharacterId::SHA_WUJING,
        CharacterId::WHITE_DRAGON,
    ] {
        state.pilgrims.push(id);
    }
    state.sutra = SutraState::ACQUIRED;
    // return_home 为 PENDING（默认值）。

    let mut next = state.clone();
    let err =
        WorldState::run_chapter(100, &state, &mut next).expect_err("未完成返程时第 100 回不得通过");
    assert!(err.contains("返程"), "错误应提及返程前置条件：{}", err);
}

/// 第 100 回在无团队、无劫难时必然失败（错误信息需提及团队）。
#[test]
fn chapter_100_fails_with_empty_state() {
    let state = WorldState::default();
    let mut next = state.clone();
    let err = WorldState::run_chapter(100, &state, &mut next).expect_err("空状态不得通过第 100 回");
    assert!(err.contains("八十一难"), "错误应提及劫难前置条件：{}", err);
}

/// 劫难簿集合性：81 个劫难必须**全部有效、唯一、完整**（id ∈ 1..=81）。
/// 仅有 81 个条目但包含非法 id（如 0）或重复 id 时，第 100 回必须失败。
#[test]
fn chapter_100_requires_valid_unique_tribulations() {
    let mut state = WorldState::default();
    // 合法前缀：81 个劫难（80 合法 + 1 非法）。
    for id in 1..=80 {
        state.tribulations.push(TribulationId::of(id));
    }
    state.tribulations.push(TribulationId::of(0)); // 非法 id 0
                                                   // 真经与返程已置位——让校验能推进到劫难簿检查。
    state.sutra = SutraState::ACQUIRED;
    state.return_home = true;
    for id in [
        CharacterId::TANG_SANZANG,
        CharacterId::SUN_WUKONG,
        CharacterId::ZHU_BAJIE,
        CharacterId::SHA_WUJING,
        CharacterId::WHITE_DRAGON,
    ] {
        state.pilgrims.push(id);
    }

    let mut next = state.clone();
    let err = WorldState::run_chapter(100, &state, &mut next)
        .expect_err("劫难簿含非法 id 时第 100 回不得通过");
    assert!(err.contains("非法劫难"), "错误应提及非法劫难：{}", err);
}

/// 81 个劫难但含重复 id（实际唯一数 < 81）时，第 100 回必须失败。
#[test]
fn chapter_100_requires_unique_tribulations() {
    let mut state = WorldState::default();

    // 80 个不同 id + 1 个重复 id（共 81 项，但唯一数仅 80）。
    for id in 1..=80 {
        state.tribulations.push(TribulationId::of(id));
    }
    state.tribulations.push(TribulationId::of(1)); // 与 id 1 重复

    // 真经与返程已置位。
    state.sutra = SutraState::ACQUIRED;
    state.return_home = true;
    state.pilgrims.push(CharacterId::TANG_SANZANG);
    state.pilgrims.push(CharacterId::SUN_WUKONG);

    let mut next = state.clone();
    let err = WorldState::run_chapter(100, &state, &mut next)
        .expect_err("劫难簿有重复 id 时第 100 回不得通过");
    assert!(err.contains("八十一难"), "错误应提及劫难前置条件：{}", err);
}

/// 81 个合法劫难再追加 1 个重复（共 82 项）时，第 100 回必须失败。
#[test]
fn chapter_100_requires_origin_tribulation_count() {
    let mut state = WorldState::default();
    // 81 个合法 + 1 个重复（与 id 1 重复）= 82 项。
    for id in 1..=81 {
        state.tribulations.push(TribulationId::of(id));
    }
    state.tribulations.push(TribulationId::of(1)); // 共 82 项

    // 真经与返程已置位、团队完整——让校验推进到劫难簿检查。
    state.sutra = SutraState::ACQUIRED;
    state.return_home = true;
    for id in [
        CharacterId::TANG_SANZANG,
        CharacterId::SUN_WUKONG,
        CharacterId::ZHU_BAJIE,
        CharacterId::SHA_WUJING,
        CharacterId::WHITE_DRAGON,
    ] {
        state.pilgrims.push(id);
    }

    let mut next = state.clone();
    let err = WorldState::run_chapter(100, &state, &mut next)
        .expect_err("劫难簿超过 81 项时第 100 回不得通过");
    assert!(err.contains("八十一难"), "错误应提及劫难前置条件：{}", err);
}

/// 第 100 回要求第 81 難是真實的最後一難。
/// 81 個劫難但缺第 81 難（用第 80 難頂替）時，第 100 回必須失敗。
#[test]
fn chapter_100_requires_last_tribulation() {
    let mut state = WorldState::default();

    // 80 个合法劫难 + 1 个与 id 1 重复的劫难（第 81 难缺失，唯一数仅 80）。
    for id in 1..=80 {
        state.tribulations.push(TribulationId::of(id));
    }
    state.tribulations.push(TribulationId::of(1)); // 与 id 1 重复，第 81 难被顶替

    let mut next = state.clone();
    let err =
        WorldState::run_chapter(100, &state, &mut next).expect_err("缺第 81 难时第 100 回不得通过");
    assert!(err.contains("八十一难"), "错误应提及劫难前置条件：{}", err);
}

/// 真经已在第九章八取得是五圣成真的前置条件。
/// 劫难簿与团队完整但 sutra 状态为 PENDING 时，第 100 回必须失败。
#[test]
fn chapter_100_requires_sutra_acquired() {
    let mut state = WorldState::default();
    for id in 1..=81 {
        state.tribulations.push(TribulationId::of(id));
    }
    for id in [
        CharacterId::TANG_SANZANG,
        CharacterId::SUN_WUKONG,
        CharacterId::ZHU_BAJIE,
        CharacterId::SHA_WUJING,
        CharacterId::WHITE_DRAGON,
    ] {
        state.pilgrims.push(id);
    }
    // 返程已置位——让校验推进到真经检查。
    state.return_home = true;
    // sutra 为 PENDING —— 真经从未取得。

    let mut next = state.clone();
    let err =
        WorldState::run_chapter(100, &state, &mut next).expect_err("未取得真经时第 100 回不得通过");
    assert!(err.contains("真经"), "错误应提及真经前置条件：{}", err);
}

/// 团队含重复成员（如唐僧出现两次）时，第 100 回必须失败。
#[test]
fn chapter_100_requires_duplicate_free_team() {
    let mut state = WorldState::default();
    for id in 1..=81 {
        state.tribulations.push(TribulationId::of(id));
    }
    // 唐僧出现两次 —— 5 个元素但只有 4 个唯一成员。
    state.pilgrims.push(CharacterId::TANG_SANZANG);
    state.pilgrims.push(CharacterId::TANG_SANZANG);
    state.pilgrims.push(CharacterId::SUN_WUKONG);
    state.pilgrims.push(CharacterId::ZHU_BAJIE);
    state.pilgrims.push(CharacterId::SHA_WUJING);

    let mut next = state.clone();
    let err = WorldState::run_chapter(100, &state, &mut next)
        .expect_err("团队有重复成员时第 100 回不得通过");
    assert!(err.contains("无重复"), "错误应提及团队重复：{}", err);
}

/// 悟空离队与归队：第 27 回从团队移除，第 31 回归队。
#[test]
fn wukong_leaves_and_returns() {
    let mut state = WorldState::default();
    // 注册团队（与第 12/14/19/22/25 回登记一致）。
    for id in [
        CharacterId::TANG_SANZANG,
        CharacterId::SUN_WUKONG,
        CharacterId::ZHU_BAJIE,
        CharacterId::SHA_WUJING,
        CharacterId::WHITE_DRAGON,
    ] {
        state.pilgrims.push(id);
    }

    // 第 27 回：悟空离队。
    let initial = state.clone();
    let mut after_27 = state.clone();
    WorldState::run_chapter(27, &initial, &mut after_27).unwrap();
    assert!(
        !after_27.pilgrims.contains(&CharacterId::SUN_WUKONG),
        "第 27 回悟空应离队"
    );
    assert_eq!(after_27.pilgrims.len(), 4);

    // 第 31 回：悟空归队。
    let initial2 = after_27.clone();
    let mut after_31 = after_27.clone();
    WorldState::run_chapter(31, &initial2, &mut after_31).unwrap();
    assert!(
        after_31.pilgrims.contains(&CharacterId::SUN_WUKONG),
        "第 31 回悟空应归队"
    );
    assert_eq!(after_31.pilgrims.len(), 5);
}

/// 九十九处相邻章节状态衔接：逐章运行 1..=99，每章必须成功；
/// 终点状态完整（八十一难、团队五人）。
#[test]
fn adjacent_chapter_transitions() {
    let mut state = WorldState::default();
    for chapter in 1..=99 {
        let before = state.clone();
        WorldState::run_chapter(chapter, &before, &mut state)
            .unwrap_or_else(|e| panic!("第 {} 回与第 {} 回衔接失败：{}", chapter, chapter - 1, e));
    }

    // 终点完整。
    assert_eq!(state.tribulations.len(), 81);
    assert_eq!(state.pilgrims.len(), 5);
}

/// 劫难簿 canonical_list 必须有 81 项。
#[test]
fn canonical_tribulations_list_has_81_entries() {
    assert_eq!(
        journey_to_the_west::Tribulation::canonical_list().len(),
        81,
        "劫难簿应有 81 难"
    );
}

/// 未注册的章节（如 999）不得通过。
#[test]
fn unregistered_chapter_fails() {
    let state = WorldState::default();
    let mut next = state.clone();
    assert!(
        WorldState::run_chapter(999, &state, &mut next).is_err(),
        "未实现章节必须返回错误"
    );
}

/// 劫难 ID 的合法性边界：1..=81 合法，0、82 非法。
#[test]
fn tribulation_id_boundary() {
    assert!(TribulationId::is_valid(1));
    assert!(TribulationId::is_valid(81));
    assert!(!TribulationId::is_valid(0));
    assert!(!TribulationId::is_valid(82));
    assert_eq!(TribulationId::MAX, 81);
}
