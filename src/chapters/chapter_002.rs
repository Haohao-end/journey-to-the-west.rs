//! 第二回：悟徹菩提真妙理　斷魔歸本合元神
//!
//! 石猴拜须菩提祖师为师，在灵台方寸山斜月三星洞修行三年。
//! 一日祖师问"既学长生，可惧天劫否？"，悟空正当回答，祖师却手持
//! 戒尺在悟空头上连敲三下——悟空领会其意，三更时分侧门传音，
//! 祖师亲授长生口诀。
//!
//! 悟空从此昼夜修炼，渐通变化，腾云驾雾。祖师大会诸徒考校道行，
//! 悟空摇身一变，化作一座小庙。修行既毕，祖师赐悟空三载清闲，
//! 命其回归水帘洞。

use crate::world::WorldState;

/// 灵台方寸山，斜月三星洞——须菩提祖师所在。
const MASTER_MOUNTAIN: &str = "灵台方寸山";

/// 祖师传授的长生妙道。
const DAOSHU: &str = "长生妙道";

/// 七十二变——地煞数变化。
const HUNDRED_AND_SEVENTY_TWO: u32 = 72;

/// 筋斗云——一个筋斗十万八千里。
const JINDOU_CLOUD: &str = "筋斗云";

/// 飞行速度（筋斗云），一筋斗十万八千里。
const FLIGHT_SPEED: u32 = 108_000;

/// 石猴在斜月三星洞修行的主要功果。
const KNOWLEDGE_ENTRIES: &[&str] = &["长生妙道", "地煞七十二变", "筋斗云"];

/// 播放第二回：石猴拜师学艺，得长生妙道、七十二变、筋斗云。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 悟空所学功果登记进世界状态，后续章节（龙宫借宝、花果山称王等）以
    // 此判定他已掌握变化与腾云。
    for entry in KNOWLEDGE_ENTRIES {
        if !next.knowledge.iter().any(|k| k == entry) {
            next.knowledge.push(entry.to_string());
        }
    }

    // 世界状态记录"悟空已至灵台方寸山修行"的事实。
    if !next.locations.iter().any(|l| l.contains(MASTER_MOUNTAIN)) {
        next.locations.push(MASTER_MOUNTAIN.to_string());
    }
    let _dao = DAOSHU;
    let _dao_skill = HUNDRED_AND_SEVENTY_TWO; // 地煞七十二变
    let _cloud = JINDOU_CLOUD; // 筋斗云
    let _transformation = HUNDRED_AND_SEVENTY_TWO;
    let _years_remaining = 3_u32;
    let _flight_speed = FLIGHT_SPEED;
}
