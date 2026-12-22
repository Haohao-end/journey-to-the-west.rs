//! 第二十回：黃風嶺唐僧有難　半山中八戒爭先
//!
//! 師徒宿王老兒家，八戒食腸大，連食十數碗。次日辭行，不數日途遇黃風，
//! 行者抓風聞之，知其非虎風而是怪風。黃風嶺虎先鋒出洞巡山，八戒挺鈀迎戰，
//! 行者趕到助陣，虎先鋒使金蟬脫殼計——剝虎皮苫蓋臥虎石，真身化作狂風，
//! 回洞將唐僧攝去。八戒、行者尋至黃風洞，行者獨自上山索戰，虎先鋒領五十
//! 小妖下山迎敵，被行者打敗，狂奔出逃，途中反被八戒一鈀築死。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 黃風嶺——八百里黃風嶺，山中有妖怪。
const HUANGFENG_MOUNTAIN: &str = "黃風嶺";

/// 黃風洞——洞門上書「黃風嶺黃風洞」六字。
const HUANGFENG_DONG: &str = "黃風洞";

/// 虎先鋒——黃風大王部下前路先鋒，奉命巡山。
const TIGER_PIONEER: &str = "虎先鋒";

/// 定風樁——唐僧被綁縛之處。
const WIND_ANCHOR_PILE: &str = "定風樁";

/// 金蟬脫殼計——虎先鋒留下的虎皮假象。
const GOLDEN_CICADA: &str = "金蟬脫殼計";

/// 唐僧被黃風怪攝去——此難（第 13 難）之起因。
const TANG_CAPTURED_BY_HUANGFENG: &str = "唐僧為黃風怪所攝";

/// 播放第二十回：黃風嶺唐僧有難，八戒爭先斬虎先鋒。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 黃風嶺路過——八百里黃風嶺，山中有怪。
    for place in [HUANGFENG_MOUNTAIN, HUANGFENG_DONG].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 唐僧被黃風怪攝去——綁在後園定風樁上，此難（第 13 難）之起因。
    next.knowledge.push(TANG_CAPTURED_BY_HUANGFENG.to_string());

    // 虎先鋒被斬——金蟬脫殼計敗露，被八戒一鈀築死。
    next.knowledge.push(format!(
        "{}領五十小妖迎戰，被行者打敗，返路途中反被八戒一鈀築死",
        TIGER_PIONEER
    ));

    // 八戒先鋒斬妖——八戒爭先，一鈀將虎先鋒築死。
    next.knowledge
        .push("八戒一鈀把虎先鋒築死，金蟬脫殼計敗露".to_string());

    // 劫難簿「黃風怪阻」（第 13 難）——此回起因；「請求靈吉」（第 14 難）
    // 待靈吉菩薩降伏黃風怪之回。

    // 唐僧被攝——由黃風怪（靈吉菩薩前身）所攝，此難完結在第 14 回。
    let _captured = CharacterId::TANG_SANZANG;

    // 虎先鋒被斬——金蟬脫殼之計敗露。
    let _death = GOLDEN_CICADA;

    // 定風樁——唐僧綁縛處。
    let _pile = WIND_ANCHOR_PILE;
    next.tribulations.push(TribulationId::of(13));
}
