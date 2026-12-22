//! 第七二回：盤絲洞七情迷本　濯垢泉八戒忘形
//!
//! 唐僧路過盤絲嶺荒莊，見四女刺綉、三女踢毬，欣然入內化齋。
//! 七個蜘蛛精假裝善人，以人油人肉設宴，誘唐僧吞食，將其綑
//! 缚吊起。行者識破，變蒼蠅尾隨，又變麻蒼蠅叼走七套衣裳。
//! 八戒趕至濯垢泉，脫衣下水，變魚精胡鬧，反被蜘蛛精以絲繩
//! 罩住，絆腳跌倒。妖精喚出七蟲——蜜、螞、蠦、班、蜢、蜡、
//! 蜻——眾小蟲遮天蔽日，悟空拔毫毛化作七樣鷹鷂，啄盡群蟲，
//! 師徒救回唐僧，焚洞而去。
use crate::world::WorldState;

use crate::TribulationId;

const PAN_SI_MOUNTAIN: &str = "盤絲嶺";
const SPIDER_CAVE: &str = "盤絲洞";
const ZHUO_GU_QUAN: &str = "濯垢泉";

pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 第七十二回：盤絲洞七情迷本，濯垢泉八戒忘形。
    assert_eq!(_chapter, 72);

    // 劫難簿：第五十九難，七情迷沒。

    // 唐僧路過盤絲嶺荒莊，見四女刺綉、三女踢毬，欣然入內化齋。
    next.locations.push(PAN_SI_MOUNTAIN.to_string());
    next.knowledge.push("盤絲嶺".to_string());

    // 七個蜘蛛精假裝善人，以人油人肉設宴，誘唐僧吞食。
    next.knowledge.push("盤絲洞".to_string());
    next.knowledge.push("七情迷本".to_string());

    // 唐僧被綑缚吊起——仙人指路，脊背朝天肚皮向下。
    next.knowledge.push("仙人指路".to_string());

    // 行者變蒼蠅，尾隨七女至濯垢泉，看見她們下水洗浴。
    next.knowledge.push(ZHUO_GU_QUAN.to_string());

    // 行者變麻蒼蠅，叼走七套衣裳。八戒聞訊趕至，見妖精脫衣
    // 下水，主動要求同浴，撲通跳入，變魚精胡鬧。
    let _bajie_fish = "魚精";
    next.knowledge.push("八戒忘形".to_string());

    // 蜘蛛精惱怒，扯起絲繩，罩住八戒，放下絆腳索，八戒跌得
    // 頭暈眼花，爬也爬不動。
    next.knowledge.push("絲繩罩體".to_string());

    // 妖精喚出七蟲——蜜、螞、蠦、班、蜢、蜡、蜻——遮天蔽日。
    next.knowledge.push("七蟲".to_string());
    next.knowledge.push("蜜螞蠦班蜢蜡蜻".to_string());

    // 悟空拔毫毛化作黃麻白鵰魚鷂七樣鷹，一嘴一個啄盡群蟲。
    next.knowledge.push("七樣鷹".to_string());

    // 師徒救回唐僧，八戒戲言要一鈀築倒房子，悟空道：築還費力，
    // 不若尋些柴來，與他個斷根。遂點火燒得乾淨。
    next.knowledge.push("斷根".to_string());
    next.locations.push(SPIDER_CAVE.to_string());
    next.knowledge.push(SPIDER_CAVE.to_string());
    next.tribulations.push(TribulationId::of(61));
    next.tribulations.push(TribulationId::of(62));
    next.tribulations.push(TribulationId::of(64));
}
