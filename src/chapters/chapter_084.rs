//! 第八四回：難滅伽持圓大覺　法王成正體天然
//!
//! 師徒離陷空山，行經夏至，炎熱難當。忽逢一道老母扶杖攙童，警告前方
//! 滅法國國王結怨，許下羅天大願，要殺一萬和尚。行者火眼金睛，識得老母
//! 乃觀音菩薩與善財童子，菩薩勸其不入滅法國。行者變化撲燈蛾，潛入城中，
//! 借得王小二店中衣巾，四眾扮作販馬客商，在趙寡婦店安歇。三更，賊人
//! 聽行者言中有銀兩，夥眾抬櫃出城劫掠，行至城門被官軍奪櫃擒馬。
//! 行者夜闖皇城，使大分身法佈散瞌睡蟲，拔毫毛化作千百剃刀，一夜之間
//! 剃盡皇宮內院、五府六部官員髮髻。次日早朝，君臣上殿，俱是光頭，
//! 國王恍然悟前非，改國號「欽法國」，師徒得以通行。
use crate::world::{Character, WorldState};

use crate::TribulationId;

/// 滅法國——國王許願殺僧，師徒避行之路。
const MIEFO_STATE: &str = "滅法國";

/// 欽法國——國王悔悟，改號之後。
const QINF_CODE_STATE: &str = "欽法國";

/// 趙寡婦店——四眾扮俗人借宿之處。
const ZHAO_WIDOW_SHOP: &str = "趙寡婦店";

/// 王小二店——行者借衣巾之鋪。
const WANG_XIAOER_SHOP: &str = "王小二店";

/// 撲燈蛾——行者入城窺探之變化。
const MOTH: &str = "撲燈蛾";

/// 播放第八四回：難滅伽持圓大覺，法王成正體天然。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 滅法國、欽法國——國王因緣轉變，國號更張。
    for place in [MIEFO_STATE, QINF_CODE_STATE].iter() {
        if !state.locations.iter().any(|l| l.contains(place)) {
            state.locations.push(place.to_string());
        }
    }

    // 觀音菩薩化身老母示警——行者識破，勸三眾不入滅法國。
    state
        .knowledge
        .push("觀音菩薩化老母，勸唐僧勿入滅法國".to_string());

    // 行者借衣巾、扮販馬客商——趙寡婦店、王小二店均受其便。
    state.knowledge.push(format!(
        "行者借{}衣巾，四眾扮作{}，夜宿{}",
        WANG_XIAOER_SHOP, "販馬客商", ZHAO_WIDOW_SHOP
    ));

    // 賊抬櫃出城——官軍奪櫃擒馬，唐僧等困櫃中。
    state
        .knowledge
        .push("賊夥抬櫃出城，官軍奪櫃擒馬，唐僧與三眾困櫃中".to_string());

    // 夜闖皇城，剃盡文武髮髻——法王滅法，法法歸一。
    state.knowledge.push(format!(
        "行者使大分身法，拔毫毛化剃刀，一夜剃盡{}內院及五府六部文武髮髻",
        MIEFO_STATE
    ));

    // 國王悔悟，改國號欽法國——五聖得以通行。
    state.knowledge.push(format!(
        "{}國王悟前非，改號{}，師徒得通行",
        MIEFO_STATE, QINF_CODE_STATE
    ));

    // 劫難簿——滅法國難行（第七十難）。

    // 唐僧身在其中，國號更張乃天下事。
    let _tang = Character::tang_sanzang();
    let _ = _tang;
    state.tribulations.push(TribulationId::of(76));
    state.tribulations.push(TribulationId::of(77));
}
