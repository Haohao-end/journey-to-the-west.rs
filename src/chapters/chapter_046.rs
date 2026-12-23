//! 第四六回：外道弄強欺正法　心猿顯聖滅諸邪
//!
//! 車迟國三仙再賭：雲梯顯聖坐禪、隔板猜枚、砍頭剖腹下油鍋。
//! 行者以神通破其三術，虎力大仙變無頭黃虎，鹿力大仙變白毛角鹿，
//! 羊力大仙煠化油鍋。車迟國滅妖興僧，三難遂畢。
//! 本章對應劫難：第三十五難「祛道興僧」。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 雲梯顯聖——國師所設坐禪之法，登雲梯高臺。
const CLOUD_LADDER: &str = "雲梯顯聖";

/// 隔板猜枚——櫃中藏寶，僧道猜之。
const BOARD_GAME: &str = "隔板猜枚";

/// 油鍋洗澡——三仙之最後賭局。
const OIL_POT: &str = "油鍋洗澡";

/// 黃虎——虎力大仙現出原形。
const YELLOW_TIGER: &str = "黃虎";

/// 白鹿——鹿力大仙現出原形。
const WHITE_DEER: &str = "白鹿";

/// 羚羊——羊力大仙現出原形。
const YANG_EWE: &str = "羚羊";

/// 播放第四六回：外道弄強欺正法，心猿顯聖滅諸邪。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    state.record_location(CLOUD_LADDER);

    // 三斗法：坐禪、猜枚、油鍋。
    for item in [CLOUD_LADDER, BOARD_GAME, OIL_POT].iter() {
        state.knowledge.push(format!("三仙與行者賭{}", item));
    }

    // 行者坐禪顯聖——蜈蚣叮咬國師，坐禪之賭遂敗。
    state
        .knowledge
        .push("行者變蜈蚣叮虎力大仙，坐禪之賭敗".to_string());

    // 隔板猜枚——行者三番變物，戲弄道士。
    state
        .knowledge
        .push("行者於隔板猜枚中三番變換，道士屢敗".to_string());

    // 虎力大仙斬首復活——行者變黃犬銜其頭，道士不能復生。
    state
        .knowledge
        .push("虎力大仙斬首，行者變黃犬銜其頭，不能復生，現無頭黃虎原形".to_string());

    // 鹿力大仙剖腹——行者變餓鷹叼走其臟腑，現白毛角鹿原形。
    state
        .knowledge
        .push("鹿力大仙剖腹，行者變餓鷹叼其臟腑，現白毛角鹿原形".to_string());

    // 羊力大仙煠化——冷龍被收，油鍋骨脫皮焦。
    state
        .knowledge
        .push("羊力大仙下油鍋，冷龍被收，骨脫皮焦而亡".to_string());

    // 車迟國滅妖興僧——三教歸一，敬僧敬道。
    state
        .knowledge
        .push("車迟國滅三妖，興佛僧，三教歸一".to_string());

    // 劫難簿：祛道興僧（第 35 難）。

    let _monkey = CharacterId::SUN_WUKONG;
    let _tang = CharacterId::TANG_SANZANG;
    state.tribulations.push(TribulationId::of(43));
    state.tribulations.push(TribulationId::of(44));
}
