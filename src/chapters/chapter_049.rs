//! 第四九回：三藏有災沉水宅　觀音救難現鱼籃
//!
//! 行者尋至水黿之第，知唐僧囚石匣中，未遭毒手。八戒、沙僧誘妖出水，
//! 行者以搗蒜捶擊頂門，妖敗遁。行者赴南海求菩薩，菩薩現魚籃，
//! 收走金魚精。白黿渡師徒過通天河，師徒再行。
//! 本章對應劫難：第三十八難「魚籃現身」。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 通天河——水黿之第所在。
const TONGTIAN_RIVER: &str = "通天河";

/// 水黿之第——大黿住宅，妖邪奪占。
const TURTLE_MANSION: &str = "水黿之第";

/// 石匣——囚唐僧之處。
const STONE_COFFIN: &str = "石匣";

/// 水府——妖怪宮殿，石匣囚唐僧處。
const WATER_MANSION: &str = "水府";

/// 金魚精——通天河妖，九瓣銅鎚乃菡萏所化。
const GOLDEN_CARP: &str = "金魚精";

/// 斑衣鱖婆——妖黨。
const BICOLOR_GRASS_CARP: &str = "斑衣鱖婆";

/// 白黿——通天河中老黿，背師徒過河。
const WHITE_TURTLE: &str = "白黿";

/// 播放第四九回：三藏有災沉水宅，觀音救難現鱼籃。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 唐僧未遭毒手——被囚水府石匣，待明日祭賽。
    next.knowledge
        .push("唐僧被囚水府石匣，未遭毒手".to_string());

    for place in [TONGTIAN_RIVER, WATER_MANSION, STONE_COFFIN].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 行者訪南海——菩薩聞報，未及梳妝，現魚籃而出。
    next.knowledge
        .push("行者赴南海，菩薩現紫竹籃，收金魚精".to_string());

    // 魚籃觀音——眾信禮拜，菩薩還歸南海。
    next.knowledge.push("魚籃觀音現身，眾信禮拜".to_string());

    // 白黿渡河——負師徒過八百里通天河，願問佛祖解脫本殼。
    next.knowledge
        .push("白黿背師徒渡通天河，願唐僧問佛祖解脫本殼之事".to_string());

    // 劫難簿：魚籃現身（第 38 難）。
    let _karma38 = TribulationId::of(38);

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _tang = CharacterId::TANG_SANZANG;
    let _sha = CharacterId::SHA_WUJING;
    let _dragon = CharacterId::WHITE_DRAGON;
    let _guanyin = CharacterId::GUANYIN;
}
