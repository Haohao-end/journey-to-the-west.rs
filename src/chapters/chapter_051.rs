//! 第五一回：心猿空用千般計　水火無功難煉魔
//!
//! 兕怪居金山金洞，神通廣大。行者空手敗陣，上天門查勘，玉帝查無
//! 思凡之星；遣李天王父子並雷公下界，太子的六般兵器被圈子一撈而空。
//! 火德星君縱火，眾火具又被套去；水德星君遣黃河水伯傾水灌洞，一盂
//! 河水浩浩滔滔，竟不能灌入石門，反漫四野。行者變化偷棒、撒豆成兵，
//! 皆被圈子收去；最後盜回金箍棒，打退群妖，卻終無奈那圈子何也。

use crate::world::{Character, TribulationId, WorldState};

/// 金山金洞——兕怪所據之洞天，洞門緊閉，崖下無精。
const JINSHAN_JINDONG: &str = "金山金洞";

/// 金剛琢——白森森的圈子，拋起能套天下諸物，水火兵刃俱莫能近。
const DIAMOND_SNARE: &str = "金剛琢";

/// 北天門烏浩宮——水德星君所居，黃河水伯掌白玉盂，半盂即一河之水。
const WUDE_PALACE: &str = "烏浩宮";

/// 南天門彤華宮——火德星君所居，火部眾神縱火之处。
const HUODE_PALACE: &str = "彤華宮";

/// 唐僧被困金兜洞——此回劫難之起因（「山遇怪」之始）。
const TANG_CAUGHT_JINDOU: &str = "唐僧被困金山金洞";

/// 播放第五一回：萬般伎倆，終敵不過金剛琢。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 金山金洞——兕怪所據，行者空手敗陣，淚滴金山。
    if !next.locations.iter().any(|l| l.contains(JINSHAN_JINDONG)) {
        next.locations.push(JINSHAN_JINDONG.to_string());
    }

    // 上天查勘——玉帝傳旨可韓司查勘諸天星斗、二十八宿、七政羅計，
    // 並無思凡下界之星，兕怪之來歷成謎。
    next.knowledge.push("天上查無思凡下界之星".to_string());

    // 天王父子助陣——太子出陣，變三頭六臂，拋擲砍妖劍等六般兵器，
    // 被兕怪拋起圈子一撈而空，太子赤手逃生。
    next.knowledge
        .push("哪吒太子六般兵器被金剛琢套去".to_string());

    // 火德星君縱火——火鴉、火馬、火槍、火箭盡皆騰空，那怪全然不惧，
    // 又將圈子拋起，把火部火具一撈而空。
    next.knowledge.push("火德星君火具被金剛琢套去".to_string());

    // 水德星君施水——黃河水伯傾白玉盂之水，浩浩湯湯，漫山漫野，
    // 竟不能灌入洞中，兕怪撐住二門，滴水不侵。
    next.knowledge
        .push("黃河之水灌洞不著，反漫四野".to_string());
    next.knowledge.push("金剛琢水火無能克".to_string());

    // 偷棒復出——行者變麻蒼蠅、獾頭精潛入，覓得金箍棒，一路棒出洞門。
    next.knowledge.push("行者盜回金箍棒".to_string());

    // 撒豆成兵——毫毛變小猴，又被圈子收為本相；兕怪終夜安寢，
    // 圈圈護身，金剛琢如連珠鐲頭，勒在左肐膊上，不肯解下。
    next.knowledge.push("金剛琢乃太上老君至寶".to_string());

    // 劫難簿——此難名「山遇怪」，起於本章，至第五二回如來暗示、
    // 太上老君收妖而完。
    let _karma = TribulationId::of(39);

    // 唐僧被圍困——洞中八戒、沙僧仍綑縛未解，白龍馬在槽上。
    next.knowledge.push(TANG_CAUGHT_JINDOU.to_string());

    let _titan = Character::sun_wukong();
}
