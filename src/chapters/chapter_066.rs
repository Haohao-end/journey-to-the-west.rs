//! 第六六回：諸神遭毒手　彌勒縛妖魔
//!
//! 行者請蕩魔天尊（真武大帝）出山，龜蛇二將、五龍助戰，反被黃眉
//! 后天袋一袋收去。日值功曹提示泗洲國師王菩薩，遣小張太子領四大神
//! 將下山，亦被袋收。彌勒佛祖親至，現草庵種瓜，使行者變作熟瓜誘
//! 黃眉吞食，從其腹中破而出，奪回后天袋與金鐃，黃眉童兒歸順。
//! 唐僧等眾俱得釋放，諸神各返本位。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 小雷音寺——假雷音，黃眉僭建。
const SMALL_LEIYIN_TEMPLE: &str = "小雷音寺";

/// 后天袋——彌勒寶袋，黃眉借作兵器。
const HOUTIAN_DAI: &str = "后天袋";

/// 金鐃——黃眉偷來的如來法器。
const JINNAO: &str = "金鐃";

/// 小張太子——泗洲大聖國師王菩薩弟子。
const TAZI: &str = "小張太子";

/// 彌勒佛祖——東來笑和尚，收黃眉童兒。
const MILFO: &str = "彌勒佛";

/// 播放第六六回：諸神遭毒手，彌勒縛妖魔。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    if !state
        .locations
        .iter()
        .any(|l| l.contains(SMALL_LEIYIN_TEMPLE))
    {
        state.locations.push(SMALL_LEIYIN_TEMPLE.to_string());
    }

    state
        .knowledge
        .push("彌勒佛祖現草庵種瓜，行者變熟瓜誘黃眉吞食".to_string());
    state
        .knowledge
        .push("彌勒佛收黃眉童兒，金鐃、后天袋復歸".to_string());
    state
        .knowledge
        .push("唐僧師徒及諸神皆得釋放，各返本位".to_string());

    let _wukong = CharacterId::SUN_WUKONG;
    let _milfo = MILFO;
    let _dai = HOUTIAN_DAI;
    let _jiao = JINNAO;
    state.tribulations.push(TribulationId::of(55));
}
