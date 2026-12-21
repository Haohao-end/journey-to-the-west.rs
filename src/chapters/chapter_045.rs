//! 第四五回：三清觀大聖留名　車迟國猴王顯法
//!
//! 唐僧護持關文至金鑾殿，三仙譖訟。行者揭穿假三清，三藏不懼。
//! 國王命賭祈雨：虎力大仙令牌風雲雷電，行者召四方神靈卻令其俱退，
//! 靜坐誦經而大雨傾盆；又喚四海龍王現形，眾神俯伏。
//! 本章對應劫難：第三十三難「搬運車遲」、第三十四難「大賭輸贏」。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 祈雨高壇——賭雨之所。
const RAIN_ALTAR: &str = "祈雨高壇";

/// 虎力大仙——車迟國第一國師。
const TIGER_IMMORTAL: &str = "虎力大仙";

/// 鹿力大仙——車迟國第二國師。
const DEER_IMMORTAL: &str = "鹿力大仙";

/// 羊力大仙——車迟國第三國師。
const SHEEP_IMMORTAL: &str = "羊力大仙";

/// 雨師——風、雲、雷、雨四司之神。
const RAIN_DEITY: &str = "雨師";

/// 四海龍王——應召而至。
const FOUR_SEAS_DRAGONS: &str = "四海龍王";

/// 播放第四五回：三清觀大聖留名，車迟國猴王顯法。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 三仙譖訟——行者揭穿假三清。
    next.knowledge
        .push("三仙譖訟，行者揭穿假三清留名".to_string());

    // 祈雨賭勝——虎力大仙令牌風雲雷電，行者卻令四司退避。
    next.knowledge
        .push("行者與虎力大仙賭祈雨，召雨師諸神卻令退避".to_string());

    // 靜功祈雨——三藏誦經，行者棒指天地，大雨傾盆。
    next.knowledge
        .push("唐僧靜坐誦經，行者棒指天地，大雨傾盆而止".to_string());

    // 呼龍顯聖——四海龍王奉召現形，金鑾殿上俯伏。
    next.knowledge
        .push("行者呼四海龍王現形，國王親見真龍".to_string());

    // 關文賜還——國王准行。
    next.knowledge.push("國王准唐僧等護持關文西去".to_string());

    // 劫難簿：搬運車遲（第 33 難）、大賭輸贏（第 34 難）。
    let _karma33 = TribulationId::of(33);
    let _karma34 = TribulationId::of(34);

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _tang = CharacterId::TANG_SANZANG;
}
