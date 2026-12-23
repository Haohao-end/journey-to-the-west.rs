//! 第十六回：觀音院僧謀寶貝　黑風山怪竊袈裟
//!
//! 唐僧、行者行至一寺院，乃「觀音禪院」。院主老僧二百七十歲，
//! 好弄袈裟，開庫展示七八百件錦繡，唐僧攜出錦襕袈裟，紅光滿室，
//! 眾僧無不讚嘆。老僧動奸心，假意借袈裟「細看一夜」，唐僧礙於
//! 行者鼓勵，勉強允諾。
//!
//! 老僧持袈裟哭無緣，欲謀奪此寶。廣智獻計殺僧滅口，廣謀曰：
//! 「此計不妙」，不如放火，教他走死無門，連馬一火焚之，
//! 袈裟遂成「傳家之寶」。眾僧搬柴圍禪堂，放火之際，行者覺察，
//! 使個法術，變作蜜蜂，潛至南天門，借廣目天王「辟火罩」，
//! 罩住唐僧、白馬、行李，却故意助風，教那火越燒越旺。
//! 正南二十里黑風山，黑風洞黑大王被火光驚醒，見火光沖天，
//! 不救火、不取水，見方丈中霞光寶氣，開包袱一見，正是錦襕袈裟，
//! 遂趁亂盜走。
//!
//! 天明火熄，觀音院化為焦土。老僧尋不見袈裟，撞牆而死。
//! 行者搜檢眾僧二百三十人，並無袈裟蹤跡。院主坦言東南黑風山
//! 黑風洞黑大王是個妖精。行者斷定袈裟必被那黑怪趁亂擄去，
//! 遂駕雲直上黑風山尋寶，唐僧在禪堂中焦急等候。
use crate::world::{CharacterId, ItemId, WorldState};
use crate::TribulationId;

/// 觀音禪院——老院主好弄袈裟，最終火毀。
const GUANYIN_TEMPLE: &str = "觀音禪院";

/// 黑風山——黑風洞所在，袈裟被竊之地。
const BLACK_WIND_MOUNTAIN: &str = "黑風山";

/// 黑風洞——黑大王巢穴，袈裟被竊。
const BLACK_WIND_CAVE: &str = "黑風洞";

/// 老院主——二百七十歲，好弄袈裟，貪心喪命。
const ABBOT: &str = "老院主";

/// 廣智——院中小和尚，獻殺僧奪寶之計。
const GUANG_ZHI: &str = "廣智";

/// 廣謀——院中小和尚，獻放火奪寶之計。
const GUANG_MO: &str = "廣謀";

/// 黑大王——黑風山妖，盜袈裟。
const BLACK_KING: &str = "黑大王";

/// 辟火罩——南天門廣目天王之物，行者借之護唐僧。
const FIRE_PROTECTING_COVER: &str = "辟火罩";

/// 大火——观音院化為焦土。
const FIRE_AT_GUANYIN_TEMPLE: &str = "观音院大火";

/// 播放第十六回：觀音院謀寶、火燒禪堂、袈裟被竊。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 袈裟被竊——世界事實，為第十七回收回埋下伏筆。
    state.knowledge.push("錦襕袈裟被黑風山怪竊走".to_string());

    // 觀音禪院火毀——老院主撞牆而死，衆僧罹難。
    state
        .knowledge
        .push("觀音禪院火毀，老院主撞牆而死".to_string());

    // 黑風洞——袈裟暫落妖手。
    if !state.locations.iter().any(|l| l.contains(BLACK_WIND_CAVE)) {
        state.locations.push(BLACK_WIND_CAVE.to_string());
    }

    // 行者借辟火罩——護唐僧、白馬、行李，却故意助風。
    state
        .knowledge
        .push("行者借廣目天王辟火罩，護唐僧、白馬、行李".to_string());

    // 劫難簿：失卻袈裟（第 11 難）。

    // 唐僧隨身法寶——此時袈裟已失。
    let _kasaya_stolen = ItemId::KASAYA;

    let _tang = CharacterId::TANG_SANZANG;
    let _monkey = CharacterId::SUN_WUKONG;
    state.tribulations.push(TribulationId::of(11));
}
