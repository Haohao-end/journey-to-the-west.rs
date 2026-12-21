//! 第九四回：四僧宴樂御花園　一怪空懷情慾喜
//!
//! 行者三人隨宣召官入朝，国王問及名諱。行者、八戒、沙僧一一具陳
//! 出身：行者自花果山稱聖；八戒因戲弄嫦娥謫墜豬胎；沙僧因失手
//! 打破玻璃盞貶流沙河。朝議以十二日壬子辰良行婚，國王命掃除御
//! 花園館閣，請駙馬同三徒弟安歇。唐僧責行者惹事，行者道是國王
//! 面有晦氣，且待十二日會喜時，公主必出堂參拜，老孫一覷便知真假。
//! 師徒飲宴御花園，國王見唐僧能詩，命以御園春夏秋冬四景和韻，
//! 唐僧欣然揮翰，國王大喜。十二日佳期，國王遣散三徒弟，賜黃金
//! 白銀，唐僧捏指算到十二日，囑行者伺機觀察。行者變作蜜蜂潛入朝
//! 中，見唐僧坐左班繡墩，愁眉不展，便悄聲安慰。不多時宮官請國王
//! 赴合巹嘉筵，唐僧被簇擁入宮，國王獨坐。八戒在驛中望眼欲穿，
//! 未知的唐僧在內宮如何解脫，且聽下回分解。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 御花園——天竺國王款待駙馬與三徒之所，春景明媚。
const IMPERIAL_GARDEN: &str = "御花園";

/// 彩樓繡毬——公主招親之所，唐僧被毬打中。
const ROYAL_BALCONY: &str = "彩樓繡毬";

/// 唐僧入朝作駙馬，國王設宴御花園，此即第 78 難「天竺招婚」之延续。
const TANG_IN_HAREM_OF_TIANZHU: &str = "唐僧入朝作天竺國王駙馬，御花園設宴";

/// 播放第九四回：四僧宴樂御花園，一怪空懷情慾喜。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    assert_eq!(_chapter, 94);

    // 御花園——国王命掃除館閣樓亭，款待駙馬及三徒。
    if !next.locations.iter().any(|l| l.contains(IMPERIAL_GARDEN)) {
        next.locations.push(IMPERIAL_GARDEN.to_string());
    }

    // 唐僧作駙馬——十二日壬子辰良行婚，國王請駙馬赴合巹嘉筵。
    next.knowledge.push(format!(
        "{}被招入朝作{}駙馬，十二日佳期，御花園設宴",
        CharacterId::TANG_SANZANG,
        "天竺國王"
    ));

    // 唐僧和詩——國王命以御園春夏秋冬四景和韻，唐僧揮翰，國王大喜。
    next.knowledge.push(format!(
        "{}在御花園中和春夏秋冬四景詩，{}覽之稱善",
        CharacterId::TANG_SANZANG,
        "天竺國王"
    ));

    // 行者變化——變作蜜蜂潛入朝中，叮在唐僧毘盧帽上安慰，唐僧始覺心寬。
    next.knowledge.push(format!(
        "{}變作蜜蜂入朝，叮在{}毘盧帽上悄聲安慰，唐僧始覺心寬",
        CharacterId::SUN_WUKONG,
        CharacterId::TANG_SANZANG
    ));

    // 劫難簿「天竺招婚」（第 78 難）——此難延續至第 95 回，太陰星君收玉兔。
    let _karma = TribulationId::of(78);
}
