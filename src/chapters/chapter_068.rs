//! 第六八回：朱紫國唐僧論前世　孫行者施為三折肱
//!
//! 唐僧師徒至朱紫國，國王病重，懸絲診脈，知是「雙鳥失群」之症。
//! 行者揭皇榜，以三折肱之能醫治國王相思病。國王欲授以江山，行者
//! 不受，誓擒攝去金聖宮娘娘之妖邪。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 朱紫國——國王致病之邦。
const ZHUZI_STATE: &str = "朱紫國";

/// 烏金丹——行者夜製之藥丸。
const WUJIN_DAN: &str = "烏金丹";

/// 播放第六八回：朱紫國唐僧論前世，孫行者施為三折肱。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    if !state.locations.iter().any(|l| l.contains(ZHUZI_STATE)) {
        state.locations.push(ZHUZI_STATE.to_string());
    }

    state
        .knowledge
        .push("行者懸絲診脈，知國王患「雙鳥失群」之症".to_string());
    state
        .knowledge
        .push("行者揭皇榜，以三折肱之能醫治國王".to_string());

    let _dan = WUJIN_DAN;

    let _wukong = CharacterId::SUN_WUKONG;
    let _tang = CharacterId::TANG_SANZANG;
    let _bajie = CharacterId::ZHU_BAJIE;
    state.tribulations.push(TribulationId::of(57));
}
