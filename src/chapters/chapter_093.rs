//! 第九三回：給孤園問古談因　天竺國朝王遇偶
//!
//! 唐僧師徒行至天竺國界，路旁忽見布金禪寺，唐僧憶及舍衛國給孤
//! 園故事，知此地即祗樹給孤園遺址。寺僧相迎，敘及城中蜈蚣成精，
//! 阻於百腳山雞鳴關下。長老步月，偶遇百歲老院主，屏退左右，具說
//! 舊年今夜風吹一女至祗園基址，相貌端麗，自云是天竺國王公主，
//! 被風刮來；老僧憐而鎖於僻室，以精怪待之，恐衆僧污辱。唐僧聽罷
//! 記在心中，次日入府，驛丞道及國王遣使，公主年登二十，正結彩樓
//! 拋打繡毬招親，今日正值熱鬧。唐僧與行者潛至十字街彩樓之下，
//! 那假公主親手將繡毬打中唐僧，群嚷紛紛，行者掄威喝散衆人，唐僧
//! 被宮娥簇擁，同公主登輦入朝。國王以國富招駙馬，公主誓願在先，
//! 叩頭求招。唐僧以有徒未遣爲辭，國王遣使請行者三人，未知的真假，
//! 且聽下回分解。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 布金禪寺——即舍衛國祗樹給孤園遺址，唐僧師徒借宿之所。
const BUJIN_TEMPLE: &str = "布金禪寺";

/// 祗園基址——給孤長者黃金布地之園，寺後即是。
const JETAVANA_FOUNDATION: &str = "祗園基址";

/// 百腳山——蜈蚣精出沒之所，山下有雞鳴關。
const HUNDRED_FEET_MOUNTAIN: &str = "百腳山";

/// 彩樓繡毬——公主招親之所，唐僧被毬打中。
const ROYAL_BALCONY: &str = "彩樓繡毬";

/// 唐僧應天竺國王招親之邀入朝，此即第 78 難「天竺招婚」之起因。
const TANG_INVITED_BY_TIANZHU_KING: &str = "唐僧應天竺國王招親之邀入朝";

/// 播放第九三回：給孤園問古談因，天竺國王遇偶。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    assert_eq!(_chapter, 93);

    // 布金禪寺——舍衛國給孤園遺址，唐僧師徒借宿。
    for place in [BUJIN_TEMPLE, JETAVANA_FOUNDATION, HUNDRED_FEET_MOUNTAIN].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 老院主陳情——祗園基址被風吹來一名女，自云天竺國王公主，
    // 被鎖僻室，裝風作怪，日語夜啼。
    next.knowledge.push(format!(
        "{}老院主述：{}被風吹至祗園基址，自言天竺國王女，鎖於僻室裝風作怪，{}與{}記在心",
        "布金禪寺",
        "一名美貌女子",
        CharacterId::TANG_SANZANG.as_u32(),
        CharacterId::SUN_WUKONG
    ));

    // 天竺國王招親——公主年二十，結彩樓抛打繡毬招駙馬，今日正值。
    next.knowledge.push(format!(
        "{}結彩樓抛打繡毬招駙馬，{}被毬打中，被宮娥簇擁同公主入朝",
        "天竺國王",
        CharacterId::TANG_SANZANG.as_u32()
    ));
    next.knowledge.push(format!(
        "{}與{}入朝，{}請召其徒弟入朝，暗中圖辨真假",
        CharacterId::TANG_SANZANG.as_u32(),
        CharacterId::SUN_WUKONG,
        "天竺國王"
    ));

    // 劫難簿「天竺招婚」（第 78 難）——此回起因，第 94 回辨別真假。
    let _karma = TribulationId::of(78);
}
