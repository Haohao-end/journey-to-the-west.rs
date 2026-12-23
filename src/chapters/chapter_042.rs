//! 第四二回：大聖殷勤拜南海　觀音慈善縛紅孩
//!
//! 行者變牛魔王探火雲洞，欲賺唐僧，反被紅孩兒以生辰八字識破真偽，
//! 金箍棒驚散群妖。行者親赴南海，恭請觀音菩薩；菩薩以天罡刀化
//! 千葉蓮臺，收伏紅孩兒，賜其戒行，收為善財童子。
//! 本章對應劫難：第三十一難「請聖降妖」。
use crate::world::WorldState;

use crate::TribulationId;

/// 南海——觀音菩薩道場，普陀山落伽崖。
const SOUTH_SEA: &str = "南海";

/// 普陀山——觀音道場。
const PUTUO_MOUNTAIN: &str = "普陀山";

/// 落伽山——觀音修行之地。
const LUOGA_MOUNTAIN: &str = "落伽山";

/// 天罡刀——托塔天王處借來降妖之寶。
const TIAN_GANG_SWORD: &str = "天罡刀";

/// 千叶莲台——天罡刀所化。
const THOUSAND_PETAL_PALM: &str = "千叶莲台";

/// 善財童子——紅孩兒受戒後之名。
const GOOD_CHILD: &str = "善財童子";

/// 播放第四二回：大聖殷勤拜南海，觀音慈善縛紅孩。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 行者假扮牛魔王探洞——以骨肉之情試紅孩兒，反被生辰八字識破。
    state
        .knowledge
        .push("行者變牛魔王探火雲洞，紅孩兒疑其非真，以生辰八字駁之".to_string());

    // 觀音菩薩親降火雲洞——菩薩慈悲，遠涉南海。
    for place in [SOUTH_SEA, PUTUO_MOUNTAIN, LUOGA_MOUNTAIN].iter() {
        state.record_location(place);
    }

    // 天罡刀收紅孩兒——菩薩以刀化蓮臺，童子受戒。
    state
        .knowledge
        .push("觀音以天罡刀化千叶莲台，收紅孩兒受戒，賜名善財童子".to_string());

    // 五十三參——童子皈依觀音，參拜普陀。
    state
        .knowledge
        .push("善財童子五十三參，參參見佛".to_string());
    state.tribulations.push(TribulationId::of(39));
}
