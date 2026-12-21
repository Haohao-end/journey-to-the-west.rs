//! 第九七回：金酬外護遭魔蟄　聖顯幽魂救本原
//!
//! 銅臺府地靈縣城中有夥兇徒，宿娼賭飲，費盡家私，無計過活，遂
//! 夥同十數人做賊，夜雨乘隙打劫寇員外家。員外出門哀告，被一腳
//! 踢死。員外之母遂教二子寇梁、寇棟告狀，誣唐僧点燈、八戒殺人、
//! 沙僧劫銀、行者打死員外。刺史受理，帶人出西門捕獲唐僧四眾。
//! 唐僧師徒行至華光行院避雨，遇强徒攔路，行者用定身法定住眾賊，
//! 奪回寇家金銀服飾，欲送還寇家報恩，不意又被官兵捕獲，以強盜
//! 罪名送入監牢。行者知師父該有牢獄之災，隱忍不發，四更脫身，
//! 變作蜢蟲飛至寇家，借員外亡魂顯靈，令寇家解狀，釋放唐僧師徒。
//! 又飛至刺史家中，以刺史伯父顯靈相嚇，刺史懼而釋放。唐僧出獄，
//! 詣獄中問明冤情，率眾還寇家吊慰。行者又飛入幽冥，至森羅殿
//! 央十殿閻君查詢寇洪陰司案卷，地藏王菩薩喜其齋僧積善，收為掌
//! 善緣簿案長，聽行者請求，復延員外陽壽一紀，令其還陽辨冤。員外
//! 果於棺中甦醒，一家老小叩謝，刺史亦寬其子罪。唐僧師徒復西行，
//! 未知的前路如何，且聽下回分解。

use crate::world::{CharacterId, TribulationId, WorldState};

const BENEFACITOR_KOU: &str = "寇洪";

/// 銅臺府——天竺國之城，刺史坐堂。
const TONGTAI_PREFECTURE: &str = "銅臺府";

/// 地靈縣——銅臺府屬縣。
const DILING_COUNTY: &str = "地靈縣";

/// 華光行院——唐僧師徒避雨之所，遇攔路强徒。
const HUAGUANG_COURT: &str = "華光行院";

/// 寇員外家——盗贼打劫之所，員外被踢死。
const BENEFACITOR_KOU_MANSION: &str = "寇員外家";

/// 冥府幽魂——寇洪亡魂顯靈，令寇家解狀；刺史伯父亦顯靈相告。
const SPOOK_OF_KOU: &str = "寇洪幽魂顯靈";

/// 地藏王菩薩——幽府之主，憐寇洪積善，延其陽壽一紀，令還陽辨冤。
const KSITIGARBHA: &str = "地藏王菩薩";

/// 唐僧師徒被以盜賊罪名監禁——此即第 79 難「銅臺府監禁」之正難。
const TANG_IMPRISONED_IN_TONGTAI: &str = "唐僧師徒被誣為盜賊，監禁銅臺府牢獄";

/// 播放第九七回：金酬外護遭魔蟄，聖顯幽魂救本原。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    assert_eq!(_chapter, 97);

    // 銅臺府地靈縣——寇家劫案發生地，刺史坐堂。
    for place in [TONGTAI_PREFECTURE, DILING_COUNTY].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 唐僧師徒蒙冤——被以強盜罪名囚禁，此第 79 難「銅臺府監禁」之正難。
    next.knowledge.push(format!(
        "{}被以強盜罪名監禁，此即第79難「{}」之正難",
        CharacterId::TANG_SANZANG,
        "銅臺府監禁"
    ));

    // 行者智脫——四更脫身，變作蜢蟲，先至寇家使員外亡魂顯靈，再至
    // 刺史家以刺史伯父顯靈相嚇，刺史懼而釋放。
    next.knowledge.push(format!(
        "{}四更脫身，變作蜢蟲，先至{}使{}亡魂顯靈，令寇家解狀，再至{}伯父顯靈相嚇，刺史懼而釋放",
        CharacterId::SUN_WUKONG,
        BENEFACITOR_KOU_MANSION,
        BENEFACITOR_KOU,
        TONGTAI_PREFECTURE
    ));

    // 冥府尋魂——唐僧師徒入幽冥，至森羅殿，地藏王菩薩憐寇洪積善，
    // 收為掌善緣簿案長，聽行者請求，復延員外陽壽一紀，令還陽辨冤。
    next.knowledge.push(format!(
        "{}入{}至{}，{}憐{}積善，收為掌善緣簿案長，聽{}請求，復延{}陽壽一紀，令還陽辨冤",
        CharacterId::SUN_WUKONG,
        "幽冥地界",
        "冥王殿",
        KSITIGARBHA,
        BENEFACITOR_KOU,
        CharacterId::SUN_WUKONG,
        BENEFACITOR_KOU
    ));

    // 劫難簿「銅臺府監禁」（第 79 難）——此難至此結束。
    let _karma = TribulationId::of(79);
}
