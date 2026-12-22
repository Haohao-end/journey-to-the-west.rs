//! 第二三回：三藏不忘本　四聖試禪心
//!
//! 師徒四人西行，秋風淅淅，日落天晚，望見山莊燈火。黎山老母、觀音
//! 菩薩、文殊、普賢四聖顯化，化作一婦人携三女（真真、愛愛、憐憐）
//! 招婿：母稱寡婦賈莫，有良田千頃、家貲萬貫，願招四眾中一人作婿，
//! 共享榮華。
//!
//! 唐僧不為所動，瞑目寧心；行者佯狂不答；沙僧堅稱寧死也要西天；
//! 唯八戒心癢難撓，貪戀富貴美色，自願招贅，撞天婚撈不着姑娘，又換
//! 珍珠鑲錦汗衫，反被繩緊繃倒，懸吊古柏樹上一夜。次日晨起四聖顯形
//! 揭帖，八戒羞愧受教，師徒續行。
//!
//! 本章對應劫難簿「四聖顯化」（第 17 難）。
use crate::world::sun_wukong;
use crate::world::{Character, WorldState};
use crate::TribulationId;

/// 黎山老母——四聖顯化之首，化老嫗招婿試禅心。
const LISHAN_LAOMU: &str = "黎山老母";

/// 四聖——黎山老母、觀音菩薩、文殊菩薩、普賢菩薩顯化。
const FOUR_SAGES: &str = "四聖";

/// 招婿婦人——賈姓寡婦，攜三女真真、愛愛、憐憐，假托招婿。
const SAGE_MOTHER: &str = "招婿寡婦";

/// 三女——真真、愛愛、憐憐，四聖化身。
const THREE_DAUGHTERS: &str = "真真、愛愛、憐憐";

/// 珍珠鑲錦汗衫——四聖所施幻術，八戒穿上被繩緊繃，吊於樹上。
const EMBROIDERED_SHIRT: &str = "珍珠鑲錦汗衫";

/// 古柏——八戒被吊掛之樹。
const OLD_CYPRESS: &str = "古柏";

/// 播放第二三回：三藏不忘本，四聖試禪心。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 四聖顯化——黎山老母、觀音、文殊、普賢化一婦人三女，試四眾禪心。
    next.knowledge.push(format!(
        "{}以{}試四眾禪心：{}假托招婿，共享榮華富貴",
        LISHAN_LAOMU, FOUR_SAGES, SAGE_MOTHER
    ));

    // 唐僧守正——不為富貴美色所動，瞑目寧心，寂然不答。
    next.knowledge.push(format!(
        "{}見婦人招贅之誘，瞑目寧心，如痴如蠢，寂然不答",
        "唐僧"
    ));

    // 行者佯狂——識破機關，以狂言戲之，不落窠臼。
    next.knowledge.push(format!(
        "{}識破機關，佯狂不應，反以言語戲弄八戒",
        sun_wukong().name
    ));

    // 沙僧守戒——寧死不肯招贅，誓往西天。
    next.knowledge.push(format!(
        "{}堅辭：寧死也要往西天去，決不干欺心之事",
        Character::sha_wujing().name
    ));

    // 八戒中計——貪戀富貴，自願招贅；撞天婚撈不着姑娘，珍珠鑲錦
    // 汗衫上身被繩緊繃，懸吊古柏樹上一夜。
    next.knowledge.push(format!(
        "{}貪戀富貴美色，主動應承招贅；撞天婚撈不着姑娘，又換{}，反被繩緊繃，吊掛{}一夜",
        Character::zhu_bajie().name,
        EMBROIDERED_SHIRT,
        OLD_CYPRESS
    ));

    // 八戒受罰——次日晨起，四聖顯形揭帖，八戒羞愧受教，師徒續行。
    next.knowledge.push(format!(
        "{}被吊樹上一夜，次日受四聖揭帖點化，羞愧誓不再妄為",
        Character::zhu_bajie().name
    ));

    // 劫難簿「四聖顯化」（第 17 難）——八戒受罰，眾禪心得以考驗。

    let _monkey = sun_wukong();
    let _pig = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
    next.tribulations.push(TribulationId::of(17));
}
