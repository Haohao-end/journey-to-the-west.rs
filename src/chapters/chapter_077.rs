//! 第七七回：群魔欺本性　一體拜真如
//!
//! 三個魔頭齊出，與行者師徒三人在城東半山內大展神通，戰經多
//! 時，天色昏黑。八戒腿腳慢，被青獅砍傷，擒入城中，綑在金鑾
//! 殿下。沙僧被黃牙老象捲手擄去。行者獨戰三魔，縱筋斗雲逃走。
//! 三魔擄唐僧回城，將四眾綑在蒸籠內，命小妖輪流燒火，要蒸食
//! 唐僧。行者潛入雲端，拘喚北海龍王敖順，化一陣冷風護住蒸籠，
//! 以瞌睡蟲迷倒十個燒火小妖。行者乘勢解唐僧、八戒、沙僧，
//! 牵出龍馬，奪取行李，潛逃出城。行至淨牆邊，眾魔驚覺，趕至，
//! 八戒、沙僧、唐僧皆被擒回，唯行者脫走。
//! 行者回獅駝洞殺散小妖，變小妖混入城中打聽，知唐僧被藏在
//! 錦香亭鐵櫃中。行至金鑾殿，見八戒、沙僧被綑，兩下哭作一
//! 處，行者不勝悽慘，駕筋斗雲直往靈山求救。如來佛喚阿儺、迦葉
//! 宣文殊、普賢菩薩下山收魔，又親率五百羅漢、三千揭諦下山。
//! 行至獅駝城外，行者先下去叫戰，許敗不許勝，三魔出城來趕，
//! 落入如來金光陣中。文殊、普賢念動真言，青獅、白象皆現原形
//! 皈依。大鵬展翅欲逃，如來閃金光變作一點鮮血，大鵬一爪叼來，
//! 被如來反手按住，收為護法。行者直入城中，救出唐僧，一眾
//! 飽餐，收拾西行。
use crate::world::WorldState;

use crate::TribulationId;

const SHI_TUO_GUO: &str = "獅駝城";
const JIN_XIANG_TING: &str = "錦香亭";
const TIE_GUI: &str = "鐵櫃";
const LIN_SAN: &str = "靈山";
const QING_SHI: &str = "青獅";
const BAI_XIANG: &str = "白象";
const DA_PENG: &str = "大鵬金翅雕";

pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 第七十七回：群魔欺本性，一體拜真如。
    assert_eq!(_chapter, 77);

    // 劫難簿：第六十四難，請佛收魔。

    // 三魔齊出，與行者師徒戰經多時。八戒腿慢，被青獅砍傷擒
    // 獲，綑在金鑾殿下。沙僧被老象捲手擄去。
    state.knowledge.push(SHI_TUO_GUO.to_string());
    state.knowledge.push(QING_SHI.to_string());
    state.knowledge.push(BAI_XIANG.to_string());
    state.knowledge.push("八戒被綑".to_string());
    state.knowledge.push("沙僧被擄".to_string());

    // 行者獨戰三魔，見勢不能，縱筋斗雲逃走。
    state.knowledge.push("行者逃走".to_string());

    // 唐僧、八戒、沙僧皆被擄回城中。三魔命抬蒸籠，點火要蒸食
    // 四眾。行者潛入雲端，拘喚北海龍王護住蒸籠。
    state.knowledge.push("蒸籠".to_string());
    state.knowledge.push("北海龍王敖順".to_string());
    state.knowledge.push("瞌睡蟲".to_string());

    // 行者潛入城中，解唐僧、八戒、沙僧，牽出龍馬，奪取行李。
    state.knowledge.push("唐僧脫困".to_string());
    state.knowledge.push("行裝奪回".to_string());

    // 至淨牆邊，三魔驚覺，趕來擒回唐僧、八戒、沙僧，唯行者
    // 脫走。唐僧被藏在錦香亭鐵櫃中。
    state.knowledge.push(TIE_GUI.to_string());
    state.knowledge.push(JIN_XIANG_TING.to_string());
    state.knowledge.push("唐僧藏櫃".to_string());

    // 行者不勝悽慘，駕筋斗雲直往靈山求救。
    state.knowledge.push(LIN_SAN.to_string());

    // 如來喚阿儺、迦葉宣文殊、普賢下山。文殊、普賢各跨獅象，
    // 收服二魔。行者隨如來到獅駝城，大鵬展翅欲逃，如來金光
    // 一晃，大鵬被收為護法。
    state.knowledge.push("文殊收青獅".to_string());
    state.knowledge.push("普賢收白象".to_string());
    state.knowledge.push(DA_PENG.to_string());
    state.knowledge.push("如來收大鵬".to_string());

    // 行者直入城中，開櫃救出唐僧，一眾飽餐，收拾西行。
    state.knowledge.push("唐僧脫困".to_string());
    state.knowledge.push("收拾西行".to_string());
    state.tribulations.push(TribulationId::of(68));
}
