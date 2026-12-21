//! 第三五回：外道施威欺正法　心猿獲寶伏邪魔
//!
//! 行者以紫金紅葫蘆反裝銀角大王，又以「行者孫」三字之戲賺得
//! 幌金繩、七星寶劍、芭蕉扇三寶。銀角化葫蘆脫身，被行者識破；
//! 金角大王率眾出洞大戰，行者分身法破敵，金角敗走，追至
//! 壓龍洞，與老奶奶、狐阿七大王決戰。行者奪得七星寶劍，金角
//! 大王終被行者以紫金紅葫蘆收伏。太上老君親臨，收雙童子歸天。
//! 本章對應劫難：第二十六難「烏雞國救主」、第二十七難「被魔化身」、
//! 第二十八難「號山逢怪」、第二十九難「風攝聖僧」。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 蓮花洞——二魔巢穴。
const LOTUS_CAVE: &str = "蓮花洞";

/// 金角大王——太上老君看金爐童子，隨身紫金紅葫蘆。
const GOLDEN_HORN: &str = "金角大王";

/// 銀角大王——太上老君看銀爐童子，隨身羊脂玉淨瓶。
const SILVER_HORN: &str = "銀角大王";

/// 紫金紅葫蘆——金角大王寶貝，可裝千人。
const RED_GOURD: &str = "紫金紅葫蘆";

/// 羊脂玉淨瓶——銀角大王寶貝，可裝千人。
const WHITE_JADE_BOTTLE: &str = "羊脂玉淨瓶";

/// 幌金繩——老奶奶的勒袍寶帶，可縛神通。
const HUANGJIN_ROPE: &str = "幌金繩";

/// 七星寶劍——老君煉魔之寶劍，被行者奪得。
const SEVEN_STAR_SWORD: &str = "七星寶劍";

/// 芭蕉扇——老君扇火之寶扇，被行者奪得。
const BANJIAO_FAN: &str = "芭蕉扇";

/// 銀角大王之魂——被行者以淨瓶收伏，化為仙氣。
const SILVER_HORN_SPIRIT: &str = "銀角大王";

/// 金角大王之魂——被行者以紫金紅葫蘆收伏，化為仙氣。
const GOLDEN_HORN_SPIRIT: &str = "金角大王";

/// 太上老君——雙魔之主人，親臨蓮花洞收寶。
const TAI_SHANG_LAO_JUN: &str = "太上老君";

/// 壓龍洞——老奶奶居所，狐阿七大王之巢。
const YALONG_CAVE: &str = "壓龍洞";

/// 狐阿七大王——老奶奶之弟，助金角大王報仇。
const HU_AQI_DA_WANG: &str = "狐阿七大王";

/// 九尾狐狸——壓龍洞老奶奶，二魔之祖母。
const NINE_TAIL_FOX: &str = "九尾狐狸";

/// 分身法——行者拔毫毛化百千行者，破群妖之陣。
const FENSHEN_FORM: &str = "分身法";

/// 播放第三五回：外道施威欺正法，心猿獲寶伏邪魔。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 行者以紫金紅葫蘆反裝銀角大王——雙魔計窮，金角大王率眾出洞。
    next.knowledge
        .push("行者以紫金紅葫蘆裝銀角大王，金角大王率眾出洞".to_string());

    // 行者奪得幌金繩、七星寶劍、芭蕉扇——雙魔之寶盡歸行者。
    next.knowledge
        .push("行者奪得幌金繩、七星寶劍、芭蕉扇".to_string());

    // 行者以分身法破群妖——金角大王敗走。
    next.knowledge
        .push("行者使分身法破群妖，金角大王敗走壓龍洞".to_string());

    // 行者追至壓龍洞——大戰老奶奶、狐阿七大王，奪七星寶劍。
    next.knowledge
        .push("行者追至壓龍洞，大戰老奶奶、狐阿七大王".to_string());

    // 金角大王被行者以紫金紅葫蘆收伏——化為仙氣，歸還太上老君。
    next.knowledge
        .push("金角大王被行者以紫金紅葫蘆收伏，化為仙氣".to_string());

    // 太上老君親臨——收雙童子、五件寶貝回兜率宮。
    next.knowledge
        .push("太上老君親臨蓮花洞，收雙童子、五件寶貝回兜率宮".to_string());

    // 蓮花洞、壓龍洞路過。
    for place in [LOTUS_CAVE, YALONG_CAVE].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 劫難簿：烏雞國救主（第 26 難）、被魔化身（第 27 難）、
    // 號山逢怪（第 28 難）、風攝聖僧（第 29 難）。
    let _karma26 = TribulationId::of(26);
    let _karma27 = TribulationId::of(27);
    let _karma28 = TribulationId::of(28);
    let _karma29 = TribulationId::of(29);

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _sha = CharacterId::SHA_WUJING;
    let _tang = CharacterId::TANG_SANZANG;
}
