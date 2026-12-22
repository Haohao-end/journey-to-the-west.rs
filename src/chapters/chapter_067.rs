//! 第六七回：拯救駝羅禪性穩　脫離穢污道心清
//!
//! 唐僧師徒辭祭賽國王西行，行經駝羅莊。莊外七絕山稀柿衕，八百里
//! 柿果穢惡，無人能過。忽有紅鱗大蟒興風作怪，吞牛馬、夾活人。行者
//! 與八戒夜鬥蟒妖，行者讓蟒吞入腹中，以鐵棒撐破其腹，蟒遂死。八戒
//! 又變大豬，拱開稀柿衕，師徒得度，莊民感激送行。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 駝羅莊——五百人家，蟒精為害。
const TUOLUO_ZHUANG: &str = "駝羅莊";

/// 七絕山稀柿衕——八百里穢惡狹巷，八戒拱開。
const QIJUE_MOUNTAIN: &str = "七絕山";

/// 稀柿衕——穢氣沖天，無人能過。
const XISHITONG: &str = "稀柿衕";

/// 紅鱗大蟒——七絕山蟒精，吞食牲口人口。
const PYTHON_DEMON: &str = "紅鱗大蟒";

/// 播放第六七回：拯救駝羅禪性穩，脫離穢污道心清。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    for place in [TUOLUO_ZHUANG, QIJUE_MOUNTAIN, XISHITONG].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    next.knowledge
        .push("駝羅莊蟒妖被行者打殺，稀柿衕為八戒拱開".to_string());

    let _wukong = CharacterId::SUN_WUKONG;
    let _bajie = CharacterId::ZHU_BAJIE;
    let _tang = CharacterId::TANG_SANZANG;
    next.tribulations.push(TribulationId::of(56));
}
