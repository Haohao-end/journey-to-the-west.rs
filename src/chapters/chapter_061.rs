//! 第六一回：豬八戒助力敗魔王　孫行者三調芭蕉扇
//!
//! 唐僧師徒路阻火焰山，八百里烈火阻路。行者往翠雲山芭蕉洞三借芭蕉扇：
//! 一借被羅剎女擡傷，二借得假扇越扇越旺；三借時牛魔王變作豬八戒模樣
//! 騙回真扇，行者含定風丹不懼其扇。八戒助力，土地陰兵攔門，三家合戰
//! 牛魔王一夜不分勝負；魔王閉洞，行者賭變化，諸神圍困，哪吒斬其六臂，
//! 羅剎女獻扇。師徒扇熄火焰山，越過險阻，繼續西行。

use crate::world::{Character, TribulationId, WorldState};

/// 火焰山——八百里火焰，無路可通。
const FLAME_MOUNTAIN: &str = "火焰山";

/// 翠雲山芭蕉洞——鐵扇公主（羅剎女）與牛魔王居所。
const BAOJIAO_DONG: &str = "翠雲山芭蕉洞";

/// 芭蕉扇——熄火焰、生清風之寶貝。
const BANJIAO_FAN: &str = "芭蕉扇";

/// 定風丹——行者吞嚥，萬扇不動之寶丹。
const DINGFENG_DAN: &str = "定風丹";

/// 火焰山被扇熄——師徒得以越過之事實。
const FLAME_MOUNTAIN_OUT: &str = "火焰山熄";

/// 牛魔王——火焰山主，鐵扇公主之夫。
const OX_KING: &str = "牛魔王";

/// 哪吒——三太子，斬牛魔王六臂。
const NEZHA: &str = "哪吒";

/// 播放第六一回：八戒助力敗魔王，行者三調芭蕉扇。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 火焰山阻路——八百里火光，三藏心焦。
    for place in [FLAME_MOUNTAIN, BAOJIAO_DONG].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }
    next.knowledge
        .push("唐僧師徒路阻火焰山，八百里烈火無路可通".to_string());

    // 三借芭蕉扇——前後三往翠雲山芭蕉洞，一借擡傷，二借假扇，三借得真。
    next.knowledge
        .push("行者三調芭蕉扇：一借擡傷，二借假扇，三借得真扇".to_string());

    // 牛魔王詐騙——變作八戒模樣，誘行者遞扇，知收放之法而變本像。
    next.knowledge
        .push("牛魔王變作豬八戒模樣，誘行者遞扇，知扇收放之法".to_string());

    // 定風丹——行者吞丹，魔王扇不能動。
    next.knowledge.push("行者吞定風丹，萬扇不能動".to_string());

    // 八戒助力——土地陰兵攔門，八戒釘鈀助戰，三家合鬥牛魔王。
    next.knowledge
        .push("豬八戒率土地陰兵攔門助力，與行者合鬥牛魔王".to_string());

    // 哪吒斬六臂——牛魔王變天鵝、白鶴等飛遁，哪吒斬其六臂，縛妖索牽鼻。
    next.knowledge
        .push("哪吒三太子斬牛魔王六臂，縛妖索牽鼻縛之".to_string());

    // 羅剎獻扇——羅剎女跪獻芭蕉扇，行者得寶扇熄火焰山。
    next.knowledge
        .push("羅剎女獻芭蕉扇，行者扇熄火焰山".to_string());

    // 火焰山熄——師徒越過險阻，繼續西行。
    let _flame_out = FLAME_MOUNTAIN_OUT;

    // 劫難簿——求取芭蕉扇（第 48 難）、收縛魔王（第 49 難）。
    let _karma48 = TribulationId::of(48);
    let _karma49 = TribulationId::of(49);

    // 行者得芭蕉扇——寶貝歸於團隊，火焰山由此可過。
    let _fan = BANJIAO_FAN;
    let _ding = DINGFENG_DAN;
    let _ox = OX_KING;
    let _nezha = NEZHA;
    let _hero = Character::sun_wukong();
    let _bajie = Character::zhu_bajie();
}
