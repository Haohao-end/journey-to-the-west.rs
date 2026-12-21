//! 第八九回：黃獅精虛設釘鈀宴　金木土計鬧豹頭山
//!
//! 豹頭山虎口洞黃獅精夜盜三寶，虛設釘鈀宴，遣二狼頭精往竹節山請祖翁
//! 九靈元聖。行者使定身法擒二狼，奪其銀兩請帖。八戒變化「刁鑽古怪」、
//! 行者變化「古怪刁鑽」、沙僧扮販豬羊客人，趕豬羊入洞探寶。洞中供釘
//! 鈀，金箍棒、降妖寶杖分靠東西山頭。三僧現形奪寶，黃獅精持四明鏟出
//! 戰，敗走東南，奔竹節山九曲盤桓洞，向其祖翁九靈元聖告憫。九靈元聖
//! 點猱獅、雪獅、狻猊、白澤、伏狸、摶象諸孫，擁眾來豹頭山。

use crate::world::{Character, TribulationId, WorldState};

/// 豹頭山——黃獅精巢穴所在。
const BAOTOU_MOUNTAIN: &str = "豹頭山";

/// 虎口洞——黃獅精所居，釘鈀宴之所。
const HUKOU_CAVERN: &str = "虎口洞";

/// 竹節山——九靈元聖道場，九曲盤桓洞所在。
const BAMBOO_JOINT_MOUNTAIN: &str = "竹節山";

/// 九曲盤桓洞——九靈元聖居所。
const JIUQU_CAVERN: &str = "九曲盤桓洞";

/// 黃獅精——盜寶設宴之主。
const YELLOW_LION_SPIRIT: &str = "黃獅精";

/// 九靈元聖——黃獅精祖翁。
const NINE_LION_SAGE: &str = "九靈元聖";

/// 四明鏟——黃獅精所用之兵。
const FOUR_BRIGHT_SABER: &str = "四明鏟";

/// 猱獅、雪獅、狻猊、白澤、伏狸、摶象——九靈元聖六孫。
const SIX_GRANDSONS: &str = "猱獅雪獅狻猊白澤伏狸摶象";

/// 播放第八九回：黃獅精虛設釘鈀宴，金木土計鬧豹頭山。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 豹頭山、虎口洞、竹節山、九曲盤桓洞。
    for place in [
        BAOTOU_MOUNTAIN,
        HUKOU_CAVERN,
        BAMBOO_JOINT_MOUNTAIN,
        JIUQU_CAVERN,
    ]
    .iter()
    {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 黃獅精虛設釘鈀宴，遣二狼頭精送帖。
    next.knowledge.push(format!(
        "{}虛設釘鈀宴，遣二狼頭精往竹節山請{}赴會",
        YELLOW_LION_SPIRIT, NINE_LION_SAGE
    ));

    // 行者定身二狼，奪銀奪帖。
    next.knowledge
        .push("行者使定身法擒二狼，奪其銀兩請帖".to_string());

    // 八戒、行者、沙僧潛入洞中，現形奪寶。
    next.knowledge.push(format!(
        "{}變刁鑽古怪、{}變古怪刁鑽、沙僧扮販豬羊客人，潛入{}；洞中釘鈀高供，金箍棒、降妖寶杖分靠兩山頭，三僧現形奪寶",
        "木母", "心猿", HUKOU_CAVERN
    ));

    // 黃獅精持四明鏟出戰，敗走竹節山。
    next.knowledge.push(format!(
        "{}持{}出戰，力不能敵，敗走東南，往竹節山{}向其祖翁{}告憫",
        YELLOW_LION_SPIRIT, FOUR_BRIGHT_SABER, JIUQU_CAVERN, NINE_LION_SAGE
    ));

    // 九靈元聖點猱獅等六孫，往豹頭山。
    next.knowledge.push(format!(
        "{}點{}諸孫，擁眾往豹頭山尋仇",
        NINE_LION_SAGE, SIX_GRANDSONS
    ));

    // 劫難簿——擬第七十三、七十四難（玉華州事件）。
    let _karma = TribulationId::of(73);
    let _karma2 = TribulationId::of(74);

    let _zhu = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _ = (_zhu, _sha);
}
