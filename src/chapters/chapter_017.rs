//! 第十七回：孫行者大鬧黑風山　觀世音收伏熊羆怪
//!
//! 行者探得袈裟蹤跡——黑風山黑大王將袈裟作壽禮，大開「佛衣會」。
//! 行者怒不可遏，一棒打死白衣秀士（乃白花蛇精），追至黑風洞，
//! 與黑漢（黑熊精）大戰數十回合，不分勝負。黑漢關門拒戰，
//! 行者回見唐僧，告知袈裟下落。
//!
//! 行者巡山，打死送信小妖，奪得請帖——黑熊精致觀音院老和尚，
//! 自稱「侍生熊羆」，設佛衣會慶壽。行者變作老院主模樣，
//! 潛入黑風洞，假意探袈裟，被巡山小妖看破，再戰一場，
//! 鬥至紅日西沉，黑漢閃回洞中，緊閉石門。
//!
//! 唐僧聞悉袈裟確在黑風洞，命行者速取。行者念及菩薩禪院在此，
//! 容妖鄰住，遂往南海覲見觀音菩薩，責其袒護。菩薩不悅，
//! 反責行者：「既是熊精偷了你的袈裟，你怎來問我取討？
//! 都是你這個孽猴大膽，將寶貝賣弄……反來我處放刁。」
//!
//! 行者伏罪，菩薩乃言：「那怪物有許多神通，卻也不亞於你。
//! 也罷，我看唐僧面上，和你去走一遭。」行至黑風山，
//! 路遇凌虛子捧盤獻壽——乃蒼狼成精。行者一棒打死。
//!
//! 菩薩遂依行者「將計就計」之謀：菩薩化凌虛子，捧玻璃盤、
//! 兩粒仙丹，獻與黑熊精。行者化一粒略大仙丹，菩薩推與妖，
//! 妖一口吞之。行者潛入其腹，菩薩復以箍兒套其頭，黑熊精
//! 滿地亂滾，伏地皈依。菩薩摩頂受戒，收其做落伽山「守山大神」，
//! 行者遂奪回錦襕袈裟。
//!
//! 唐僧復得袈裟，师徒再啟行程。

use crate::world::{CharacterId, ItemId, TribulationId, WorldState};

/// 黑風山——黑熊精（熊羆怪）巢穴。
const BLACK_WIND_MOUNTAIN: &str = "黑風山";

/// 黑風洞——黑熊精居所。
const BLACK_WIND_CAVE: &str = "黑風洞";

/// 黑熊精——熊羆怪，黑風山怪，竊袈裟，後為觀音收伏作守山大神。
const BLACK_BEAR: &str = "黑熊精";

/// 白衣秀士——白花蛇精，被行者一棒打死。
const WHITE_SNAKE: &str = "白花蛇精";

/// 凌虛子——蒼狼成精，捧盤獻壽，被行者打死。
const LIN_XU_ZI: &str = "凌虛子";

/// 佛衣會——黑熊精為慶壽大開之宴。
const BUDDHA_ROBE_FEAST: &str = "佛衣會";

/// 箍兒——菩薩以金箍收伏黑熊精。
const GOLDEN_BAND: &str = "金箍";

/// 守山大神——黑熊精被收伏，守護落伽山。
const GUARDIAN_OF_THE_MOUNTAIN: &str = "守山大神";

/// 南海普陀山——觀音菩薩道場。
const GUANYIN_MOUNTAIN: &str = "普陀山";

/// 播放第十七回：黑風山奪回袈裟，收伏熊羆怪。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 黑風山、黑風洞——再度此地，此回收伏妖邪。
    for place in [BLACK_WIND_MOUNTAIN, BLACK_WIND_CAVE].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 行者打死白衣秀士（白花蛇精）——不教其走脫。
    next.knowledge.push("行者打死白花蛇精".to_string());

    // 行者再戰黑熊精，不分勝負。
    next.knowledge
        .push("行者與黑熊精大戰數十回合，不分勝負".to_string());

    // 行者變作老院主模樣潛入黑風洞——探袈裟，被巡山小妖看破。
    next.knowledge
        .push("行者變作老院主潛入黑風洞，探袈裟".to_string());

    // 凌虛子捧盤獻壽——蒼狼成精，被行者打死。
    next.knowledge.push("行者打死蒼狼凌虛子".to_string());

    // 菩薩依行者之謀，以仙丹誘黑熊精吞服，行者潛入其腹。
    next.knowledge
        .push("菩薩化凌虛子，以仙丹誘黑熊精吞服".to_string());

    // 菩薩以金箍套黑熊精之頭——縛其妖魔之性。
    next.knowledge.push("菩薩以金箍收伏黑熊精".to_string());

    // 黑熊精皈依——成為菩薩座下守山大神。
    next.knowledge.push(format!(
        "{}皈依，為{}守山大神",
        BLACK_BEAR, GUANYIN_MOUNTAIN
    ));

    // 袈裟奪回——唐僧重新持袈裟西行。
    next.knowledge
        .push("行者奪回錦襕袈裟，唐僧重新持袈裟西行".to_string());

    // 唐僧、行者、白龍馬——师徒再啟行程。
    let _tang = CharacterId::TANG_SANZANG;
    let _monkey = CharacterId::SUN_WUKONG;
    let _dragon = CharacterId::WHITE_DRAGON;

    // 劫難簿：失卻袈裟（第 11 難）已在前回記；此回收伏妖邪，
    // 仍屬同難之延續，不另行增加。
    let _karma11 = TribulationId::of(11);

    // 菩薩持袈裟寶——觀音菩薩道場中，袈裟之寶不滅。
    let _kasaya = ItemId::KASAYA;
}
