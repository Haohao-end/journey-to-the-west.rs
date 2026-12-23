//! 第六四回：荊棘嶺悟能努力　木仙庵三藏談詩
//!
//! 唐僧師徒行至八百里荊棘嶺，莽蕩棘針遮天。八戒顯大神通，變化身軀
//! 開道，師徒日夜趲行。至木仙庵，十八公（松、柏、檜、竹）設齋邀三藏
//! 談詩賦禪，吟詠一夜；杏仙獻醜求偶，三藏堅拒。天明行者尋至，悟能
//! 一鈀掃蕩群精，師徒脫棘林繼續西行。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 荊棘嶺——八百里莽蕩棘林，古來有路少人行。
const JINGJI_MOUNTAIN: &str = "荊棘嶺";

/// 木仙庵——十八公、杏仙所居石庵。
const MUXIAN_AN: &str = "木仙庵";

/// 孤直公——柏樹之精。
const GUZHI_GONG: &str = "孤直公";

/// 凌空子——檜樹之精。
const LINGKONGZI: &str = "凌空子";

/// 拂雲叟——竹竿之精。
const FUYUNSO: &str = "拂雲叟";

/// 勁節十八公——松樹之精。
const JINJIE_SHIBA_GONG: &str = "勁節十八公";

/// 杏仙——老杏之精，獻詩求偶。
const XINGXIAN: &str = "杏仙";

/// 播放第六四回：荊棘嶺悟能努力，木仙庵三藏談詩。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 荊棘嶺——莽蕩棘林八百里，八戒變身開道。
    if !state.locations.iter().any(|l| l.contains(JINGJI_MOUNTAIN)) {
        state.locations.push(JINGJI_MOUNTAIN.to_string());
    }

    // 木仙庵談詩——十八公、杏仙邀三藏賦詩談禪，一夜逍遙。
    if !state.locations.iter().any(|l| l.contains(MUXIAN_AN)) {
        state.locations.push(MUXIAN_AN.to_string());
    }

    // 悟能努力——八戒變化身軀，雙手開山破棘，師徒得度。
    state
        .knowledge
        .push("八戒變化身軀，開破荊棘嶺八百里棘林".to_string());

    // 木仙談詩——三藏與孤直公、凌空子、拂雲叟、勁節十八公賦詩酬和。
    state
        .knowledge
        .push("唐僧與木仙庵十八公賦詩談禪，杏仙獻醜求偶".to_string());

    // 劫難簿——取寶救僧（第 51 難）、棘林吟詠（第 52 難）。

    let _wukong = CharacterId::SUN_WUKONG;
    let _bajie = CharacterId::ZHU_BAJIE;
    let _tang = CharacterId::TANG_SANZANG;
    state.tribulations.push(TribulationId::of(51));
    state.tribulations.push(TribulationId::of(52));
}
