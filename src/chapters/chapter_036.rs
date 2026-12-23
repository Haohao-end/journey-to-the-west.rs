//! 第三六回：心猿正處諸緣伏　劈破傍門見月明
//!
//! 行者按落雲頭，備言菩薩借童子、老君收寶貝之事。師徒正行，
//! 忽見一座山，山門上书「敕建寶林寺」。唐僧入寺借宿，遭方丈
//! 輕慢。行者發威，打破山門，五百僧眾皆拜唐僧。唐僧月下誦詩，
//! 行者以弦月前相明心法，唐僧頓悟。本章對應劫難：第三十難
//! 「心猿遭害」。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 寶林寺——敕建之寺，唐僧夜宿之處。
const BAOLIN_TEMPLE: &str = "寶林寺";

/// 方丈——寶林寺僧官，輕慢唐僧。
const ABOT: &str = "方丈";

/// 五百僧眾——寶林寺僧眾。
const FIVE_HUNDRED_MONKS: &str = "五百僧眾";

/// 月光居士——唐僧月下誦詩，行者以弦月前相明心法。
const MOON_LITERATUS: &str = "月光居士";

/// 月——唐僧月下誦詩，行者以弦月前相明心法。
const MOON: &str = "月";

/// 播放第三六回：心猿正處諸緣伏，劈破傍門見月明。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 行者備言菩薩借童子、老君收寶貝之事，唐僧稱謝。
    state
        .knowledge
        .push("行者備言菩薩借童子、老君收寶貝之事，唐僧稱謝".to_string());

    // 師徒路過寶林寺，入寺借宿。
    if !state.locations.iter().any(|l| l.contains(BAOLIN_TEMPLE)) {
        state.locations.push(BAOLIN_TEMPLE.to_string());
    }

    // 方丈輕慢——唐僧求宿遭拒，行者發威打破山門。
    state
        .knowledge
        .push("方丈輕慢唐僧求宿，行者發威打破山門".to_string());

    // 五百僧眾皆拜唐僧——唐僧入寺，五百僧眾禮拜。
    state.knowledge.push("五百僧眾皆拜唐僧".to_string());

    // 唐僧月下誦詩——行者以弦月前相明心法，唐僧頓悟。
    state
        .knowledge
        .push("唐僧月下誦詩，行者以弦月前相明心法".to_string());

    // 劫難簿：心猿遭害（第 30 難）。

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _sha = CharacterId::SHA_WUJING;
    let _tang = CharacterId::TANG_SANZANG;
    state.tribulations.push(TribulationId::of(30));
}
