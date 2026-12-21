//! 第九五回：假合真形擒玉兔　真陰歸正會靈元
//!
//! 唐僧憂愁隨國王至後宮，行者丁在毘盧帽頂，運神光睜火眼金睛，
//! 見公主頭頂微露妖氛，便急呼師父：公主是個假的，使出法身拿他。
//! 行者現本相，揪住公主便罵。妖精掙脫，解衣捽頭，取出搗藥杵亂打，
//! 行者掣鐵棒相迎，兩相賭鬥，殺出花園，大戰半日不分勝負。妖精
//! 化清風跑向西天門，被護國天王帥龐劉苟畢四大元帥攔住，又鬥十
//! 數合，妖精見不能勝，化金光敗走正南，遁入毛穎山。行者識破，
//! 喚出山神土地詰問，方知妖曾在宮中，又攝藏了國王公主。行至山
//! 頂石窟，妖精掙出，拏藥杵來打，且戰且退，直抵半空。正危急間，
//! 太陰星君親率姮娥仙子降彩雲而至，喝止行者。原來妖精是廣寒宮
//! 搗玄霜仙藥之玉兔，因十八年前素娥仙子打他一掌，思凡下界投胎
//! 天竺國正宮，卻被玉兔懷恨，私走宮中，拋素娥於荒野，變作公主
//! 模樣，欲配唐僧取元陽，以報前仇。唐僧聞說，感其冤抑，哀哭不
//! 已。國王悔愧，遂率百官請唐僧四眾往布金禪寺尋真公主。唐僧
//! 具述老院主陳情始末，國王大悲，親至寺中，開門見公主，抱持
//! 痛哭。國王遂改百腳山為寶華山，敕封布金禪寺，封老僧為報國僧官，
//! 選雄雞千隻撒放山中，以除蜈蚣之害。公主回宮，君臣歡宴。唐僧
//! 辭王，國王苦留，饋贈金銀寶貝，師徒一毫不受。唐僧遂與八戒
//! 沙僧西行，未知的前路如何，且聽下回分解。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 廣寒宮——玉兔所居之月宮。
const GUANGHAN_PALACE: &str = "廣寒宮";

/// 毛穎山——玉兔敗陣後藏身之所。
const MAOYING_MOUNTAIN: &str = "毛穎山";

/// 布金禪寺——真公主被囚之所。
const BUJIN_TEMPLE: &str = "布金禪寺";

/// 寶華山——原名百腳山，唐僧請國王改以紀功。
const BAOHUA_MOUNTAIN: &str = "寶華山";

/// 搗藥杵——玉兔所持兵器，月宮之靈根。
const PESTLE: &str = "搗藥杵";

/// 太陰星君——月宮之主，收玉兔歸正。
const LUNAR_GODDESS: &str = "太陰星君";

/// 玉兔——嫦娥之敵，假合真形，欲配唐僧取元陽。
const JADE_RABBIT: &str = "玉兔";

/// 素娥仙子——真公主之先身，曾打玉兔一掌，思凡下界投胎天竺國。
const PRINCESS_SU_E: &str = "素娥仙子";

/// 真假公主之爭——此即第 78 難「天竺招婚」之 culmination。
const TIANZHU_MARRIAGE_TRAP: &str = "天竺招婚之局被識破，玉兔伏誅";

/// 播放第九五回：假合真形擒玉兔，真陰歸正會靈元。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    assert_eq!(_chapter, 95);

    // 布金禪寺——真公主被囚之地。
    if !next.locations.iter().any(|l| l.contains(BUJIN_TEMPLE)) {
        next.locations.push(BUJIN_TEMPLE.to_string());
    }
    // 毛穎山——玉兔藏身之所。
    if !next.locations.iter().any(|l| l.contains(MAOYING_MOUNTAIN)) {
        next.locations.push(MAOYING_MOUNTAIN.to_string());
    }
    // 寶華山——唐僧請國王改百腳山之名。
    if !next.locations.iter().any(|l| l.contains(BAOHUA_MOUNTAIN)) {
        next.locations.push(BAOHUA_MOUNTAIN.to_string());
    }

    // 行者辨妖——在御花園中現本相，揪住公主便罵，妖精掙脫取搗藥杵亂打。
    next.knowledge.push(format!(
        "{}在御花園現本相，揪{}罵其弄假成真，妖精掙脫取{}亂打",
        CharacterId::SUN_WUKONG,
        JADE_RABBIT,
        PESTLE
    ));

    // 太陰星君收玉兔——廣寒宮玉兔私走，素娥仙子思凡下界，玉兔懷仇
    // 拋素娥於荒野，變作公主欲配唐僧。
    next.knowledge.push(format!(
        "{}收{}歸正：{}本月宮搗藥之兔，因{}曾打其一掌，思凡下界投胎天竺國正宮；{}懷恨，私走官中，拋{}於荒野，變作公主",
        LUNAR_GODDESS,
        JADE_RABBIT,
        GUANGHAN_PALACE,
        PRINCESS_SU_E,
        JADE_RABBIT,
        PRINCESS_SU_E
    ));

    // 國王尋真公主——唐僧具陳布金禪寺老院主陳情，國王大悲，
    // 親至寺中開門見公主，抱持痛哭。
    next.knowledge.push(format!(
        "{}與{}等同國王尋真公主，{}哭認其女，遂同歸宮",
        CharacterId::TANG_SANZANG,
        CharacterId::SUN_WUKONG,
        "天竺國王"
    ));

    // 寶華山改封——國王改百腳山為寶華山，敕封布金禪寺，封老僧
    // 為報國僧官，撒雄雞千隻以除蜈蚣。
    next.knowledge.push(format!(
        "{}改{}為{}，敕封{}，封老僧為報國僧官，選雄雞千隻撒放山中除蜈蚣",
        "天竺國王", "百腳山", BAOHUA_MOUNTAIN, BUJIN_TEMPLE
    ));

    // 劫難簿「天竺招婚」（第 78 難）——此難至此結束。
    let _karma = TribulationId::of(78);
}
