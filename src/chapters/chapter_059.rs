//! 第五九回：唐三藏路阻火焰山　孫行者一調芭蕉扇
//!
//! 師徒路過火焰山，八百里熾火寸草不生，前路斷絕。行者至翠雲山芭蕉
//! 洞借扇，遭鐵扇公主（羅剎女、牛魔王之妻、紅孩兒之母）拒借，反被一
//! 搧飄至小須彌山，幸遇靈吉菩薩，授定風丹。行者復至，以真手段搧之不
//! 動，遂變蟭蟟蟲鑽入公主腹中，脅以痛楚，公主情願出借。然此扇是假，
//! 反助火勢；火焰山土地提示：「若還要借真蕉扇，須是尋求大力王。」
use crate::world::{sun_wukong, Character, CharacterId, WorldState};
use crate::TribulationId;

/// 火焰山——西方必由之路，八百里火焰，四週寸草不生。
const HUOYAN_SHAN: &str = "火焰山";

/// 翠雲山芭蕉洞——鐵扇公主所居，山在西南方。
const CUIYUN_SHAN: &str = "翠雲山";

/// 芭蕉扇——一扇息火，二扇生風，三扇下雨；天地靈寶，太陰精葉。
const BANJIAO_SHAN: &str = "芭蕉扇";

/// 鐵扇公主——羅剎女，牛魔王之妻，紅孩兒之母，拒借芭蕉扇。
const TIESHAN_GONGZHU: &str = "鐵扇公主";

/// 牛魔王——羅剎女之夫，行者昔日結義兄弟，真扇藏于其府。
const NIUMOWANG: &str = "牛魔王";

/// 小須彌山——行者被搧落之處，靈吉菩薩在此授定風丹。
const XIAOXUMI_SHAN: &str = "小須彌山";

/// 定風丹——靈吉菩薩所授，服之則鐵扇搧之不動。
const DINGFENG_DAN: &str = "定風丹";

/// 蟭蟟蟲——行者變作小蟲，鑽入羅剎女腹中脅其借扇。
const ZHIAOLIAO_CHONG: &str = "蟭蟟蟲";

/// 火焰山土地——提示真扇須尋大力王（牛魔王）借。
const HUOYAN_SHANDI: &str = "火焰山土地";

/// 假扇——鐵扇公主以假扇哄行者，反助火勢。
const FALSE_SHAN: &str = "假扇";

/// 一調芭蕉扇——借扇不成，反受欺哄。
const FIRST_BORROW_SHAN: &str = "一調芭蕉扇";

/// 播放第五九回：火焰山阻路，行者一調芭蕉扇失敗。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 火焰山——八百里熾火，寸草不生，銅腦蓋鐵身軀亦將化成汁；
    // 前路斷絕，師徒愁煞。
    if !state.locations.iter().any(|l| l.contains(HUOYAN_SHAN)) {
        state.locations.push(HUOYAN_SHAN.to_string());
    }
    state
        .knowledge
        .push("火焰山八百里熾火，四週寸草不生".to_string());
    state.knowledge.push("火焰山阻斷西去之路".to_string());

    // 翠雲山芭蕉洞——鐵扇公主拒借芭蕉扇，與行者相鬥；
    // 公主一搧，將行者飄到小須彌山。
    if !state.locations.iter().any(|l| l.contains(CUIYUN_SHAN)) {
        state.locations.push(CUIYUN_SHAN.to_string());
    }
    state
        .knowledge
        .push(format!("{}拒借{}", TIESHAN_GONGZHU, BANJIAO_SHAN));
    state
        .knowledge
        .push(format!("{}之妻、{}之母", NIUMOWANG, "紅孩兒"));

    // 小須彌山——靈吉菩薩授定風丹，服之鐵扇搧之不動。
    if !state.locations.iter().any(|l| l.contains(XIAOXUMI_SHAN)) {
        state.locations.push(XIAOXUMI_SHAN.to_string());
    }
    state
        .knowledge
        .push(format!("{}授{}", "靈吉菩薩", DINGFENG_DAN));
    state.knowledge.push("定風丹服後鐵扇搧之不動".to_string());

    // 蟭蟟蟲——行者變小蟲鑽入公主腹中，脅以痛楚，公主情願出借。
    state
        .knowledge
        .push(format!("{}鑽入{}腹中脅其借扇", "蟭蟟蟲", TIESHAN_GONGZHU));
    state.knowledge.push(format!("{}情願借扇", TIESHAN_GONGZHU));

    // 假扇——公主以假扇哄行者，反助火勢；火光千丈，行者驚慌回撤。
    state
        .knowledge
        .push(format!("{}以{}哄行者", TIESHAN_GONGZHU, FALSE_SHAN));
    state.knowledge.push("假扇反助火勢，火光千丈".to_string());

    // 火焰山土地——提示「須尋求大力王」，真扇藏于牛魔王府。
    state
        .knowledge
        .push(format!("{}提示尋求{}", HUOYAN_SHANDI, NIUMOWANG));
    state
        .knowledge
        .push("火焰山土地言真扇須尋大力王".to_string());

    // 劫難簿：路阻火焰山。

    let _wukong = sun_wukong();
    let _bajie = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
    let _guanyin = CharacterId::GUANYIN;
    state.tribulations.push(TribulationId::of(47));
}
