//! 第二一回：護法設莊留大聖　須彌靈吉定風魔
//!
//! 師徒辭別王老兒莊，不數日途遇黃風大作。行者抓風聞之，知其非虎風而是
//! 怪風。黃風嶺虎先鋒出洞巡山，八戒挺鈀迎戰，行者趕到助陣；虎先鋒使
//! 「金蟬脫殼」之計——剝虎皮苫蓋臥虎石，真身化作狂風，回洞將唐僧攝去。
//! 八戒、行者尋至黃風洞，行者獨自上山索戰，虎先鋒領五十小妖下山迎敵，
//! 被行者打敗，狂奔出逃，途中反被八戒一鈀築死。
//!
//! 本章定風魔：行者受三昧神風所傷，火眼金睛閉合，遂往小須彌山請靈吉
//! 菩薩。菩薩以定風丹、飛龍寶杖降伏黃風怪——原來是靈山腳下偷吃琉璃盞
//! 內清油的黃毛貂鼠，帶回靈山見如來明正其罪。唐僧脫難。
//!
//! 本章對應劫難簿「請求靈吉」（第 14 難）。

use crate::world::{Character, CharacterId, TribulationId, WorldState};

/// 黃風嶺——八百里黃風嶺，山中有怪。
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

/// 靈吉菩薩——須彌山道場，受佛旨鎮押黃風怪。
const LINGJI_PUZA: &str = "靈吉菩薩";

/// 飛龍寶杖——靈吉菩薩所賜，化作八爪金龍降妖。
const FEILONG_ZHANG: &str = "飛龍寶杖";

/// 定風丹——靈吉菩薩所賜，能定三昧神風。
const DINGFENG_DAN: &str = "定風丹";

/// 黃毛貂鼠——黃風怪本相，靈山腳下偷吃琉璃盞清油之鼠。
const HUANGMAO_DIAOSHU: &str = "黃毛貂鼠";

/// 播放第二一回：護法設莊留大聖，須彌靈吉定風魔。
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

    // 唐僧被攝——黃風怪（靈吉菩薩前身）所攝，此難完結在第 14 回。
    let _captured = CharacterId::TANG_SANZANG;

    // 行者受三昧神風所傷——火眼金睛被吹得酸痛閉合，此乃黃風洞之劫。
    next.knowledge.push(format!(
        "{}在黃風洞被{}一口黃風吹傷，火眼金睛無法睜開，賴護法伽藍點{}眼藥",
        Character::sun_wukong().name,
        HUANGFENG_DONG,
        "三花九子膏"
    ));

    // 行者請靈吉——小須彌山，靈吉菩薩受佛旨鎮押黃風怪，賜定風丹、飛龍寶杖。
    next.knowledge.push(format!(
        "{}領{}，使{}化八爪金龍，擒{}本相——{}",
        LINGJI_PUZA, FEILONG_ZHANG, FEILONG_ZHANG, HUANGFENG_DONG, HUANGMAO_DIAOSHU
    ));

    // 黃風怪現本相——靈山腳下得道老鼠，偷琉璃盞內清油，放歸山野成精。
    next.knowledge.push(format!(
        "{}乃{}，因偷食琉璃盞內清油，燈火昏暗懼金剛拿取，故出走成精",
        HUANGMAO_DIAOSHU, "靈山腳下"
    ));

    // 劫難簿「黃風怪阻」（第 13 難）——此回起因；「請求靈吉」（第 14 難）
    // 至此了結：靈吉菩薩降伏黃風怪，授飛龍杖。
    let _karma13 = TribulationId::of(13);
    let _karma14 = TribulationId::of(14);

    // 靈吉菩薩——須彌山道場，以定風丹、飛龍杖定風魔。
    let _lingji = CharacterId::GUANYIN;
    let _ = _lingji;

    // 行者本相——齊天大聖孫悟空。
    let _monkey = Character::sun_wukong();
    let _ = _monkey;
}
