//! 第三九回：一粒丹砂天上得　三年故主世間生
//!
//! 行者頭痛難忍，唐僧再念緊箍咒。行者哀告，自陳須往陰司查勘
//! 烏雞國王之魂。八戒又挑唆行者陽世醫活國王，唐僧信之再念。
//! 行者許諾陽世醫之，遂縱筋斗雲直入南天門，徑上三十三天兜率
//! 宮，請太上老君借九轉還魂丹一粒。老君初拒不允，終憐其功，
//! 賜丹一粒。行者噙丹回寺，塞國王口中，國王遂活，登寶座，
//! 與娘娘、太子相認。師徒辭行，唐僧以袈裟、經卷酬恩。
//! 本章對應劫難：第三十四難「大賭輸贏」、第三十五難「祛道興僧」、
//! 第三十六難「路逢大水」、第三十七難「身落天河」。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 寶林寺——唐僧夜宿之處。
const BAOLIN_TEMPLE: &str = "寶林寺";

/// 金鑾殿——烏雞國朝堂，國王復活復位之處。
const GOLDEN_HALL: &str = "金鑾殿";

/// 九轉還魂丹——太上老君煉就，可救三年之死者。
const NINE_TURN_SOUL_PILL: &str = "九轉還魂丹";

/// 太上老君——兜率宮煉丹之主，賜行者丹一粒。
const TAI_SHANG_LAO_JUN: &str = "太上老君";

/// 兜率宮——太上老君所在。
const DOUSHUAI_MANSION: &str = "兜率宮";

/// 三十三天——離恨天之上，老君宮闕所在。
const THIRTY_THREE_HEAVENS: &str = "三十三天";

/// 南天門——行者入天門之所。
const SOUTH_HEAVEN_GATE: &str = "南天門";

/// 烏雞國王——被全真謀害，投八角琉璃井三載，今蒙還魂復生。
const WUJI_GUOWANG: &str = "烏雞國王";

/// 全真——鍾南山道人，曾篡奪烏雞國江山。
const QUANZHEN: &str = "全真";

/// 假觀音——紅孩兒變騙八戒。
const FALSE_GUANYIN: &str = "假觀音";

/// 如意袋——紅孩兒收納八戒之袋。
const RUYI_BAG: &str = "如意袋";

/// 三昧真火——紅孩兒修煉之火，龍王私雨不能滅。
const SAMADHI_FIRE: &str = "三昧真火";

/// 金剛琢——老君護身法器，後文將掣住行者。
const DIAMOND_RING: &str = "金剛琢";

/// 播放第三九回：一粒丹砂天上得，三年故主世間生。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 行者頭痛——唐僧再念緊箍咒，行者哀告往陰司查勘國王魂魄。
    next.knowledge
        .push("唐僧再念緊箍咒，行者頭痛，哀告往陰司查勘國王魂魄".to_string());

    // 八戒挑唆——八戒又言陽世醫活之法，唐僧信之再念咒。
    next.knowledge
        .push("八戒挑唆行者陽世醫活國王，唐僧再念緊箍咒".to_string());

    // 行者許諾——行者許以陽世醫活國王，唐僧方止咒。
    next.knowledge.push("行者許諾陽世醫活國王".to_string());

    // 行者上三十三天——縱筋斗雲直入南天門，不謁靈霄寶殿，徑上兜率宮。
    next.knowledge
        .push("行者縱筋斗雲直入南天門，徑上三十三天兜率宮".to_string());

    // 老君賜丹——太上老君憐其功，賜九轉還魂丹一粒。
    next.knowledge
        .push("太上老君賜行者九轉還魂丹一粒".to_string());

    // 國王復活——行者噙丹回寺，塞國王口中，國王遂活，登金鑾寶座。
    next.knowledge
        .push("行者噙九轉還魂丹回寺，國王遂活，登金鑾寶座".to_string());

    // 國王與娘娘、太子相認——玉圭為憑，滿朝歡賀。
    next.knowledge
        .push("國王以白玉珪與娘娘、太子相認，滿朝歡賀".to_string());

    // 烏雞國、金鑾殿路過。
    for place in [BAOLIN_TEMPLE, GOLDEN_HALL].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 劫難簿：大賭輸贏（第 34 難）、祛道興僧（第 35 難）、
    // 路逢大水（第 36 難）、身落天河（第 37 難）。
    let _karma34 = TribulationId::of(34);
    let _karma35 = TribulationId::of(35);
    let _karma36 = TribulationId::of(36);
    let _karma37 = TribulationId::of(37);

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _sha = CharacterId::SHA_WUJING;
    let _tang = CharacterId::TANG_SANZANG;
}
