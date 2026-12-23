//! 第十三回：陷虎穴金星解厄　雙叉嶺伯欽留僧
//!
//! 唐僧別長安，出城赴西天。至蛇盤山鹰愁涧，忽墮陷坑，被虎熊二妖
//! 所擒——虎魔號「寅將軍」、熊怪號「熊山君」、牛精號「特處士」，
//! 二從者皆被食。唐僧几死，幸得太白金星化身老叟，施法解縛，
//! 引上雙叉嶺大路。金星臨別，留下「吾乃西天太白星」一偈。
//! 唐僧孤行再遇群獸，劉太保伯欽持叉殺虎，救唐僧至家，
//! 其母設素齋相待。唐僧夜誦《度亡經》，超薦伯欽亡父之魂。
//! 次日伯欽送至兩界山，指點唐僧自去。山腳下忽聞一聲「師父來也」
//! ——五行山石匣中神猴出世之聲，與第十四回收悟空相銜接。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 兩界山——又名五行山，神猴被壓五百年之地。
const TWO_BOUNDARIES_MOUNTAIN: &str = "兩界山";

/// 虎魔「寅將軍」——雙叉嶺上食唐僧從者之妖。
const TIGER_DEMON: &str = "寅將軍";

/// 熊羆精「熊山君」——雙叉嶺上同夥之妖。
const BEAR_DEMON: &str = "熊山君";

/// 野牛精「特處士」——雙叉嶺上同夥之妖。
const BULL_DEMON: &str = "特處士";

/// 太白金星——金星化身老叟，解唐僧雙叉嶺之厄。
const GOLDEN_SPARKLE: &str = "太白金星";

/// 劉伯欽——鎮山太保，雙叉嶺獵戶，留唐僧在家。
const BOWEN: &str = "劉伯欽";

/// 播放第十三回：出城逢虎、折從落坑、雙叉嶺上三難。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 唐僧出長安，西行上路。
    state.knowledge.push("唐僧出長安，西行赴西天".to_string());

    // 虎穴陷坑——寅將軍、熊山君、特處士擒唐僧。
    state
        .knowledge
        .push(format!("唐僧陷坑，被{}所擒", TIGER_DEMON));
    state
        .knowledge
        .push(format!("{}、{}同妖魔擾亂", BEAR_DEMON, BULL_DEMON));

    // 太白金星搭救——施法解縛，引唐僧出險。
    state
        .knowledge
        .push(format!("唐僧被{}以老叟之相搭救", GOLDEN_SPARKLE));

    // 金星留偈——「前行自有神徒助，莫為艱難報怨經」。
    state
        .knowledge
        .push("太白金星留偈：前行自有神徒助".to_string());

    // 劉伯欽殺虎救唐僧，留僧家住，其母設素齋。
    state
        .knowledge
        .push(format!("{}殺虎救唐僧，留僧於家", BOWEN));

    // 唐僧誦經超薦伯欽亡父。
    state
        .knowledge
        .push("唐僧誦《度亡經》，超薦劉伯欽亡父".to_string());

    // 伯欽送至兩界山，唐僧聞山腳下「師父來也」——五行山神猴將出。
    if !state
        .locations
        .iter()
        .any(|l| l.contains(TWO_BOUNDARIES_MOUNTAIN))
    {
        state.locations.push(TWO_BOUNDARIES_MOUNTAIN.to_string());
    }

    // 唐僧獨自前行——未得神徒，仍舊孤單。
    state.knowledge.push("唐僧行至兩界山，獨自行進".to_string());

    // 劫難簿：出城逢虎（第 5 難）、折從落坑（第 6 難）、
    // 雙叉嶺上（第 7 難）。

    let _tiger = TIGER_DEMON;
    let _bear = BEAR_DEMON;
    let _bull = BULL_DEMON;
    let _tang = CharacterId::TANG_SANZANG;
    let _monkey = CharacterId::SUN_WUKONG;
    state.tribulations.push(TribulationId::of(5));
    state.tribulations.push(TribulationId::of(6));
    state.tribulations.push(TribulationId::of(7));
}
