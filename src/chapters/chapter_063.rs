//! 第六三回：二僧蕩怪鬧龍宮　群聖除邪獲寶貝
//!
//! 行者偕八戒提攜二妖上亂石山碧波潭，迫萬聖龍王獻還塔寶。九頭駙馬
//! 挺月牙鏟出戰，八戒背後偷襲不果，反被九頭蟲咬鬃擄入碧波潭。行者
//! 變蟹潛入龍宮，偷回八戒釘鈀。八戒破宮而入，行者擊斃老龍。二郎顯
//! 聖率梅山六兄弟來援，細犬咬傷九頭蟲之首，九頭蟲敗走北海。行者變
//! 作九頭蟲模樣，騙取舍利佛寶與九葉靈芝二匣而歸。金光寺寶塔重光。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 碧波潭——亂石山下水府，萬聖龍王所居。
const BIBOTAN: &str = "碧波潭";

/// 萬聖龍王——碧波潭龍王，奪塔寶之罪魁。
const DRAGON_KING: &str = "萬聖龍王";

/// 九頭駙馬——九頭蟲，龍王之婿。
const NINE_HEAD_BRIDEGROOM: &str = "九頭駙馬";

/// 萬聖宮主——龍王之女。
const PRINCESS_WANSHENG: &str = "萬聖宮主";

/// 舍利佛寶——塔寶，安於金光寺塔頂寶瓶。
const SHELI_FUBAO: &str = "舍利佛寶";

/// 九葉靈芝草——溫養舍利之草。
const JIUYE_LINGZHI: &str = "九葉靈芝";

/// 播放第六三回：二僧蕩怪鬧龍宮，群聖除邪獲寶貝。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 碧波潭龍宮——二僧索寶鬧水府。
    if !state.locations.iter().any(|l| l.contains(BIBOTAN)) {
        state.locations.push(BIBOTAN.to_string());
    }

    // 鬧龍宮——八戒破殿打將，行者潛入偷鈀，老龍被擊斃。
    state
        .knowledge
        .push("豬八戒與孫行者鬧碧波潭龍宮，老龍被擊斃".to_string());

    // 群聖助戰——二郎顯聖率梅山六兄弟、細犬同來。
    state
        .knowledge
        .push("二郎顯聖率梅山六兄弟、細犬助戰，九頭蟲被咬傷敗走".to_string());

    // 獲寶貝——舍利佛寶、九葉靈芝由行者詐取而歸，塔寶重光。
    state
        .knowledge
        .push("舍利佛寶與九葉靈芝復歸金光寺塔頂寶瓶".to_string());

    // 劫難簿——取寶救僧（第 51 難）。

    let _wukong = CharacterId::SUN_WUKONG;
    let _bajie = CharacterId::ZHU_BAJIE;
    state.tribulations.push(TribulationId::of(50));
}
