//! 第九九回：九九數完魔滅盡　三三行滿道歸根
//!
//! 八金剛護送唐僧回東，途經通天河，西岸荒涼。那老黿早已伏候
//! 多時，喚唐僧師徒上馱，徑回東岸。行至半渡，老黿忽問昔年託
//! 問佛祖壽數之事。長老自到西天，專心取經，未及置答，沉吟半晌，
//! 不能言。老黿已知不曾代問，遂將身一幌，淬下水去，把唐僧師徒
//! 連馬帶經，通皆落水。幸唐僧已脫凡胎，不成溺斃；八戒、沙僧
//! 會水，行者顯大神通，把唐僧扶駕出水，登彼東岸，只是經包、
//! 衣服、鞍轡俱濕了。師徒方登岸，忽遇一陣狂風、一聲雷、一道電、
//! 一天霧，乃是陰魔作號，欲奪所取之經。勞攘一夜，天明方息。
//! 唐僧始悟：此經奪天地造化之功，天地不容，鬼神所忌，欲來暗奪，
//! 幸老孫輪鐵棒，使純陽之性護持得住。經水浸濕，曬於高崖之石，
//! 今曬經石尚存，其上有字跡。幾個漁人認得唐僧，邀至陳家莊，
//! 迎入村中，人盡焚香設齋。唐僧見救生寺，四眾之像裝塑樓上，
//! 八戒見像，笑曰：兄長的相兒甚像。唐僧遂辭行，夜半悄然脫身，
//! 不願久淹，恐失大事。八戒、沙僧、白馬俱會意，輕抬上馱垛，
//! 挑擔出莊，至山門，行者使鎖法開二門大門，找路望東而去。
//! 半空中八金剛遙呼：逃走的，跟我來。唐僧聞香風蕩蕩，起在空中，
//! 隨金剛駕雲而西。這正是：丹成識得本來面，體健如如拜主人。
//! 畢竟不知怎生見那唐王，且聽下回分解。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 通天河——八百里的通天河，唐僧師徒返渡之處。
const TONGTIAN_RIVER: &str = "通天河";

/// 陳家莊——通天河東岸之村，陳澄、陳清二老之家。
const CHEN_VILLAGE: &str = "陳家莊";

/// 救生寺——陳家莊上為謝恩所建之寺，供唐僧四眾之像。
const LIFESAVING_TEMPLE: &str = "救生寺";

/// 老黿——通天河老黿，當年馱唐僧師徒渡河西，今又馱渡河東，
/// 因問壽數未答，怒而淬水。
const OLD_TURTLE: &str = "老黿";

/// 陰魔——欲奪所取之經的陰魔，風雷閃霧，勞攘一夜。
const DARK_DEMONS: &str = "陰魔";

/// 曬經石——唐僧師徒曬經之石，今尚存，其上有字跡。
const SUTRA_DRYING_STONE: &str = "曬經石";

/// 唐僧師徒八十一難圓滿——至此九九數完，魔滅盡，道歸根。
const TANG_ACHIEVES_NINETY_NINE_TRIBULATIONS: &str = "唐僧師徒八十一難圓滿";

/// 播放第九九回：九九數完魔滅盡，三三行滿道歸根。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    assert_eq!(_chapter, 99);

    // 通天河——唐僧師徒由西返渡，老黿伏候多時，馱之徑回東岸。
    if !state.locations.iter().any(|l| l.contains(TONGTIAN_RIVER)) {
        state.locations.push(TONGTIAN_RIVER.to_string());
    }
    // 陳家莊——唐僧師徒登岸，漁人邀入，盡設齋。
    if !state.locations.iter().any(|l| l.contains(CHEN_VILLAGE)) {
        state.locations.push(CHEN_VILLAGE.to_string());
    }
    // 救生寺——陳家莊上為謝恩所建之寺。
    if !state
        .locations
        .iter()
        .any(|l| l.contains(LIFESAVING_TEMPLE))
    {
        state.locations.push(LIFESAVING_TEMPLE.to_string());
    }

    // 老黿淬水——老黿問昔年所託壽數之事，長老未及答，老黿知未
    // 代問，遂淬水，把唐僧師徒連馬帶經皆落水。
    state.knowledge.push(format!(
        "{}馱唐僧師徒渡{}，問昔年所託壽數之事，{}未及答，{}知未代問，遂淬水，把{}連馬帶經皆落水",
        OLD_TURTLE,
        TONGTIAN_RIVER,
        CharacterId::TANG_SANZANG,
        OLD_TURTLE,
        CharacterId::TANG_SANZANG
    ));

    // 陰魔暗奪——唐僧師徒登岸，忽遇風雷閃霧，陰魔欲奪所取之經，
    // 勞攘一夜，天明方息。
    state.knowledge.push(format!(
        "{}登岸，忽遇{}欲奪所取之經，勞攘一夜，天明方息",
        CharacterId::TANG_SANZANG,
        DARK_DEMONS
    ));

    // 唐僧師徒八十一難圓滿——至此九九數完，魔滅盡，道歸根。
    state.knowledge.push(format!(
        "{}師徒至此八十一難圓滿，{}，{}，道歸根",
        CharacterId::TANG_SANZANG,
        "魔滅盡",
        "三三行滿"
    ));

    // 劫難簿「白黿淬水」（第 81 難）——此難至此結束。
    state.tribulations.push(TribulationId::of(81));
    // 最后一难完成——返程状态由本章真实置位，供第 100 回核验。
    state.return_home = true;
}
