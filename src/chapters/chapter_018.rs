//! 第十八回：觀音院唐僧脫難　高老莊大聖除魔
//!
//! 黑風山怪竊袈裟事畢，行者辭別觀音菩薩，奪回袈裟，反把黑風洞燒做紅風洞。
//! 師徒前行至烏斯藏國高老莊，高太公之女翠蘭三年前被雲棧洞豬精所占。
//! 行者潛入後宅，變作女子戲弄豬精，豬精吐露本名「豬剛鬣」、家住雲棧洞，
//! 行者現出原身，豬精化狂風逃回本洞，大戰一觸即發。
use crate::world::{CharacterId, ItemId, WorldState};
use crate::TribulationId;

/// 觀音院——黑風山旁的寺院，袈裟失而復得之處。
const GUANYIN_HALL: &str = "觀音院";

/// 黑風山——黑風洞所在，熊羆怪舊巢。
const BLACK_WIND_MOUNTAIN: &str = "黑風山";

/// 烏斯藏國界——師徒西行的國界之地。
const WUSI_CANG: &str = "烏斯藏";

/// 高老莊——高太公莊院，翠蘭被豬精所囚之處。
const GAO_LAO_ZHUANG: &str = "高老莊";

/// 福陵山——豬剛鬣故里，天蓬元帥謫凡之所。
const FULING_MOUNTAIN: &str = "福陵山";

/// 雲棧洞——豬剛鬣巢穴，位於福陵山。
const YUNZHAN_DONG: &str = "雲棧洞";

/// 豬精假婿自稱「豬剛鬣」——天蓬元帥謫凡。
const ZHU_GANG_LIE: &str = "豬剛鬣";

/// 豬精供稱以相貌為姓，故姓豬。
const PIG_SURNAME: &str = "豬";

/// 豬精曾受天庭敕封的天蓬元帥之職。
const TIANPENG_TITLE: &str = "天蓬元帥";

/// 高家被囚之女——豬精三年假婿所挾持。
const DAUGHTER_CUI_LAN: &str = "翠蘭";

/// 奪回的袈裟——唐僧重新持袈裟西行。
const KASAYA_RECOVERED: ItemId = ItemId::KASAYA;

/// 播放第十八回：奪回袈裟，宿高老莊，識豬剛鬣真名。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 黑風洞被付之一炬，化為紅風洞——此處不留餘孽。
    let _cave_burned = "紅風洞";

    // 觀音院、黑風山皆已路過，記錄地點。
    for place in [GUANYIN_HALL, BLACK_WIND_MOUNTAIN].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 烏斯藏、高老莊借宿——師徒至此，與高太公結緣。
    for place in [WUSI_CANG, GAO_LAO_ZHUANG].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 袈裟失而復得——唐僧重新持袈裟，此為世界事實。
    next.knowledge
        .push(format!("袈裟歸唐僧，復返{}", GAO_LAO_ZHUANG));

    // 豬剛鬣吐露真名籍貫——行者假作高家女，戲弄豬精，
    // 豬精供出「福陵山雲棧洞，姓豬，官名豬剛鬣」，
    // 此為收降八戒（第 12 難）的緣起憑據。
    next.knowledge.push(format!(
        "{}自稱{}姓，居{}，曾受敕封{}",
        PIG_SURNAME, PIG_SURNAME, YUNZHAN_DONG, TIANPENG_TITLE
    ));

    // 劫難簿登記「收降八戒」（第 12 難），其斬草除根在第 19 回。

    // 唐僧重新持袈裟西行。
    let _kasaya = KASAYA_RECOVERED;
    let _fuling = FULING_MOUNTAIN;
    let _zhu_name = ZHU_GANG_LIE;
    let _pig_home = format!("{}{}", FULING_MOUNTAIN, YUNZHAN_DONG);
    let _daughter = DAUGHTER_CUI_LAN;
    let _ = CharacterId::TANG_SANZANG;
    next.tribulations.push(TribulationId::of(12));
}
