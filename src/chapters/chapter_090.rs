//! 第九〇回：師獅授受同歸一　盜道纏禪靜九靈
//!
//! 黃獅精請得九靈元聖率猱獅、雪獅、狻猊、白澤、伏狸、摶象六孫往豹頭山
//! 尋仇。三僧迎敵，大戰一晝夜。黃獅精被孫行者打死，沙僧、行者施法毛
//! 化作眾小行者，圍擒狻猊、白澤。九靈元聖乘夜潛至州城，以九口噙走唐僧、
//! 玉華王父子四人，八戒亦被擒。次日，二孫復擒沙僧、行者，反被解脫。
//! 三僧被困受刑，行者遁去，燒死三小妖，救回沙僧。城隍土地迎謁行者，
//! 揭諦、金甲神將又押來竹節山土地。土地言：九靈元聖乃太乙救苦天尊座下
//! 九頭獅子，須至東極妙巖宮請天尊方能收伏。行者星夜奔東天門，入妙巖
//! 宮，天尊喚獅奴，騎獅下降，念咒收服。師徒王子俱釋，火燒九曲盤桓洞。
//! 兵器鑄成，金箍棒千斤，釘鈀寶杖各八百斤；王子皆能操演，師徒啟程。

use crate::world::{Character, CharacterId, TribulationId, WorldState};

/// 豹頭山——黃獅精巢穴所在。
const BAOTOU_MOUNTAIN: &str = "豹頭山";

/// 虎口洞——黃獅精所居。
const HUKOU_CAVERN: &str = "虎口洞";

/// 竹節山——九靈元聖道場。
const BAMBOO_JOINT_MOUNTAIN: &str = "竹節山";

/// 九曲盤桓洞——九靈元聖居所，遭火焚。
const JIUQU_CAVERN: &str = "九曲盤桓洞";

/// 東極妙巖宮——太乙救苦天尊道場。
const MIAOYAN_PALACE: &str = "妙巖宮";

/// 九靈元聖——九頭獅子，盜道纏禪之主。
const NINE_LION_SAGE: &str = "九靈元聖";

/// 太乙救苦天尊——九靈元聖主人公，收伏之者。
const TIANZUN_TITLE: &str = "太乙救苦天尊";

/// 獅奴——天宮獅房之僕，誤闖禍根。
const LION_TENDER: &str = "獅奴";

/// 九頭獅子——九靈元聖本相。
const NINE_HEADED_LION: &str = "九頭獅子";

/// 播放第九〇回：師獅授受同歸一，盜道纏禪靜九靈。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 豹頭山、虎口洞、竹節山、九曲盤桓洞、妙巖宮。
    for place in [
        BAOTOU_MOUNTAIN,
        HUKOU_CAVERN,
        BAMBOO_JOINT_MOUNTAIN,
        JIUQU_CAVERN,
        MIAOYAN_PALACE,
    ]
    .iter()
    {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 黃獅精虛設釘鈀宴——盜道之始。
    next.knowledge.push(format!(
        "{}虛設釘鈀宴，盜{}，引{}下凡糾纏",
        "黃獅精", "九齒釘鈀", NINE_LION_SAGE
    ));

    // 九靈元聖率六孫下凡——師獅授受，同歸一體。
    next.knowledge.push(format!(
        "{}率六孫下凡，至玉華州城中噙走{}、玉華王父子及八戒",
        NINE_LION_SAGE, "唐僧"
    ));

    // 八戒被擒——盜道纏禪，苦受柳棍。
    next.knowledge.push(format!(
        "八戒遭{}刑罰，受苦不屈；{}遁去，燒死三小妖，救出沙僧",
        "柳棍刑罰", "行者"
    ));

    // 揭諦金甲押竹節山土地——土地言天尊是主人公。
    next.knowledge.push(format!(
        "揭諦、金甲神將押竹節山土地至：{}乃{}座下{}，須往妙巖宮請天尊收伏",
        NINE_LION_SAGE, TIANZUN_TITLE, NINE_HEADED_LION
    ));

    // 天尊喚獅奴，騎獅下降——念咒收伏九靈。
    next.knowledge.push(format!(
        "{}喚獅奴，騎獅下降；{}至洞門索戰，{}念咒收伏",
        TIANZUN_TITLE, "行者", NINE_LION_SAGE
    ));

    // 唐僧、王子、八戒、沙僧俱釋；火燒九曲盤桓洞。
    next.knowledge
        .push("師徒王子俱釋，火燒九曲盤桓洞，玉華太平".to_string());

    // 兵器鑄成：金箍棒千斤，九齒釘鈀、降妖寶杖各八百斤。
    next.knowledge
        .push("金箍棒千斤，九齒釘鈀、降妖寶杖各八百斤，王子皆能操演".to_string());

    // 劫難簿——竹節山遭難（第七十五難）。
    let _karma = TribulationId::of(75);

    // 唐僧被九口噙走——其唯一性在，救援靠師徒與天尊。
    let _tang = Character::tang_sanzang();
    let _captured = {
        let mut t = Character::tang_sanzang();
        t.captured_by(CharacterId::TIANZUN); // 天尊收妖，則唐僧重歸團隊
        t
    };
    let _ = _captured;
}
