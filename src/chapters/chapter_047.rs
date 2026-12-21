//! 第四七回：聖僧夜阻通天水
//!
//! 師徒至通天河，阻於八百里洪波。陳澄、陳清兄弟迎宿，告以靈感大王
//! 年年祭賽童男女之事。行者化身童男，八戒變作童女，代赴祭賽，
//! 戲弄妖怪，迫使其鑽入河腹。
//! 本章為第三十六難「路逢大水」、第三十七難「身落天河」之起因。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 通天河——八百里洪波，靈感大王盤踞之處。
const TONGTIAN_RIVER: &str = "通天河";

/// 靈感大王——通天河妖，要求祭賽童男女。
const PROVISIONAL_KING: &str = "靈感大王";

/// 陳澄——河邊老丈。
const CHEN_CHENG: &str = "陳澄";

/// 陳清——陳澄之弟。
const CHEN_QING: &str = "陳清";

/// 童男——行者代祭之身。
const BOY_OFFERING: &str = "童男";

/// 童女——八戒代祭之身。
const GIRL_OFFERING: &str = "童女";

/// 靈感廟——祭賽之所。
const PROVISIONAL_TEMPLE: &str = "靈感廟";

/// 播放第四七回：聖僧夜阻通天水。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 通天河阻路——八百里洪波，亙古少行人。
    next.knowledge
        .push("通天河阻路，八百里洪波，亙古少行人".to_string());

    for place in [TONGTIAN_RIVER, PROVISIONAL_TEMPLE].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 靈感大王要祭童男女——每年一祭，風調雨順。
    next.knowledge
        .push("靈感大王年年祭賽，需童男、童女各一，豬羊牲醴".to_string());

    // 行者、八戒代祭——變作童男童女，戲弄妖怪。
    next.knowledge
        .push("行者變童男陳關保，八戒變童女一秤金，代赴祭賽".to_string());

    // 妖怪鑽河——八戒現形，妖怪敗走，鑽入河腹。
    next.knowledge
        .push("八戒現形，妖怪敗走，鑽入通天河腹".to_string());

    // 劫難簿：路逢大水（第 36 難）、身落天河（第 37 難）——此回起因。
    let _karma36 = TribulationId::of(36);
    let _karma37 = TribulationId::of(37);

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _tang = CharacterId::TANG_SANZANG;
    let _sha = CharacterId::SHA_WUJING;
}
