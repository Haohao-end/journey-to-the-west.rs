//! 第七〇回：妖魔寶放煙沙火　悟空計盜紫金鈴
//!
//! 行者獨往麒麟山獬豸洞，途中遇賽太歲部下「有來有去」送戰書，
//! 行者殺之，奪其戰書、黃旗銅鑼牙牌，變作其模樣混入洞府。行者先
//! 以謊言緩妖王，再變作心腹小校入宮通信金聖宮娘娘，取得黃金寶串
//! 為信物。娘娘哄妖王交付紫金鈴，行者趁其搖鈴釋煙火沙時盜鈴脫身，
//! 卻在洞外把鈴解開，煙火沙齊發，惹出一場廝殺，行者在剝皮亭前
//! 現本像，奪門而出。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 麒麟山獬豸洞——賽太歲所居。
const QILIN_MOUNTAIN: &str = "麒麟山";

/// 賽太歲——攝金聖宮娘娘之妖王。
const SAITAI_SUI: &str = "賽太歲";

/// 紫金鈴——賽太歲三大寶貝，放煙放火放沙。
const ZIJIN_BELL: &str = "紫金鈴";

/// 黃金寶串——金聖宮娘娘信物。
const GOLDEN_BRACELET: &str = "黃金寶串";

/// 金聖宮娘娘——賽太歲所虜之正宮。
const GOLDEN_CONSORT: &str = "金聖宮娘娘";

/// 有來有去——賽太歲心腹小校。
const YOU_LAI_YOU_QU: &str = "有來有去";

/// 播放第七〇回：妖魔寶放煙沙火，悟空計盜紫金鈴。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    if !state.locations.iter().any(|l| l.contains(QILIN_MOUNTAIN)) {
        state.locations.push(QILIN_MOUNTAIN.to_string());
    }

    state
        .knowledge
        .push("行者變作有來有去模樣，潛入獬豸洞".to_string());
    state
        .knowledge
        .push("行者以黃金寶串取得金聖宮娘娘信任".to_string());
    state.knowledge.push("行者盜得紫金鈴，脫身而出".to_string());

    let _wukong = CharacterId::SUN_WUKONG;
    let _bell = ZIJIN_BELL;
    let _bracelet = GOLDEN_BRACELET;
    let _consort = GOLDEN_CONSORT;
    let _sai = SAITAI_SUI;
    state.tribulations.push(TribulationId::of(59));
}
