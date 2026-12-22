//! 第八一回：鎮海寺心猿知怪　黑松林三眾尋師
//!
//! 師徒投宿鎮海禪林寺，唐僧偶感風寒，臥病三日。寺中僧眾夜夜驚哭：有妖
//! 邪潛入，已吞食六名小僧。行者燈下捉得妖邪，乃是一只花鞋所化的女怪——
//! 黑松林綁綁女子。戰酣，女怪遺鞋遁走，乘夜攝唐僧而去，陷空山無底洞。
//! 行者尋至黑松林，遇山神土地，始知千里之外有無底洞。三眾跨馬揚鞭，
//! 直望陷空山尋師。
use crate::world::{Character, WorldState};

use crate::TribulationId;

/// 鎮海禪林寺——師徒投宿之所。
const ZHENHAI_TEMPLE: &str = "鎮海禪林寺";

/// 黑松林——唐僧被攝之處，行者尋師所經。
const HEISONG_FOREST: &str = "黑松林";

/// 陷空山——女怪巢穴所在。
const XIANKONG_MOUNTAIN: &str = "陷空山";

/// 無底洞——女怪老巢，深三百餘里。
const WUDI_CAVE: &str = "無底洞";

/// 女怪本相——花鞋成精。
const FLOWER_SHOE_DEMON: &str = "花鞋女怪";

/// 播放第八一回：鎮海寺知怪，黑松林尋師。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 鎮海禪林寺寄居——唐僧偶感風寒，臥病三日。
    if !next.locations.iter().any(|l| l.contains(ZHENHAI_TEMPLE)) {
        next.locations.push(ZHENHAI_TEMPLE.to_string());
    }

    // 妖邪潛入寺中，吞食六僧——行者燈下識破，乃花鞋所化女怪。
    next.knowledge.push(format!(
        "{}發生：妖邪潛入，吞食六名小僧；行者識破{}，乃花鞋成精",
        ZHENHAI_TEMPLE, FLOWER_SHOE_DEMON
    ));

    // 女怪遺鞋中計、乘夜攝唐僧而去——陷空山無底洞。
    next.knowledge.push(format!(
        "唐僧為{}所攝，陷於{}{}",
        FLOWER_SHOE_DEMON, XIANKONG_MOUNTAIN, WUDI_CAVE
    ));

    // 山神土地告知：女怪去處在正南千里之外。
    next.knowledge.push(format!(
        "山神土地言：{}{}居正南千里之外",
        FLOWER_SHOE_DEMON, XIANKONG_MOUNTAIN
    ));

    // 黑松林尋師——行者、八戒、沙僧同往陷空山。
    for place in [HEISONG_FOREST, XIANKONG_MOUNTAIN].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 唐僧被女怪所攝，暫時離群——其救援將在第八三回由悟空完成。
    let _tang = Character::tang_sanzang();
    next.tribulations.push(TribulationId::of(72));
}
