//! 第八二回：姹女求陽　元神護道
//!
//! 八戒探山，見二女怪井上打水。行者在旁提示：溫柔為先，不可魯莽相稱。
//! 八戒變化黑胖和尚前去套話，方知女怪乃陷空山無底洞小妖，奉老夫人之命
//! 取陰陽交媾之水，要設素筵席與唐僧成親——姹女求陽，圖長生也。八戒回報，
//! 師徒定計，尾隨二怪入山，直至牌樓前，見「陷空山無底洞」六字。
//! 行者變蒼蠅潛入洞中，見唐僧端坐，親口吐露堅拒妖惑之志：真陽一喪，
//! 身墮輪迴。行者遂施變化，先變螫蜂打翻筵席，再扮紅桃，乘妖精一口吞下
//! 之際，翻入其腹中。
//!
//! 本章對應劫難簿「姹女求陽」（第八十二難），由 `canonical_list()` 統一
//! 登記，本回不再重複登記劫難。
use crate::world::WorldState;

use crate::TribulationId;

/// 陷空山——無底洞所在，姹女求陽之地。
const XIANKONG_MOUNTAIN: &str = "陷空山";

/// 無底洞——女怪老巢，深三百餘里。
const WUDI_CAVE: &str = "無底洞";

/// 二女怪——井上打水的小妖。
const TWO_FEMAL_DEMONS: &str = "二女怪";

/// 女怪本相——花鞋成精，素以「姹女」求唐僧元陽。
const FLOWER_SHOE_DEMON: &str = "花鞋女怪";

/// 播放第八二回：姹女求陽，元神護道。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 陷空山、無底洞——姹女求陽之地。
    for place in [XIANKONG_MOUNTAIN, WUDI_CAVE].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 八戒變化、套話——得知女怪要唐僧成親，真陽喪則墮輪迴。
    next.knowledge.push(format!(
        "八戒變黑胖和尚，套出{}之言：{}攝唐僧於{}，設素筵，欲與成親，求陽長生",
        TWO_FEMAL_DEMONS, FLOWER_SHOE_DEMON, WUDI_CAVE
    ));
    next.knowledge
        .push(format!("唐僧立志：真陽一喪，身墮輪迴；金蟬再世，不改西行"));

    // 行者潛入、螫蜂打筵——姹女求陽被護道元神所破。
    next.knowledge.push(format!(
        "行者變蒼蠅潛入，繼而化螫蜂打翻筵席；{}執意不從，元神護道",
        FLOWER_SHOE_DEMON
    ));

    // 行者變紅桃，被妖精吞入腹中——腹中高呼，姹女駭懼。
    next.knowledge.push(format!(
        "行者復化紅桃，{}不察，吞桃之際悟空已入其腹",
        FLOWER_SHOE_DEMON
    ));

    // 唐僧堅守元陽，元神護道。
    next.tribulations.push(TribulationId::of(73));
    next.tribulations.push(TribulationId::of(74));
}
