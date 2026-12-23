//! 第十二回：唐王秉誠修大會　觀音顯聖化金襕
//!
//! 太宗因水陸大會，集天下高僧，太史丞傅奕崇道毀佛，宰相蕭瑀力護佛法，
//! 遂定選舉高僧設壇主。會中選得玄奘——法名玄奘，小字江流，
//! 乃江流寺僧，金蟬子轉世，有德行、通經論。
//! 唐僧受封左僧綱、右僧綱、天下大闡都僧綱，賜五彩織金袈裟、毘盧帽。
//!
//! 玄奘於化生寺建七七四十九日水陸大會。南海觀音菩薩領如來旨，
//! 現「疥癩僧」相至長安街市賣袈裟、錫杖，先遇宰相蕭瑀，
//! 聞其崇佛好善，遂入朝覲。菩薩宣说袈裟好处、錫杖好处，
//! 及大乘佛法三藏「能超亡者昇天，能度難人脫苦」。
//! 太宗大喜，賜袈裟、錫杖與玄奘。菩薩獻颂，現救苦原身，
//! 乘祥雲而去。太宗問眾：「誰肯領朕旨意，上西天拜佛求經？」
//! 玄奘出班願往，太宗拜為御弟，賜紫金缽盂、銀騔馬，
//! 玄奘至雷音寺求取大乘經典，從此踏上西行取經之路。
use crate::world::{Character, CharacterId, ItemId, WorldState};
use crate::TribulationId;

/// 化生寺——水陸大會道場所在。
const HUASHENG_TEMPLE: &str = "化生寺";

/// 大唐皇帝——太宗。
const EMPEROR: &str = "太宗";

/// 觀音菩薩——南海普陀山觀音大士，化現賣袈裟僧人，授唐僧金襕袈裟。
const GUANYIN_BODHISATTVA: &str = "觀音菩薩";

/// 玄奘法師——法名玄奘，小字江流，金蟬子轉世，西行求經之主體。
const XUANZANG: &str = "玄奘";

/// 大乘佛法三藏——觀音菩薩所授，西行取經之目标。
const BUDDHA_DHAMMA: &str = "大乘佛法三藏";

/// 錦襕袈裟——觀音菩薩所持佛寶，唐王賜唐僧之寶服。
const KASAYA_TITLE: &str = "錦襕袈裟";

/// 九環錫杖——觀音菩薩所持第二件法寶。
const SIKKHA_STAFF: &str = "九環錫杖";

/// 紫金缽盂——唐王賜唐僧途中化齋之用。
const GOLDEN_BOWL: &str = "紫金缽盂";

/// 銀騔馬——唐王賜唐僧之遠行腳力。
const SILVER_HORSE: &str = "銀騔馬";

/// 唐僧西行求取大乘經典。
const JOURNEY_OUTLINE: &str = "西行取經";

/// 播放第十二回：觀音顯聖化金襕，唐僧受命西行。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) -> Result<(), String> {
    // 玄奘法師即唐僧——此回以 Character::tang_sanzang() 建立唐僧本體。
    let _tang = Character::tang_sanzang();

    // 唐僧受封僧綱，賜袈裟、毘盧帽——袈裟即 KASAYA。
    state
        .knowledge
        .push("玄奘受封天下大闡都僧綱，賜錦襕袈裟".to_string());

    // 化生寺水陸大會四十九日道場。
    if !state.locations.iter().any(|l| l.contains(HUASHENG_TEMPLE)) {
        state.locations.push(HUASHENG_TEMPLE.to_string());
    }

    // 唐僧持袈裟——世界事實，供後文「失卻袈裟」之對照。
    state.knowledge.push("唐僧持錦襕袈裟".to_string());

    // 觀音菩薩顯聖——賣袈裟、錫杖，現救苦原身，乘祥雲而去。
    state.knowledge.push(GUANYIN_BODHISATTVA.to_string());

    // 金襕袈裟的由來——觀音菩薩所持佛寶，非人間之物。
    state
        .knowledge
        .push(format!("袈裟出{}", GUANYIN_BODHISATTVA));

    // 九環錫杖——菩薩所持第二件法寶。
    state.knowledge.push(SIKKHA_STAFF.to_string());

    // 唐僧受命：西行求取大乘佛法三藏，以紫金缽盂化齋、銀騔馬代步。
    state
        .knowledge
        .push(format!("唐僧奉旨{}，取{}", JOURNEY_OUTLINE, BUDDHA_DHAMMA));

    // 唐僧之志——不取真經，誓不回國。
    state
        .knowledge
        .push("唐僧立誓不取真經，誓不回國".to_string());

    // 劫難簿：金蟬子本乃金蝉遭贬之因，此回宣揚佛法，正顯因緣。

    // 唐僧隨身法寶——金襕袈裟。
    let _kasaya = ItemId::KASAYA;

    // 西行團隊成立——唐僧奉旨，沙僧、八戒、悟空、白龍馬尚未隨隊，
    // 逐回收攏，劫難簿依 canonical_list() 登記。
    if state.pilgrims.contains(&CharacterId::TANG_SANZANG) {
        return Err("唐僧已入团队，不可重复登记".to_string());
    }
    state.pilgrims.push(CharacterId::TANG_SANZANG);
    state
        .knowledge
        .push("唐僧西行，团队成立，自此西行不輟".to_string());

    state.tribulations.push(TribulationId::of(1));
    state.tribulations.push(TribulationId::of(2));
    state.tribulations.push(TribulationId::of(3));
    state.tribulations.push(TribulationId::of(4));
    Ok(())
}
