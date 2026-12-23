//! 第一百回：徑回東土　五聖成真
//!
//! 本章是「取經圓滿」的最終章。它不憑空寫入五聖成真，前置條件必須
//! 由此前章節的真實運行驅動：
//! 1. 劫難簿須真實記錄全部 81 難（id 有效、唯一、81 個）；
//! 2. 最後一難（第 81 難）必須在第九章九被真實登記（`tribulations` 含 81）；
//! 3. 取經團隊須完整且無重複（唐僧、悟空、八戒、沙僧、白龍馬）；
//! 4. 真經必須已在第九十八回取得（`knowledge` 含「真經」）；
//! 5. 還朝（長安）是本章的劇情事件，不是前置條件；
//! 6. 前置校驗全部通過之後，才允許變更世界狀態（還朝 / 獻經 / 五聖成真）。
//!    任何一條前置校驗失敗，本章不得修改 `state`（不接受部分寫入）。

use crate::world::{Character, CharacterId, SutraState, TribulationId, WorldState};

/// 劫難簿所需的最小劫難數（原著第八十九難簿全錄）。
const REQUIRED_TRIBULATIONS: usize = 81;

/// 最後一難的編號（第 81 難）。
const LAST_TRIBULATION_ID: u32 = 81;

/// 取經團隊的完整 ID 集合（順序不要求，但不得重複）。
const REQUIRED_PILGRIMS: [CharacterId; 5] = [
    CharacterId::TANG_SANZANG,
    CharacterId::SUN_WUKONG,
    CharacterId::ZHU_BAJIE,
    CharacterId::SHA_WUJING,
    CharacterId::WHITE_DRAGON,
];

/// 播放第一百回：徑回東土，五聖成真。
pub fn run_chapter(chapter: u32, state: &mut WorldState) -> Result<(), String> {
    assert_eq!(chapter, 100);

    // ---------- 前置校驗（在改寫 world 之前完成，失敗即返回，零修改） ----------

    // 1a. 劫难簿原始条数必须正好 81（区分"81 个唯一但实际 82 项"）。
    if state.tribulations.len() != REQUIRED_TRIBULATIONS {
        return Err(format!(
            "五圣成真需要八十一难圆满方可证果；当前劫难簿有 {}/{} 个劫难（存在重复或缺失）",
            state.tribulations.len(),
            REQUIRED_TRIBULATIONS
        ));
    }

    // 1b. 劫难簿去重后仍为 81（不存在重复 id）。
    let unique: std::collections::HashSet<&TribulationId> = state.tribulations.iter().collect();
    if unique.len() != REQUIRED_TRIBULATIONS {
        return Err(format!(
            "五圣成真需要八十一难圆满方可证果；当前劫难簿有 {}/{} 个劫难（存在重复或缺失）",
            state.tribulations.len(),
            REQUIRED_TRIBULATIONS
        ));
    }
    // 每個 id 都必須是有效範圍（1..=81）。
    for id in &state.tribulations {
        if !TribulationId::is_valid(id.as_u32()) {
            return Err(format!(
                "五圣成真需要八十一难皆为正难；劫难簿中存在非法劫难 id {:?}",
                id
            ));
        }
    }

    // 2. 最後一難（第 81 難）必須在第九章九被真實登記。
    if !state
        .tribulations
        .iter()
        .any(|&id| id.as_u32() == LAST_TRIBULATION_ID)
    {
        return Err(
            "五圣成真需要第 81 难（老黿淬水）在第九十九回被真实记录；劫难簿缺少第 81 难"
                .to_string(),
        );
    }

    // 3. 團隊完整且無重複。
    if state.pilgrims.len() != REQUIRED_PILGRIMS.len() {
        return Err(format!(
            "五圣成真需要取经团队完整（唐僧、悟空、八戒、沙僧、白龙马）；当前随行 {}/{}",
            state.pilgrims.len(),
            REQUIRED_PILGRIMS.len()
        ));
    }
    if state
        .pilgrims
        .iter()
        .collect::<std::collections::HashSet<_>>()
        .len()
        != state.pilgrims.len()
    {
        return Err("五圣成真需要取经团队无重复成员".to_string());
    }
    for id in REQUIRED_PILGRIMS {
        if !state.pilgrims.contains(&id) {
            return Err(format!(
                "五圣成真需要取经团队完整（唐僧、悟空、八戒、沙僧、白龙马）；{} 尚未随队",
                Character::name_of(id)
            ));
        }
    }

    // 4. 真经必须在第九十八回取得（SutraState::ACQUIRED 由第 98 回真实标记）。
    if !matches!(state.sutra, SutraState::ACQUIRED) {
        return Err("五圣成真需要真经已在第九十八回取得（世界状态中须有取经记录）".to_string());
    }

    // 5. 团队返程状态——第 99 回最后一难（老黿淬水）完成后真实置位。
    if !state.return_home {
        return Err("五圣成真需要返程状态已在第九十九回置位（最后一难完成后触发）".to_string());
    }

    // ---------- 校驗全部通過：此處起允許變更世界狀態 ----------

    // 還朝——唐僧師徒駕風回東，至長安城外，太宗出城迎接。此乃真實事件：
    // 登記長安、望經樓，供後續章節核验。
    state.record_location("長安");
    state.record_location("望經樓");
    state
        .knowledge
        .push("唐僧師徒還朝，太宗出城迎接".to_string());

    // 唐僧師徒取得真經——唐僧師徒四眾立於朝堂，金光燦然，百官驚異，
    // 唐僧獻經上朝。
    state
        .knowledge
        .push("唐僧师徒取得真经，至大雷音寺还朝，太宗出城迎接".to_string());

    // 唐僧師徒四眾立於丹墀。
    state.knowledge.push(format!(
        "{}师徒{}人立于朝堂，金光灿然，百官惊异",
        CharacterId::TANG_SANZANG,
        4
    ));

    // 唐僧師徒取得真經——唐僧師徒四眾立於朝堂，金聖成佛，正果圓成。
    state.knowledge.push(format!(
        "{}师徒取得真经，功行圆满，五圣成真",
        CharacterId::TANG_SANZANG
    ));

    // 五聖成真——唐僧師徒五人成正果，功行圓滿，功德圓滿。
    state
        .knowledge
        .push(format!("{}师徒五圣成真", CharacterId::TANG_SANZANG));

    Ok(())
}
