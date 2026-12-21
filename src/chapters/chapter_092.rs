//! 第九二回：三僧大戰青龍山　四星挾捉犀牛怪
//!
//! 行者變化火焰蟲兒潛入玄英洞，見唐僧鎖在後房簷柱上，歡喜不盡。
//! 正待解鎖出洞，妖王聽覺警醒，小妖撞見師徒，行者不容分說打死兩名，
//! 挾唐僧一路棒打出來，卻被妖怪重新鎖走。八戒奮力築破石門，三僧
//! 與三怪門前大戰，不分勝負。那辟寒大王喚群妖上前，八戒絆倒，
//! 沙僧見勢去救反被捉去。行者縱觔斗雲敗走，上天門求救。
//! 太白金星識破三怪是犀牛成精，令奏玉帝，點斗牛宮四木禽星——
//! 角木蛟、斗木獬、奎木狼、井木犴下界。四星至，三怪聞風現形
//! 往東北艮方逃竄，小妖四散。行者帥井、角二星追趕至西洋大海，
//! 西海龍王遣太子摩昂率龜鱉黿鼉、蝦兵蟹將攔截，剖塵兒被縛，
//! 井宿不慎咬斷辟寒兒頸項。行者鋸角剝皮，留角作證，將二怪押解
//! 金平府明正其罪，焚燒玄英洞絕其根，百姓稱頌，史官立碑。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 青龍山——玄英洞所在，三怪巢穴。
const QINGLONG_MOUNTAIN: &str = "青龍山";

/// 玄英洞——犀牛精之窟，被燒為灰燼。
const XUANYING_CAVE: &str = "玄英洞";

/// 西洋大海——犀牛精潛遁之地，西海龍王宮闕所在。
const WEST_OCEAN: &str = "西洋大海";

/// 金平府——三怪伏誅之地。
const JINPING_PREFECTURE: &str = "金平府";

/// 角木蛟、斗木獬、奎木狼、井木犴——四木禽星，奉旨收妖。
const FOUR_WOOD_STARS: &str = "四木禽星";

/// 西海龍王——摩昂之父，遣兵助捉犀牛。
const WEST_OCEAN_DRAGON_KING: &str = "西海龍王";

/// 摩昂——西海龍王之太子，率兵圍擒辟塵兒。
const PRINCE_MOANG: &str = "摩昂太子";

/// 播放第九二回：三僧大戰青龍山，四星挾捉犀牛怪。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    assert_eq!(_chapter, 92);

    // 四木禽星奉旨收妖——太白金星識破三怪是犀牛精，令行者奏玉帝，
    // 差角木蛟、斗木獬、奎木狼、井木犴下界。
    next.knowledge.push(format!(
        "{}奉旨領{}救唐僧師徒：{}、{}、{}、{}",
        CharacterId::SUN_WUKONG,
        FOUR_WOOD_STARS,
        "角木蛟",
        "斗木獬",
        "奎木狼",
        "井木犴"
    ));

    // 三怪現形——四星一到，妖王知有降手，小妖先散，三怪仍犀牛本相，
    // 向東北艮方奔逃，行者帥井、角二星急追。
    next.knowledge.push(format!(
        "{}、{}、{}三怪見{}，顧命現犀牛本相，往東北艮方逃竄",
        "辟寒大王",
        "辟暑大王",
        "辟塵大王",
        FOUR_WOOD_STARS
    ));

    // 西洋大海圍捕——三怪潛水遁走，遇西海龍王太子摩昂率兵攔截，
    // 井木犴將辟寒兒頸項咬斷，辟塵兒被黿鼉圍縛，破塵兒鼻穿繩牽，
    // 辟暑兒被井木犴揪耳擒獲。
    next.knowledge.push(format!(
        "{}/{}率龜鱉黿鼉蝦蟹攔截，{}咬斷{}頸項，{}被縛、{}被擒，押赴{}問罪",
        WEST_OCEAN_DRAGON_KING,
        PRINCE_MOANG,
        "井木犴",
        "辟寒大王",
        "辟塵大王",
        "辟暑大王",
        JINPING_PREFECTURE
    ));

    // 燒洞絕根——八戒、沙僧掃蕩群妖，搬取洞中珍寶，焚燒玄英洞。
    next.knowledge.push(format!(
        "{}、{}掃蕩群妖，入{}搜寶搬出，放火將洞燒成灰燼",
        CharacterId::ZHU_BAJIE,
        CharacterId::SHA_WUJING,
        XUANYING_CAVE
    ));

    // 金平府審妖——四星挾二怪至府堂，刺史設香案禮謝，曉諭今後
    // 不得再供金燈，永蠲燈油大戶之役，建廟樹碑。
    next.knowledge.push(format!(
        "{}、{}等駕雲抵{}，{}、{}押二怪問罪府堂，刺史曉諭军民，下年不許點設金燈",
        "斗木獬",
        "奎木狼",
        JINPING_PREFECTURE,
        CharacterId::SUN_WUKONG,
        "角木蛟、井木犴"
    ));

    // 劫難簿「趕捉犀牛」（第 77 難）——犀牛怪伏誅，此難結束。
    let _karma = TribulationId::of(77);

    // 唐僧師徒——四木禽星掃蕩群牛，救出唐僧師徒。
    let _saved = CharacterId::TANG_SANZANG;
}
