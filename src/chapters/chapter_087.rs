//! 第八七回：鳳仙郡冒天止雨　孫大圣勸善施霖
//!
//! 師徒至天竺外郡鳳仙郡，見三年旱災：田畝荒涼，斗粟百金，十歲女童易
//! 米三升。郡侯榜文招賢，求法師祈雨。行者當眾慨然應諾。郡侯焚香懇請，
//! 行者喚來東海龍王敖廣，龍王言未奉玉帝旨意不敢擅雨。行者遂上天求旨，
//! 玉帝言郡侯三年前十二月二十五日推倒齋天素供喂狗，又口出穢言，故立
//! 米山、面山、黃金大鎖三事，直待雞啄米盡、犬舔面盡、燈燎鎖梃，方
//! 該下雨。四天師傳語行者：但勸郡侯歸善，一念善慈即福自來。
//! 行者返下界，郡侯叩頭懺悔，召僧道啟建道場，滿城念佛。善念動天，
//! 直符使者將文牒奏上，米面山俱倒、鎖梃亦斷。天尊遣鄧、辛、張、陶
//! 四將率閃電娘子，隨行者下降鳳仙郡，聲雷掣電，甘雨三尺零四十二點。
use crate::world::{Character, WorldState};

use crate::TribulationId;

/// 鳳仙郡——天竺外郡，三年旱灾之地。
const FENGXIAN_COMMANDERY: &str = "鳳仙郡";

/// 甘霖普濟寺——郡侯所建，為唐僧留名之寺。
const GANLIN_TEMPLE: &str = "甘霖普濟寺";

/// 東海龍王——敖廣，行者喚雨之龍。
const EAST_DRAGON_KING: &str = "東海龍王敖廣";

/// 米山——玉帝所立三事之一。
const RICE_MOUNTAIN: &str = "米山";

/// 面山——玉帝所立三事之二。
const NOODLE_MOUNTAIN: &str = "面山";

/// 黃金大鎖——玉帝所立三事之三。
const GOLDEN_LOCK: &str = "黃金大鎖";

/// 鄧、辛、張、陶四將——雷部神將。
const FOUR_THUNDER_GENERALS: &str = "鄧辛張陶四將";

/// 閃電娘子——雷部女將。
const LIGHTNING_LADIES: &str = "閃電娘子";

/// 播放第八七回：鳳仙郡冒天止雨，孫大圣勸善施霖。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 鳳仙郡三年不雨。
    if !next
        .locations
        .iter()
        .any(|l| l.contains(FENGXIAN_COMMANDERY))
    {
        next.locations.push(FENGXIAN_COMMANDERY.to_string());
    }

    // 郡侯榜文求雨——行者慨然應諾。
    next.knowledge.push(format!(
        "{}郡侯榜文招賢，求法師祈雨；{}慨然應諾，喚{}至郡",
        FENGXIAN_COMMANDERY, "孫大圣", EAST_DRAGON_KING
    ));

    // 玉帝所立三事——米山、面山、黃金大鎖。
    next.knowledge.push(format!(
        "玉帝立{}、{}、{}三事：雞啄米盡、犬舔面盡、燈燎鎖梃，方該下雨",
        RICE_MOUNTAIN, NOODLE_MOUNTAIN, GOLDEN_LOCK
    ));

    // 四天師傳語——一念善慈，天必從之。
    next.knowledge
        .push("四天師傳語：一念善慈，驚動上天，米面山即倒，鎖梃即斷".to_string());

    // 郡侯歸善——啟建道場，滿城念佛。
    next.knowledge.push(format!(
        "{}叩頭懺悔，召僧道啟建道場；滿城百姓念佛，善聲盈耳",
        FENGXIAN_COMMANDERY
    ));

    // 天尊遣四將——甘雨三尺零四十二點。
    next.knowledge.push(format!(
        "天尊遣{}率{}下降，聲雷掣電，甘雨三尺零四十二點",
        FOUR_THUNDER_GENERALS, LIGHTNING_LADIES
    ));

    // 甘霖普濟寺——郡侯為唐僧留名建寺。
    next.knowledge.push(format!(
        "郡侯建{}，留唐僧名號；五風十雨，民安樂",
        GANLIN_TEMPLE
    ));

    // 劫難簿——鳳仙郡求雨（第七十二難）。

    // 唐僧坐鎮，佛門加被。
    let _tang = Character::tang_sanzang();
    let _ = _tang;
    next.tribulations.push(TribulationId::of(80));
}
