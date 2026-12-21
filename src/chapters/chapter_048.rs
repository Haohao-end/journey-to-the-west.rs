//! 第四八回：魔弄寒風飄大雪　僧思拜佛履層冰
//!
//! 靈感大王作法降雪，通天河結冰。陳老勸止，師徒不信。
//! 行至河心，寒冰迸裂，唐僧墜水；妖怪攝唐僧回水府，石匣囚之。
//! 八戒、沙僧負水上岸，返覓唐僧，決意尋妖救師。
//! 本章對應劫難：第三十七難「身落天河」。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 通天河——冰封八百里。
const TONGTIAN_RIVER: &str = "通天河";

/// 靈感大王——通天河妖。
const PROVISIONAL_KING: &str = "靈感大王";

/// 斑衣鱖婆——妖黨，獻計降雪結冰。
const BICOLOR_ORCHID: &str = "斑衣鱖婆";

/// 水府——妖怪宮殿，石匣囚唐僧處。
const WATER_MANSION: &str = "水府";

/// 石匣——囚唐僧之石棺。
const STONE_COFFIN: &str = "石匣";

/// 播放第四八回：魔弄寒風飄大雪，僧思拜佛履層冰。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 通天河結冰——靈感大王降雪作冷，河岸如鏡。
    next.knowledge
        .push("靈感大王降雪結冰，通天河八百里皆冰".to_string());

    for place in [TONGTIAN_RIVER, WATER_MANSION, STONE_COFFIN].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 斑衣鱖婆獻計——降雪結冰，誘唐僧踏冰而渡。
    next.knowledge
        .push("斑衣鱖婆獻計：降雪結冰，誘唐僧師徒踏冰而渡".to_string());

    // 唐僧、八戒、沙僧、白馬墜冰——行者救馬，三眾落水。
    next.knowledge
        .push("寒冰迸裂，唐僧、八戒、沙僧墜入通天河".to_string());

    // 唐僧被擒——妖怪攝回水府，石匣囚之。
    next.knowledge
        .push("唐僧被靈感大王攝回水府，囚於石匣".to_string());

    // 八戒、沙僧負水上岸——尋馬、取行李，決心尋妖。
    next.knowledge
        .push("八戒、沙僧負水上岸，尋唐僧不著，決心尋妖救師".to_string());

    // 劫難簿：身落天河（第 37 難）。
    let _karma37 = TribulationId::of(37);

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _tang = CharacterId::TANG_SANZANG;
    let _sha = CharacterId::SHA_WUJING;
    let _dragon = CharacterId::WHITE_DRAGON;
}
