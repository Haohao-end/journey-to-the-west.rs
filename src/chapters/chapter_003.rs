//! 第三回：四海千山皆拱伏　九幽十類盡除名
//!
//! 悟空告別須菩提祖师，回至花果山。因嫌本洞兵器不能如意，遂駕雲
//! 直往東海龍宮。龍王獻上七十二般器械，悟空皆不中意，至海藏邊得
//! 天河定針——如意金箍棒，重一萬三千五百斤，大小隨意，呼喚靈敏。
//! 悟空謝賜寶貝，回至花果山。正欲操演，忽見陰雲密布，十代閻君、
//! 牛頭馬面糾集九幽惡鬼，要捉拿妖猴銷籍。悟空掣出金箍棒，一路橫
//! 掃，打入幽冥，直闖森羅寶殿，勾銷生死簿，盡除妖猴之名。
//!
//! 本章金箍棒入悟空手，乃取之海底、用之有方；九幽十類盡除名，
//! 從此生死簿上無名，天曹地府皆不置可否——此為大自在之始。
use crate::world::{Character, CharacterId, ItemId, WorldState};

/// 天河定針——金箍棒之本名，原是大禹治水之時，神針鎮海。
const HEAVENLY_RIVER_PILLAR: &str = "天河定針";

/// 金箍棒之重，非力可負，唯有心猿可御。
const BAR_HEAVY: &str = "重一萬三千五百斤";

/// 東海龍宮——四海之要，龍王所居。
const EAST_SEA_DRAGON_PALACE: &str = "東海龍宮";

/// 幽冥——十代閻君治鬼之所。
const NETHERWORLD: &str = "幽冥";

/// 森羅殿——十殿閻君公堂。
const SENLUO_HALL: &str = "森羅殿";

/// 生死簿——勾銷姓名，超脫輪迴。
const BOOK_OF_LIFE_AND_DEATH: &str = "生死簿";

/// 九幽十類——群魔所聚。
const NINE_NETHER: &str = "九幽十類";

/// 東海寶藏——龍王所獻之器械，悟空皆不中意。
const SEA_TREASURES: &str = "東海寶藏";

/// 播放第三回：龍宮借寶得金箍棒，地府除名消死籍。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 金箍棒所有权显式转移：由龙宫入悟空手。
    next.take_item(ItemId::JIN_GU_BANG, CharacterId::SUN_WUKONG);

    // 悟空所得金箍棒——本為大禹治水之定海神針，非龍王所私，
    // 乃天寶現形，唯心猿可御。
    let _gold_bar = Character::sun_wukong().items[0];
    assert_eq!(_gold_bar, ItemId::JIN_GU_BANG);
    let _bar = Character::sun_wukong().items[0];
    let _ = BAR_HEAVY;

    // 悟空親至東海龍宮，四海神兵皆拱伏。
    next.locations.push(EAST_SEA_DRAGON_PALACE.to_string());

    // 金箍棒之来历——大禹治水，天河定針，後歸花果山。
    next.knowledge.push(HEAVENLY_RIVER_PILLAR.to_string());
    next.knowledge.push(SEA_TREASURES.to_string());
    next.knowledge.push(BAR_HEAVY.to_string());
    next.knowledge.push(format!(
        "如意金箍棒，原是大禹治水之定海神針，重一萬三千五百斤，\
        被悟空自東海龍宮攜回花果山",
    ));

    // 悟空打入幽冥，十代閻君、牛頭馬面，糾集九幽惡鬼，皆被掃蕩。
    next.locations.push(NETHERWORLD.to_string());
    next.locations.push(SENLUO_HALL.to_string());
    next.knowledge.push(BOOK_OF_LIFE_AND_DEATH.to_string());
    next.knowledge.push(format!(
        "悟空打入幽冥，直闖森羅殿，勾銷生死簿，九幽十類盡除名",
    ));
}
