//! 第八三回：心猿識得丹頭　姹女還歸本性
//!
//! 行者翻入女怪腹中，拳打腳踢，姹女疼痛難忍，只好把唐僧背出洞口。
//! 外有八戒、沙僧接應，一應一合，唐僧脫險。豈料女怪中途反悔，復攝唐僧
//! 與行囊白馬而去。行者尋至，卻不見唐僧蹤影，只見供桌上一座金字牌位：
//! 「尊父李天王之位」「尊兄哪吒三太子位」。行者豁然貫通——姹女本是李靖
//! 義女、哪吒義妹，金鼻白毛老鼠精也。行者執牌位直上靈霄寶殿告御狀，
//! 天王不認，哪吒以劍架刀。真相大白：此女三百年前偷食如來香花寶燭，
//! 被降不死，拜父王為義父，改名半截觀音、地涌夫人。天王點兵，同降陷空山。
//! 行者尋得後花園深穴，哪吒率天兵一擁而入，僧寶俱獲，姹女還歸本性。
use crate::world::WorldState;

use crate::TribulationId;

/// 陷空山——無底洞所在，姹女還歸本性之地。
const XIANKONG_MOUNTAIN: &str = "陷空山";

/// 無底洞——女怪老巢。
const WUDI_CAVE: &str = "無底洞";

/// 李天王——天降靈霄，擒妖之尊。
const TIAN_WANG: &str = "李天王";

/// 哪吒太子——以劍架刀，真相大白。
const NEZHA: &str = "哪吒太子";

/// 金鼻白毛老鼠精——姹女本相，還歸本性。
const RAT_DEMON: &str = "金鼻白毛老鼠精";

/// 半截觀音——姹女因偷香花寶燭得名。
const HALF_GUANYIN: &str = "半截觀音";

/// 地涌夫人——姹女下界所改之名。
const DIYONG_LADY: &str = "地涌夫人";

/// 播放第八三回：心猿識得丹頭，姹女還歸本性。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 陷空山、無底洞。
    for place in [XIANKONG_MOUNTAIN, WUDI_CAVE].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 女怪中途反悔，復攝唐僧而去——行者尋至牌位，識得丹頭。
    next.knowledge.push(format!(
        "{}途中反悔，復攝唐僧與行囊白馬而去；行者執牌位告御狀",
        RAT_DEMON
    ));

    // 哪吒以劍架刀，天王不認女——真相大白。
    next.knowledge.push(format!(
        "{}以劍架刀；{}道破{}本相：昔偷如來香花寶燭，拜{}為義父",
        NEZHA, TIAN_WANG, RAT_DEMON, TIAN_WANG
    ));

    // 金鼻白毛老鼠精還歸本性。
    next.knowledge.push(format!(
        "{}曾拜{}、{}，改名{}、{}；今天王點兵，歸正本性",
        RAT_DEMON, TIAN_WANG, NEZHA, HALF_GUANYIN, DIYONG_LADY
    ));

    // 唐僧得救，行囊白馬俱還——一應一合，僧寶團圓。
    next.knowledge
        .push("唐僧復還三眾，行囊白馬俱完".to_string());

    // 劫難簿——無底洞遭困（第六十九難）至此畫句。

    // 李天王、哪吒太子降妖——天上神將登場。
    let _ = crate::world::CharacterId::TIANZUN; // 天尊之位，代指天上降妖之力
    next.tribulations.push(TribulationId::of(75));
}
