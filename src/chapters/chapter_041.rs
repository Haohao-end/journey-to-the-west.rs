//! 第四一回：心猿遭火敗　木母被魔擒
//!
//! 紅孩兒號聖嬰大王，使三昧真火，敗行者，攝唐僧；又變觀音菩薩，
//! 騙八戒入洞，裝入如意袋。行者識破，變銷金包袱入洞，見八戒受縛。
//! 本章對應劫難：第二十九難「風攝聖僧」、第三十難「心猿遭害」。
use crate::world::WorldState;

use crate::TribulationId;

/// 火雲洞——紅孩兒巢穴，枯松澗號山。
const FIRE_CAVE: &str = "火雲洞";

/// 紅孩兒——聖嬰大王，善使三昧真火。
const RED_BOY: &str = "紅孩兒";

/// 三昧真火——紅孩兒修煉之火，龍王私雨不能滅。
const SAMADHI_FIRE: &str = "三昧真火";

/// 如意袋——妖怪收納八戒之袋。
const RUYI_BAG: &str = "如意袋";

/// 假觀音——紅孩兒變騙八戒。
const FALSE_GUANYIN: &str = "假觀音";

/// 销金包袱——行者變而入洞之物。
const GOLDFUNDS_BAG: &str = "销金包袱";

/// 播放第四一回：心猿遭火敗，木母被魔擒。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 紅孩兒火敗行者——三昧真火炽烈，龍王私雨亦不能滅。
    state
        .knowledge
        .push("紅孩兒以三昧真火敗行者，龍王私雨不能滅".to_string());

    // 火雲洞——號山枯松澗。
    state.knowledge.push(format!("行者尋至{}", FIRE_CAVE));

    // 唐僧被攝——紅孩兒以金蟬脫殼計攝去。
    state.knowledge.push("唐僧被紅孩兒攝入火雲洞".to_string());

    // 八戒被騙——假觀音詐騙，裝入如意袋。
    state
        .knowledge
        .push("八戒為假觀音所騙，裝入如意袋".to_string());

    // 行者入洞——變銷金包袱，見八戒受縛。
    state
        .knowledge
        .push("行者變銷金包袱，潛入火雲洞，見八戒吊於如意袋中".to_string());
    state.tribulations.push(TribulationId::of(36));
    state.tribulations.push(TribulationId::of(37));
    state.tribulations.push(TribulationId::of(38));
}
