//! 第四三回：黑河妖孽擒僧去　西洋龍子捉鼉回
//!
//! 黑水河鼋龙化身梢公，詐渡唐僧、八戒，連人帶船沉入水府。
//! 沙僧下水尋覓不著，河神叩首求救。行者擒鼋龙使者，詰責西海龍王，
//! 龍王遣太子摩昂率水兵擒獲鼉怪，唐僧八戒獲釋，黑水河神開路濟渡。
//! 本章對應劫難：第三十二難「黑河沉沒」。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 黑水河——鼋龙盤踞之處。
const BLACK_WATER_RIVER: &str = "黑水河";

/// 水黿之第——河神所居，鼋龙奪占。
const TURTLE_MANSION: &str = "水黿之第";

/// 鼉怪——鼋龙之子，奪占河神之宅。
const TURTLE_DEMON: &str = "鼉怪";

/// 摩昂太子——西海龍王之子，擒妖之將。
const PRINCE_MOANG: &str = "摩昂太子";

/// 黑水河神——被奪宅之真神。
const RIVER_GOD: &str = "黑水河神";

/// 播放第四三回：黑河妖孽擒僧去，西洋龍子捉鼉回。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 唐僧、八戒為鼋龙所攝——沉水府，險遭蒸烹。
    next.knowledge
        .push("唐僧、八戒被鼋龙詐渡，沉入黑水河神府".to_string());

    // 河神叩首——真神告狀，行者憤而赴西海。
    next.knowledge
        .push(format!("{}叩首大聖，告鼉怪奪宅之冤", RIVER_GOD));

    // 行者詰問西海龍王——龍王知罪，遣太子擒子。
    next.knowledge
        .push("行者赴西海詰問龍王，龍王遣摩昂太子率水兵擒鼉怪".to_string());

    // 鼉怪被縛——鎖拿水府，押回西海。
    next.knowledge
        .push("鼉怪被摩昂太子縛，鎖琵琶骨，押回西海".to_string());

    // 黑水河神開路——阻水法成，師徒安渡。
    next.knowledge
        .push("黑水河神謝恩，開水路，師徒得渡".to_string());

    // 唐僧獲釋——沙僧解繩，出離水府。
    next.knowledge
        .push("唐僧、八戒被救出黑水河神府".to_string());

    // 劫難簿：黑河沉沒（第 32 難）。
    let _karma32 = TribulationId::of(32);

    let _monkey = CharacterId::SUN_WUKONG;
    let _tang = CharacterId::TANG_SANZANG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _dragon = CharacterId::WHITE_DRAGON;
}
