//! 第二四回：萬壽山大仙留故友　五莊觀行者竊人參
//!
//! 師徒行至萬壽山，入五莊觀。觀中鎮元大仙，道號「與世同君」，地仙之
//! 祖，因元始天尊簡帖邀往天上講經，臨行囑咐二童清風、明月接待故友
//! 唐僧，取兩人參果相奉。唐僧肉眼凡胎，誤以為三朝未滿的孩童，堅辭不
//! 食；二童無奈，自食其二。
//!
//! 八戒隔牆窺見，涎涎欲滴，慫恿行者偷取。行者潛入丹室取金擊子，
//! 至靈根園中偷敲三枚人參果，兄弟三人各食一枚；果核落地即鑽土不
//! 見。八戒仍絮不休，欲得再一。二童醒覺查園，只見二十二枚，遂指
//! 唐僧偷吃，穢語辱罵。
//!
//! 本章對應劫難簿「五莊觀中」（第 18 難）；「難活人參」（第 19 難）
//! 伏筆於此——靈根園中金擊子，是日後醫樹之器。
use crate::world::{Character, WorldState};
use crate::TribulationId;

/// 萬壽山——仙山福地，五莊觀所在。
const WANSHOU_MOUNTAIN: &str = "萬壽山";

/// 五莊觀——鎮元大仙道場，門聯「長生不老神仙府，與天同壽道人家」。
const WUZHUANG_VIEW: &str = "五莊觀";

/// 鎮元大仙——地仙之祖，道號與世同君，元始天尊門下大弟子。
const ZHENYUAN_DAXIAN: &str = "鎮元大仙";

/// 與世同君——鎮元大仙混名。
const WITH_SHI_TONGJUN: &str = "與世同君";

/// 清風、明月——五莊觀兩名看家仙童，鎮元大仙門下。
const QINGFENG_MINGYUE: &str = "清風、明月";

/// 人參果——混沌初分鴻蒙始判之靈根，草還丹，三千年一開花，再三千年
/// 一結果，短頭一萬年方熟，一萬年只結三十枚。
const RENSHEN_FRUIT: &str = "人參果";

/// 金擊子——敲打人參果之金器，窗櫺上懸掛，赤金兩尺許。
const GOLDEN_BULLET: &str = "金擊子";

/// 靈根園——五莊觀後園，參天道地靈根大樹所在。
const SPIRIT_GARDEN: &str = "靈根園";

/// 播放第二四回：萬壽山大仙留故友，五莊觀行者竊人參。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 萬壽山、五莊觀——鎮元大仙道場，地仙之祖留故人唐僧。
    for place in [WANSHOU_MOUNTAIN, WUZHUANG_VIEW].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }
    next.knowledge.push(format!(
        "{}道號「{}」，地仙之祖，元始天尊門下大弟子，因天尊簡帖赴上清天彌羅宮講經",
        ZHENYUAN_DAXIAN, WITH_SHI_TONGJUN
    ));

    // 觀中二童——清風、明月奉命接待唐僧，取兩人參果相奉。
    next.knowledge.push(format!(
        "{}奉師命，以{}奉唐僧，權表故舊之情",
        QINGFENG_MINGYUE, RENSHEN_FRUIT
    ));

    // 唐僧拒食——肉眼凡胎，誤認人參果乃三朝未滿孩童，三推四辭。
    next.knowledge.push(format!(
        "{}肉眼凡胎，見{}形狀如嬰孩，堅辭不食，二童無奈自食其二",
        "唐僧", RENSHEN_FRUIT
    ));

    // 八戒竊果——隔牆窺見，涎涎欲滴，慫恿行者偷金擊子入靈根園。
    next.knowledge.push(format!(
        "{}隔牆窺見{}，涎涎欲滴，慫恿{}潛入道房取{},入{}偷敲三枚",
        Character::zhu_bajie().name,
        RENSHEN_FRUIT,
        Character::sun_wukong().name,
        GOLDEN_BULLET,
        SPIRIT_GARDEN
    ));

    // 行者偷果——金擊子敲落，兄弟三人各食一枚；果核落地即鑽土不見。
    next.knowledge.push(format!(
        "{}以{}偷敲{}三枚，兄弟三人各食一枚，果核落地鑽土不見",
        Character::sun_wukong().name,
        GOLDEN_BULLET,
        RENSHEN_FRUIT
    ));

    // 八戒貪心——仍絮絮叨叨，欲得再一枚，聲稱「再得一個兒吃吃才好」。
    next.knowledge.push(format!(
        "{}貪心不足，仍嚷「再得一個兒吃吃才好」，將{}丟進道房，竟不睬二童",
        Character::zhu_bajie().name,
        GOLDEN_BULLET
    ));

    // 二童查園——果數不對，指認唐僧一夥偷吃，穢語辱罵。
    next.knowledge.push(format!(
        "{}查園，發現{}由三十枚減至二十二枚，指認唐僧一夥偷吃，穢語辱罵",
        QINGFENG_MINGYUE, RENSHEN_FRUIT
    ));

    // 劫難簿「五莊觀中」（第 18 難）——唐僧路過五莊觀，因人參果之隙。
    // 「難活人參」（第 19 難）之因，伏筆於此。

    let _tang = Character::tang_sanzang();
    let _monkey = Character::sun_wukong();
    let _pig = Character::zhu_bajie();
    next.tribulations.push(TribulationId::of(18));
    next.tribulations.push(TribulationId::of(19));
}
