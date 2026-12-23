//! 第三七回：鬼王夜謁唐三藏　悟空神化引嬰兒
//!
//! 唐僧夜坐寶林寺禪堂，烏雞國王鬼魂乘夜遊神神風拜謁，訴說
//! 五年前荒旱、鍾南山全真呼風喚雨、點石成金，君臣八拜之交，
//! 後被騙投八角琉璃井，屍首被井龍王以定顏珠定住。國王一死三
//! 年，江山盡屬全真假扮。唐僧以紅金漆匣盛白玉珪，變作二寸小
//! 和尚入匣，由太子捧進寺中，以「立帝貨」寶盒試其真假。
//! 本章對應劫難：第三十一難「請聖降妖」、第三十二難「黑河沉沒」。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 寶林寺——唐僧夜宿之處，鬼王拜謁之地。
const BAOLIN_TEMPLE: &str = "寶林寺";

/// 烏雞國王——被全真謀害，投八角琉璃井三載，鬼魂夜訪唐僧。
const WUJI_GUOWANG: &str = "烏雞國王";

/// 鬼王——烏雞國王鬼魂，夜遊神所引。
const GHOST_KING: &str = "鬼王";

/// 夜遊神——引鬼王入寺之天神。
const YEYOU_SHEN: &str = "夜遊神";

/// 全真——鍾南山道人，呼風喚雨、點石成金，篡奪王位。
const QUANZHEN: &str = "全真";

/// 八角琉璃井——烏雞國御花園井，國王被推落之處。
const BAJIAO_LIULI_WELL: &str = "八角琉璃井";

/// 井龍王——水晶宮井中之主，以定顏珠定住國王屍首。
const WELL_DRAGON_KING: &str = "井龍王";

/// 定顏珠——井龍王所持，使屍首不壞。
const DINGYAN_PEARL: &str = "定顏珠";

/// 白玉珪——國王執玉圭，留與太子作記。
const WHITE_JADE_GUI: &str = "白玉珪";

/// 紅金漆匣——唐僧盛白玉珪之匣，內藏行者所變小和尚。
const RED_GOLD_LACQUER_BOX: &str = "紅金漆匣";

/// 太子——烏雞國儲君。
const PRINCE: &str = "太子";

/// 立帝貨——行者所變寶貝之名，知過去未來。
const LI_DI_HUO: &str = "立帝貨";

/// 播放第三七回：鬼王夜謁唐三藏，悟空神化引嬰兒。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 鬼王夜謁——烏雞國王鬼魂乘夜遊神風，夜訪寶林寺唐僧。
    state
        .knowledge
        .push("烏雞國王鬼魂乘夜遊神風，夜訪寶林寺唐僧".to_string());

    // 鬼王訴冤——五年前荒旱，鍾南山全真呼風喚雨、點石成金。
    state
        .knowledge
        .push("鬼王訴冤：全真呼風喚雨、點石成金，篡其王位".to_string());

    // 八角琉璃井——國王被推落井中，屍首被井龍王以定顏珠定住。
    state
        .knowledge
        .push("國王被推落八角琉璃井，井龍王以定顏珠定其屍首".to_string());

    // 白玉珪作記——國王留白玉珪，囑唐僧傳與太子。
    state
        .knowledge
        .push("國王留白玉珪，囑唐僧傳與太子作記".to_string());

    // 行者神化——變二寸小和尚入紅金漆匣，由太子捧進寺中。
    state
        .knowledge
        .push("行者變二寸小和尚入紅金漆匣，太子捧匣進寺".to_string());

    // 立帝貨——行者以「立帝貨」顯化，知太子父母之恩。
    state
        .knowledge
        .push("行者以立帝貨顯化，知太子父母之恩".to_string());

    // 寶林寺路過。
    if !state.locations.iter().any(|l| l.contains(BAOLIN_TEMPLE)) {
        state.locations.push(BAOLIN_TEMPLE.to_string());
    }

    // 劫難簿：請聖降妖（第 31 難）、黑河沉沒（第 32 難）。

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _sha = CharacterId::SHA_WUJING;
    let _tang = CharacterId::TANG_SANZANG;
    state.tribulations.push(TribulationId::of(31));
}
