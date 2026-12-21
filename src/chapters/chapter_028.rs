//! 第二八回：花果山群妖聚義　黑松林三藏逢魔
//!
//! 行者自花果山被逐，思緒難平，徑回本山。山已焦枯——當年鬧天宮，二郎
//! 神率梅山七弟兄放火燒壞，洞外喬松皆倚倒，崖前翠柏盡稀少。老小群猴
//! 出迎叩問，行者大怒，作法呼風捲起碎石，擊潰來山獵戶千餘人馬，收
//! 其衣甲兵器，豎「重修花果山，復整水簾洞，齊天大聖」花旗，招魔聚
//! 獸，積草屯糧，逍遙自在。
//!
//! 唐僧獨坐松林，八戒下山化齋貪睡，沙僧尋之，师徒三人失散；唐僧
//! 誤入寶塔，為黃袍怪所攝，縛定魂樁。八戒、沙僧趕至波月洞，與黃袍
//! 怪雲端廝殺數十回合，不分勝負。
//!
//! 本章對應劫難簿「黑松林失散」（第 21 難）之起，至第 29 回完結。

use crate::world::{Character, TribulationId, WorldState};

/// 花果山——行者故山，今日焦枯。
const HUAGUO_MOUNTAIN: &str = "花果山";

/// 水簾洞——花果山勝境，行者巢穴。
const WATER_CURTAIN_CAVE: &str = "水簾洞";

/// 齊天大聖——行者自封，花旗所書。
const GIANT_HEAVEN_SAGE: &str = "齊天大聖";

/// 獵戶——來山打獵之人，被行者作法擊潰。
const HUNTERS: &str = "獵戶";

/// 黑松林——唐僧失散處，黃袍怪出沒之地。
const BLACK_PINE_FOREST: &str = "黑松林";

/// 波月洞——黃袍怪巢穴，碗子山寶塔下。
const BOTE_DONG: &str = "波月洞";

/// 黃袍怪——黑松林妖怪，吞食唐僧。
const HUANG_PAOGUAI: &str = "黃袍怪";

/// 定魂樁——唐僧被縛之處。
const SOUL_ANCHOR_PILE: &str = "定魂樁";

/// 播放第二八回：花果山群妖聚義，黑松林三藏逢魔。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 花果山焦枯——二郎神放火燒壞，群猴叩問大聖歸來。
    for place in [HUAGUO_MOUNTAIN, WATER_CURTAIN_CAVE].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 行者作法呼風——捲碎石擊潰獵戶千餘人馬，收其衣甲兵器，豎「修
    // 重花果山，復整水簾洞，齊天大聖」花旗。
    next.knowledge.push(format!(
        "{}作法呼風捲碎石，擊潰{}千餘人馬，收其衣甲兵器，豎「修重花果山，\
        復整水簾洞，{}」花旗",
        Character::sun_wukong().name,
        HUNTERS,
        GIANT_HEAVEN_SAGE
    ));

    // 群妖聚義——行者逍遙花果山，招魔聚獸，積草屯糧，眾猴稱萬歲。
    next.knowledge.push(format!(
        "{}逍遙花果山，招魔聚獸，積草屯糧，眾猴稱「{}」",
        Character::sun_wukong().name,
        GIANT_HEAVEN_SAGE
    ));

    // 唐僧失散——八戒下山化齋貪睡，沙僧尋之，唐僧獨坐黑松林。
    next.knowledge.push(format!(
        "{}下山化齋貪睡，沙僧尋之，唐僧獨坐{}失散",
        Character::zhu_bajie().name,
        BLACK_PINE_FOREST
    ));

    // 唐僧被攝——誤入寶塔，黃袍怪攔路，縛定魂樁。
    next.knowledge.push(format!(
        "{}誤入寶塔，為{}所攝，縛{}上",
        "唐僧", HUANG_PAOGUAI, SOUL_ANCHOR_PILE
    ));

    // 八戒、沙僧大戰黃袍怪——雲端廝殺數十回合，不分勝負。
    next.knowledge.push(format!(
        "{}、{}趕至{}，與{}雲端廝殺數十回合，不分勝負",
        Character::zhu_bajie().name,
        Character::sha_wujing().name,
        BOTE_DONG,
        HUANG_PAOGUAI
    ));

    // 劫難簿「黑松林失散」（第 21 難）——師徒失散，唐僧被捉。
    let _karma21 = TribulationId::of(21);

    let _monkey = Character::sun_wukong();
    let _pig = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
}
