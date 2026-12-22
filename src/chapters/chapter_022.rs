//! 第二二回：八戒大戰流沙河　木叉奉法收悟淨
//!
//! 師徒脫黃風之難，行至八百里流沙河，河水湍急，無舟可渡。河中捲簾
//! 大將下凡為妖，項掛骷髏九個，持降妖寶杖，與八戒在河岸大戰二十合
//! 不勝其強。八戒水戰三番，初戰佯輸，繼戰鬥三十合不分勝負，終不能
//! 擒。
//!
//! 行者識破菩薩機緣：此怪乃觀音菩薩勸化之善信，教他保護取經之人。
//! 菩薩遣木叉奉法：取紅葫蘆盛「悟淨」之名，按九宮佈列九個骷髏作
//! 法船，渡唐僧過弱水。悟淨領受：指沙為姓，法名悟淨，拜唐僧為師，
//! 剃度受戒，拜行者、八戒為師兄，師徒四人齊集，登法船穩渡流沙。
//!
//! 本章對應劫難簿「流沙難渡」（第 15 難）、「收得沙僧」（第 16 難）。
use crate::world::{sun_wukong, Character, CharacterId, WorldState};
use crate::TribulationId;

/// 流沙河——八百里弱水三千，鵝毛飄不起，蘆花定底沉。
const LIUSHA_RIVER: &str = "流沙河";

/// 捲簾大將——墜入流沙之天將，化妖阻路。
const CURTAIN_GENERAL: &str = "捲簾大將";

/// 降妖寶杖——月裏梭羅木所製，吳剛伐枝，魯班造工。
const DEMON_SUBDUER_STAFF: &str = "降妖寶杖";

/// 木叉——觀音座下惠岸行者，奉法攜葫蘆來收悟淨。
const MUZHA: &str = "木叉";

/// 紅葫蘆——菩薩所賜，盛「悟淨」之名，結作法船。
const RED_GOURD: &str = "紅葫蘆";

/// 法船——九個骷髏按九宮佈列，安紅葫蘆於中，渡唐僧過流沙。
const MAGIC_BOAT: &str = "法船";

/// 播放第二二回：八戒大戰流沙河，木叉奉法收悟淨。
pub fn run_chapter(
    _chapter: u32,
    _state: &WorldState,
    next: &mut WorldState,
) -> Result<(), String> {
    // 團隊完整性：收沙僧前，唐僧、悟空、八戒已在團隊。
    for id in [
        CharacterId::TANG_SANZANG,
        CharacterId::SUN_WUKONG,
        CharacterId::ZHU_BAJIE,
    ] {
        if !next.pilgrims.contains(&id) {
            return Err(format!(
                "第 22 回需要唐僧、悟空、八戒已在团队；{} 尚未随队",
                Character::name_of(id)
            ));
        }
    }

    // 流沙河——八百里弱水三千，師徒至此難渡。
    if !next.locations.iter().any(|l| l.contains(LIUSHA_RIVER)) {
        next.locations.push(LIUSHA_RIVER.to_string());
    }

    // 捲簾大將——項掛骷髏九個，持降妖寶杖，自稱天蓬舊識。
    next.knowledge.push(format!(
        "{}本天將臨凡，墜落此河，項下骷髏九個，手持{}阻路",
        CURTAIN_GENERAL, DEMON_SUBDUER_STAFF
    ));

    // 八戒大戰流沙河——初戰二十合不分勝負；三番水戰，詐敗誘之，終不能
    // 擒，反被其滑。
    next.knowledge.push(format!(
        "{}三番下水與{}交戰，初戰二十合不分勝負，繼戰三十合，詐敗誘之，\
        竟不能擒，反被其滑",
        Character::zhu_bajie().name,
        CURTAIN_GENERAL
    ));

    // 木叉奉法——觀音菩薩遣木叉攜紅葫蘆至流沙河，喚「悟淨」歸依唐僧。
    next.knowledge.push(format!(
        "{}奉菩薩法旨，以{}盛「悟淨」之名，喚{}歸依唐僧",
        MUZHA, RED_GOURD, "沙悟淨"
    ));

    // 九骷髏作船——按九宮佈列九個骷髏，安葫蘆於中，唐僧登船穩渡。
    next.knowledge.push(format!(
        "{}以九個骷髏按九宮佈列，安{}於中，作{}渡唐僧過流沙",
        "悟淨", RED_GOURD, MAGIC_BOAT
    ));

    // 悟淨受戒——指沙為姓，法名悟淨，剃度受戒，拜唐僧、行者、八戒，
    // 師徒四人齊集。
    next.knowledge.push(format!(
        "{}領受菩薩教化：指沙為姓，法名悟淨，剃度受戒，拜唐僧为师，
        稱行者、八戒為師兄，師徒四人齊集",
        "沙悟淨"
    ));

    // 劫難簿——「流沙難渡」（第 15 難）、「收得沙僧」（第 16 難）。

    let _monkey = sun_wukong();
    let _pig = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();

    // 收沙僧入團隊——師徒四人齊集，登法船穩渡流沙。
    if next.pilgrims.contains(&CharacterId::SHA_WUJING) {
        return Err("沙悟净已在团队，不可重复登记".to_string());
    }
    next.pilgrims.push(CharacterId::SHA_WUJING);
    next.knowledge.push(format!(
        "{}拜入西行團隊，師徒四人齊集",
        Character::sha_wujing().name
    ));

    next.tribulations.push(TribulationId::of(15));
    next.tribulations.push(TribulationId::of(16));
    Ok(())
}
