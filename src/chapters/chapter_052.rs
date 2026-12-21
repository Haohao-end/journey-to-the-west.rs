//! 第五二回：悟空大鬧金洞　如來暗示主人公
//!
//! 行者得金箍棒復出戰，兕怪再顯神通，拋起圈子，盡套諸天神兵法器。
//! 如來看破根源，以金丹砂陷之，又遭套去；乃指示上離恨天兜率宮，
//! 太上老君親往，一把接住圈子，一扇現出青牛本相，收妖歸山。

use crate::world::{Character, CharacterId, TribulationId, WorldState};

/// 金兜洞——兕大王所據，山洞四周，皆是石壁。
const JINDOU_DONG: &str = "金兜洞";

/// 金剛琢——太上老君至寶，善能套取天下諸物，水火不侵。
const DIAMOND_SNARE: &str = "金剛琢";

/// 離恨天兜率宮——太上老君修道之所。
const DOULAI_PALACE: &str = "離恨天兜率宮";

/// 太上老君——金兜洞兕怪之主人，金剛琢之所有者。
const LAOZUN: &str = "太上老君";

/// 金丹砂——如來法寶，羅漢施放，能陷妖魔於無地。
const GOLDEN_SAND: &str = "金丹砂";

/// 播放第五二回：行者盜回金箍棒再戰，如來暗示老君，青牛伏法。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // ---------- 再戰金兜洞 ----------
    // 行者盜棒出洞，與兕怪再戰。那怪又取出圈子，將太子的六般兵器、
    // 火德火具、天王刀、行者鐵棒，一齊盡套而去，眾神再次赤手空拳。
    next.knowledge
        .push("兕怪以金剛琢套去哪吒太子六般兵器".to_string());
    next.knowledge
        .push("兕怪以金剛琢套去火德星君火具".to_string());
    next.knowledge
        .push("兕怪以金剛琢套去李天王兵器、行者鐵棒".to_string());
    if !next.locations.iter().any(|l| l.contains(JINDOU_DONG)) {
        next.locations.push(JINDOU_DONG.to_string());
    }

    // ---------- 如來暗示 ----------
    // 行者求助如來，如來說出：此怪非凡間之物，金剛琢乃老君法器。
    // 羅漢下砂陷之，又被套去。如來令降龍、伏虎二羅漢傳語：
    // 往離恨天兜率宮尋太上老君，庶幾可一鼓擒之。
    next.knowledge
        .push("如來暗示兕怪背後有太上老君".to_string());
    next.knowledge.push("金丹砂又被金剛琢套去".to_string());
    let _karma = TribulationId::of(40);

    // ---------- 兜率宮尋根 ----------
    // 行者上不設殿、不登寶殿，徑入離恨天，直撞見太上老君。
    // 原來老君童子盹睡，青牛偷食丹粒，下界七日；老君金剛琢不見，
    // 始知孽畜攜寶下界。老君執芭蕉扇親往金山界收妖。
    for place in [DOULAI_PALACE, LAOZUN].iter() {
        if !next.knowledge.iter().any(|k| k.contains(place)) {
            next.knowledge.push(place.to_string());
        }
    }
    next.knowledge
        .push("太上老君親收青牛怪，金剛琢復歸".to_string());
    // 老君扇子一搧，圈子脫手；又一搧，青牛力軟筋麻，現出本相，
    // 老君以金剛琢穿其鼻，縛妖歸天。
    next.knowledge
        .push("太上老君以金剛琢穿青牛鼻縛之".to_string());

    // 唐僧師徒脫困——金兜洞中群妖盡滅，白骨精、沙僧、白龍馬皆釋縛。
    next.knowledge
        .push("唐僧、八戒、沙僧脫困於金兜洞".to_string());

    let _golden_ornament = DIAMOND_SNARE;
    // 太上老君——以 ID 指認，其親臨金山界收妖。
    let _laozi = CharacterId::LAOMEI;
    let _wukong = Character::sun_wukong();
    let _bajie = Character::zhu_bajie();
    let _tang = Character::tang_sanzang();
}
