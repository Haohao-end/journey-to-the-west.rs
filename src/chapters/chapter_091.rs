//! 第九一回：金平府元夜觀燈　玄英洞唐僧供狀
//!
//! 師徒離玉華城，行五六日程，進天竺國外郡金平府。府中正值元宵，
//! 眾僧苦留，唐僧遂入慈雲寺歇馬。正月十五上元，唐僧随眾看燈至金燈橋，
//! 見三盞金燈，燈油乃酥合香油，價昂累民。三更風起，現三尊佛像，
//! 唐僧肉眼不辨，上橋禮拜，被妖邪侮暗燈光，連油並師父一風攝去。
//! 行者急追，曉霧方散，遇四值功曹傳報，始知此山名青龍山，洞曰玄英，
//! 有三怪曰辟寒、辟暑、辟塵大王，犀牛成精，假變佛像，年年騙取燈油，
//! 今認得唐僧是聖僧之身，欲割其肉煎油食用。行者獨戰三怪，棒起斧來，
//! 斗經百五十合不分勝負，日暮被群妖圍困，敗回慈雲寺。八戒沙僧急請
//! 同往解救，三眾趁月出城，未知的的善惡，且聽下回分解。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 金平府——天竺國外郡，太守愛民，元夜高張燈火。
const JINPING_PREFECTURE: &str = "金平府";

/// 慈雲寺——金平府城外的山門寺，唐僧師徒借宿之所。
const CIYUN_TEMPLE: &str = "慈雲寺";

/// 金燈橋——府中上古傳留的燈橋，三盞金燈置於此。
const GOLDEN_LANTERN_BRIDGE: &str = "金燈橋";

/// 酥合香油——金燈之油，每一斤值銀三十二兩，累及二百四十家燈油大戶。
const GHEE_LANTERN_OIL: &str = "酥合香油";

/// 青龍山——玄英洞所在，險峻嵯峨。
const QINGLONG_MOUNTAIN: &str = "青龍山";

/// 玄英洞——辟寒、辟暑、辟塵三怪之窟。
const XUANYING_CAVE: &str = "玄英洞";

/// 辟寒大王——三怪之首，使鉞斧。
const PIHAN_KING: &str = "辟寒大王";

/// 辟暑大王——三怪之中，使大刀。
const PISHU_KING: &str = "辟暑大王";

/// 辟塵大王——三怪之末，使扢撻藤。
const PIDUST_KING: &str = "辟塵大王";

/// 四值功曹——值年、值月、值日、值時之神，隱像化形傳報。
const FOUR_VALUE_MINISTERS: &str = "四值功曹";

/// 播放第九一回：金平府元夜觀燈，唐僧被攝玄英洞。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    assert_eq!(_chapter, 91);

    // 金平府——天竺國外郡，元夜觀燈之處。
    for place in [JINPING_PREFECTURE, CIYUN_TEMPLE].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 金燈三盞——金燈橋上，燈油乃酥合香油，三缸共一千五百斤，
    // 費銀五萬餘兩，二百四十家燈油大戶年年供獻，民不堪命。
    next.knowledge.push(format!(
        "{}上元節陳設{}，三盞金燈每缸五百斤，油價昂累民，府縣差徭之弊由此而起",
        JINPING_PREFECTURE, GHEE_LANTERN_OIL
    ));

    // 唐僧被攝——正月十五，唐僧在金燈橋上禮拜「佛像」，被妖風攝去
    // 玄英洞，此即第 76 難「玄英洞受苦」之起因。
    next.knowledge.push(format!(
        "{}趁夜風起，將{}攝入{}，三怪欲割其肉煎油食用",
        JINPING_PREFECTURE,
        CharacterId::TANG_SANZANG,
        XUANYING_CAVE
    ));
    next.knowledge.push(format!(
        "{}認得{}是聖僧之身，故連油並師父一風攝去",
        JINPING_PREFECTURE, CharacterId::TANG_SANZANG
    ));

    // 四值功曹傳報——唐僧貪歡失覺，功曹隱像化形，傳言青龍山玄英洞三怪。
    next.knowledge.push(format!(
        "{}傳報：{}有山曰{}，洞曰{}，三怪名{}、{}、{}，犀牛成精，假變佛像騙油",
        FOUR_VALUE_MINISTERS,
        JINPING_PREFECTURE,
        QINGLONG_MOUNTAIN,
        XUANYING_CAVE,
        PIHAN_KING,
        PISHU_KING,
        PIDUST_KING
    ));

    // 行者獨戰三怪——單棒迎敵，斗經百五十合勝負未分，日暮眾妖圍垓，
    // 行者敗回，八戒、沙僧急欲同往。
    next.knowledge.push(format!(
        "{}獨戰{}、{}、{}三怪，斗經百五十合不分勝負，日暮敗回{}，八戒沙僧急欲同往解救",
        CharacterId::SUN_WUKONG,
        PIHAN_KING,
        PISHU_KING,
        PIDUST_KING,
        CIYUN_TEMPLE
    ));

    // 劫難簿「玄英洞受苦」（第 76 難）——此回起因。
    let _karma = TribulationId::of(76);

    // 唐僧被攝——此難持續至第 92 回，四星挾捉犀牛怪。
    let _captured = CharacterId::TANG_SANZANG;
}
