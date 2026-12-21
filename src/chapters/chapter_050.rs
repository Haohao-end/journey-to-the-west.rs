//! 第五〇回：情亂性從因愛慾　神昏心動遇魔頭
//!
//! 師徒路經金山，唐僧墮入愛慾——行者畫圈護持，三眾出圈，
//! 中獨角兕大王之計。妖怪點化仙莊，唐僧竊其納錦背心，
//! 遂被擒入金兜洞。行者獨戰群妖，金箍棒被金刚镯套去。
//! 本章對應劫難：第三十九難「山遇怪」。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 金山——金兜洞所在。
const GOLDEN_MOUNTAIN: &str = "金山";

/// 金兜洞——独角兕大王之巢穴。
const JINDOU_DONG: &str = "金兜洞";

/// 独角兕大王——青牛精，太上老君之坐骑。
const QINGNIU_DEMON: &str = "独角兕大王";

/// 金刚镯——老君煉丹之寶，套取金箍棒。
const DIAMOND_SNARE: &str = "金刚镯";

/// 仙莊——妖怪點化之幻宅。
const FAIR_MANSION: &str = "仙莊";

/// 播放第五〇回：情亂性從因愛慾，神昏心動遇魔頭。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 金山遇魔——唐僧墮入愛慾，出圈遭擒。
    for place in [GOLDEN_MOUNTAIN, JINDOU_DONG, FAIR_MANSION].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 行者畫圈——鐵棒畫地，護持師徒。
    next.knowledge
        .push("行者以鐵棒畫圈，護持唐僧八戒沙僧".to_string());

    // 唐僧出圈——墮入愛慾，竊取妖怪背心。
    next.knowledge
        .push("唐僧出圈，入妖怪仙莊，竊納錦背心".to_string());

    // 唐僧、八戒、沙僧皆被擒——入金兜洞。
    next.knowledge
        .push("三眾皆被独角兕大王擒入金兜洞".to_string());

    // 金箍棒被收——金刚镯套去金箍棒。
    next.knowledge
        .push("行者獨戰群妖，金箍棒被金刚镯套去".to_string());

    // 劫難簿：山遇怪（第 39 難）。
    let _karma39 = TribulationId::of(39);

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _tang = CharacterId::TANG_SANZANG;
    let _sha = CharacterId::SHA_WUJING;
}
