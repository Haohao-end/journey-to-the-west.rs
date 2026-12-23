//! 第六九回：心主夜間修藥物　君王筵上論妖邪
//!
//! 行者夜製烏金丹，以大黃、巴豆、百草霜、馬尿等藥，搓為丸子。國王
//! 服畢，行者引甘雨，國王連服三丸，腹中積滯盡行排出，病癒。筵宴
//! 之上，國王道出金聖宮娘娘三年前端午被賽太歲攝去之事。行者自告
//! 奮勇願往麒麟山獬豸洞擒妖，國王懇請。賽太歲部下先鋒前來索要宮
//! 女，行者出戰，一棒折其槍，先鋒敗走。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 朱紫國——國王致病之邦。
const ZHUZI_STATE: &str = "朱紫國";

/// 烏金丹——行者夜製之藥丸。
const WUJIN_DAN: &str = "烏金丹";

/// 麒麟山獬豸洞——賽太歲所居。
const QILIN_MOUNTAIN: &str = "麒麟山";

/// 賽太歲——攝金聖宮娘娘之妖王。
const SAITAI_SUI: &str = "賽太歲";

/// 紫金鈴——賽太歲三大寶貝之一，放煙放火放沙。
const ZIJIN_BELL: &str = "紫金鈴";

/// 播放第六九回：心主夜間修藥物，君王筵上論妖邪。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    if !state.locations.iter().any(|l| l.contains(ZHUZI_STATE)) {
        state.locations.push(ZHUZI_STATE.to_string());
    }
    if !state.locations.iter().any(|l| l.contains(QILIN_MOUNTAIN)) {
        state.locations.push(QILIN_MOUNTAIN.to_string());
    }

    state
        .knowledge
        .push("行者夜製烏金丹，國王服之病癒".to_string());
    state
        .knowledge
        .push("國王道出金聖宮娘娘被賽太歲攝去之事".to_string());
    state
        .knowledge
        .push("賽太歲先鋒索女，被行者折槍擊敗".to_string());

    let _wukong = CharacterId::SUN_WUKONG;
    let _tang = CharacterId::TANG_SANZANG;
    let _bajie = CharacterId::ZHU_BAJIE;
    let _bell = ZIJIN_BELL;
    let _sai = SAITAI_SUI;
    state.tribulations.push(TribulationId::of(58));
}
