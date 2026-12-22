//! 第二五回：鎮元仙趕捉取經僧　孫行者大鬧五莊觀
//!
//! 唐僧師徒四眾至殿上，二童指其偷吃人參果；唐僧責令賠償。行者知事不
//! 可掩，實言兄弟三人各食一枚。二童愈加毀罵，行者惱極，分神遣真身出
//! 竄入靈根園，掣金箍棒將參天道地靈根大樹推倒；地上果無半枚，悉皆遇
//! 土而入。
//!
//! 次日鎮元大仙趕回，以「袖裏乾坤」將四僧一馬一行李盡籠入袖，縛唐僧
//! 於殿柱。行者請挨打，先領三十鞭；至晚大仙又命以油鍋下行者，行者
//! 變石獅子入鍋，大仙擊鍋漏破，知其難治，暫饒行者；解唐僧布漆，命
//! 下油鍋；行者再至，諷大仙「先扎我罷」，大仙大笑執之。
//!
//! 本章對應劫難簿「五莊觀中」（第 18 難）之餘波，及「難活人參」（第
//! 19 難）之開端——行者三日求方，活樹為約。
use crate::world::{Character, CharacterId, WorldState};

/// 鎮元大仙——地仙之祖，道號與世同君。
const ZHENYUAN_DAXIAN: &str = "鎮元大仙";

/// 袖裏乾坤——大仙一袖籠去四僧一馬一行李。
const SLEEVE_UNIVERSE: &str = "袖裏乾坤";

/// 金箍棒——行者推倒參天道地靈根之器。
const RUYI_BATON: &str = "如意金箍棒";

/// 參天道地靈根——五莊觀靈根園大樹，人參果所生。
const SPIRIT_GINSENG_TREE: &str = "參天道地靈根";

/// 七星鞭——龍皮所製，大仙拷打唐僧、行者之鞭。
const SEVEN_STAR_WHIP: &str = "七星鞭";

/// 活樹之約——行者三日期限，三日內求得活樹之法，大仙以兄弟子相
/// 敬；逾期念緊箍兒咒。
const TREE_LIFEBEAT_PACT: &str = "活樹之約";

/// 播放第二五回：鎮元仙趕捉取經僧，孫行者大鬧五莊觀。
pub fn run_chapter(
    _chapter: u32,
    _state: &WorldState,
    next: &mut WorldState,
) -> Result<(), String> {
    // 團隊完整性：收白龙马前，唐僧、悟空、八戒、沙僧已在團隊。
    for id in [
        CharacterId::TANG_SANZANG,
        CharacterId::SUN_WUKONG,
        CharacterId::ZHU_BAJIE,
        CharacterId::SHA_WUJING,
    ] {
        if !next.pilgrims.contains(&id) {
            return Err(format!(
                "第 25 回需要唐僧、悟空、八戒、沙僧已在团队；{} 尚未随队",
                Character::name_of(id)
            ));
        }
    }

    // 行者認罪——兄弟三人各食一枚人參果，實言不隱。
    next.knowledge.push(format!(
        "{}向唐僧實言：兄弟三人各食一枚{}，不求掩飾",
        Character::sun_wukong().name,
        "人參果"
    ));

    // 大仙袖裏乾坤——四僧一馬一行李盡籠入袖，縛唐僧殿柱。
    next.knowledge.push(format!(
        "{}使「袖裏乾坤」，將四僧一馬一行李盡籠入袖，縛唐僧於殿柱",
        ZHENYUAN_DAXIAN
    ));

    // 行者受鞭——先打三十，再打三十；行者變熟鐵腿免刑，鞭打反光亮。
    next.knowledge.push(format!(
        "{}受{}三十鞭而不疼，變熟鐵腿免刑",
        Character::sun_wukong().name,
        SEVEN_STAR_WHIP
    ));

    // 行者推倒靈根園大樹——金箍棒劈下，枒開葉落，根出枝傷。
    next.knowledge.push(format!(
        "{}使{}將{}推倒，地上果無半枚，悉皆遇土而入",
        Character::sun_wukong().name,
        RUYI_BATON,
        SPIRIT_GINSENG_TREE
    ));

    // 活樹之約——行者三日海上求方，救活大樹則拜兄弟子相敬，逾期念
    // 緊箍兒咒。
    next.knowledge.push(format!(
        "{}向大仙立下「活樹之約」：三日內求得醫樹之法，否則甘受{}念{}咒",
        Character::sun_wukong().name,
        "唐僧",
        "緊箍兒"
    ));

    // 油鍋脫身——行者變石獅子入鍋，大仙擊鍋，鍋漏破底，知其難治。
    next.knowledge.push(format!(
        "{}變石獅子臥油鍋中，{}擊鍋，鍋漏破底，大仙知其難治，暫饒行者",
        Character::sun_wukong().name,
        "鎮元大仙"
    ));

    // 劫難簿——「五莊觀中」（第 18 難）餘波；「難活人參」（第 19 難）
    // 由此而起。

    let _monkey = Character::sun_wukong();
    let _pig = Character::zhu_bajie();
    let _sha = Character::sha_wujing();

    // 收白龙马入團隊——白龍馬化為腳力，唐僧四眾一馬，師徒五人齊集。
    if next.pilgrims.contains(&CharacterId::WHITE_DRAGON) {
        return Err("白龙马已在团队，不可重复登记".to_string());
    }
    next.pilgrims.push(CharacterId::WHITE_DRAGON);
    next.knowledge.push(format!(
        "{}化為白龙馬，為西行腳力，師徒五人齊集",
        Character::white_dragon().name
    ));

    Ok(())
}
