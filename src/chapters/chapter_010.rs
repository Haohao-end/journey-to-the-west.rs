//! 第十回：老龍王拙計犯天條　魏丞相遺書託冥吏
//!
//! 長安城外涇河岸邊，漁翁張稍、樵夫李定，皆是隱世高人。二人飲罷
//! 酣畅，各攜一壺酒，順涇河岸邊徐步而回，各聯詩句，互相嘲謔。
//! 行至分路處，張稍道：「長安城西門街上，有賣卦先生袁守誠，日日
//! 袖傳一課，百下百著。今日買卦，教我東岸下網、西岸拋鉤，必滿載
//! 而歸。」
//!
//! 涇河水府有巡水夜叉，聽得此言，急轉水晶宮報與涇河龍王。龍王聞
//! 之大怒，變白衣秀士，至長安城西門大街，訪袁守誠卦舖。袁守誠乃
//! 當朝欽天監臺正袁天罡之叔父，神通廣大。龍王問以陰晴之事，守誠
//! 袖傳一課，斷：明日辰時布雲，午時下雨，未時雨足，得水三尺三寸
//! 零四十八點。
//!
//! 龍王笑而不信，與之打賭：明日果雨，送謝金五十兩；若不準，便
//! 打破其門面、扯碎招牌、驅逐出城。袁守誠坦然受賭。次日，龍王
//! 點札風伯、雷公，至九霄空上，挨到巳時方布雲，午時發雷，申時
//! 雨止，只得三尺零四十點——恰恰慢了半個時辰，少三寸八點。雨後
//! 龍王復至卦舖，捽碎招牌，拳毆袁守誠，反被識破真身。
//!
//! 袁守誠曰：「我救不得你，只指一條生路：明日午時三刻，你該赴
//! 人曹官魏徵處聽斬。要性命，須急急告當今唐太宗皇帝方好。」
//! 涇河龍王拜辭含淚而去，夜半變人相，至皇宮門首求見唐太宗，
//! 叩首哀告。太宗夢醒，念念不忘，設朝文武獨不見魏徵，遂以計留
//! 之，命魏徵在御前弈棋，不得出宮。
//!
//! 魏徵在府中試慧劍、運元神，未入朝，反奉玉帝金旨——午時三刻，
//! 夢斬涇河老龍。魏徵入朝，太宗令捲簾散朝，獨留魏徵弈棋。至午
//! 時三刻，魏徵盹睡，夢離陛下，乘瑞雲出神，至剮龍臺，斬涇河老
//! 龍之首。是夜，太宗復夢見涇河龍王提首級叩宮門：「你昨夜滿口
//! 許諾救我，怎天明時反宣人曹官來斬我？」太宗驚惶汗流。
//!
//! 觀音菩薩領佛旨，上東土尋取經人，住長安土地廟，夜聞鬼泣神號，
//! 特來喝退業龍，救脫皇帝。五日後，太宗病篤，魏徵遣使賫書赴
//! 冥府，託酆都掌案判官崔判官——乃太宗故交魏徵之先輩。太宗崩，
//! 三晝夜復還魂，歷六道輪迴，遊枉死城，賜錢賙鬼，得歸陽世。
use crate::world::WorldState;

/// 涇河龍王——八河都總管，司雨大龍神，因改時辰、克雨點犯天條。
const JING_HE_DRAGON: &str = "涇河龍王";

/// 張稍——漁翁，隱世高人。
const ZHANG_SHAO: &str = "張稍";

/// 李定——樵夫，隱世高人。
const LI_DING: &str = "李定";

/// 袁守誠——當朝欽天監臺正袁天罡之叔父，神通廣大。
const YUAN_SHOUCHENG: &str = "袁守誠";

/// 袁天罡——欽天監臺正。
const YUAN_TIANGANG: &str = "袁天罡";

/// 涇河岸邊——張稍、李定相別之處。
const JING_RIVER: &str = "涇河岸邊";

/// 賣卦先生——袁守誠，百下百著。
const FORTUNE_TELLER: &str = "賣卦先生";

/// 白銀五十兩——賭賽之注。
const BET_MONEY: u32 = 50;

/// 魏徵——人曹官，唐王駕下丞相。
const WEI_ZHENG: &str = "魏徵";

/// 唐太宗——大唐皇帝，曾許救涇河龍王。
const TANG_TAI_ZONG: &str = "唐太宗";

/// 觀音菩薩——領佛旨，上東土尋取經人。
const GUANYIN: &str = "觀音菩薩";

/// 酆都掌案判官——崔判官，魏徵之故交先輩。
const CUI_PAN_GUAN: &str = "崔判官";

/// 冥府——唐太宗死後所至之地。
const NETHERWORLD: &str = "冥府";

/// 六道輪迴——太宗魂遊之地。
const SIX_PATHS: &str = "六道輪迴";

/// 枉死城——太宗歷觀之地。
const WRONG_DEATH_CIVIL: &str = "枉死城";

/// 金箍棒——觀音菩薩所攜法器。
const RUYI_GOLDBAR: &str = "金箍棒";

/// 播放第十回：老龍王拙計犯天條，魏丞相遺書託冥吏。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 涇河岸邊——漁樵相別，張稍得賣卦之術。
    state.locations.push(JING_RIVER.to_string());
    state.knowledge.push(ZHANG_SHAO.to_string());
    state.knowledge.push(LI_DING.to_string());
    state.knowledge.push(format!(
        "漁翁{}、樵夫{}相別，{}道長安城西門街上賣卦先生袁守誠，袖傳一課，百下百著",
        ZHANG_SHAO, LI_DING, ZHANG_SHAO
    ));

    // 袁守誠——欽天監臺正袁天罡之叔父。
    state.knowledge.push(FORTUNE_TELLER.to_string());
    state.knowledge.push(YUAN_SHOUCHENG.to_string());
    state.knowledge.push(YUAN_TIANGANG.to_string());

    // 涇河龍王——八河都總管，因改時辰、克雨點犯天條。
    state.knowledge.push(JING_HE_DRAGON.to_string());
    state.knowledge.push(format!(
        "涇河龍王夜至皇宮門首求見{}，叩首哀告",
        TANG_TAI_ZONG
    ));
    state
        .knowledge
        .push("唐太宗夢醒念念不忘，設朝文武獨不見魏徵".to_string());
    state
        .knowledge
        .push(format!("太宗以計留{}，命其在御前弈棋，不得出宮", WEI_ZHENG));

    // 魏徵——人曹官，夢斬涇河老龍。
    state.knowledge.push(WEI_ZHENG.to_string());
    state
        .knowledge
        .push("魏徵奉玉帝金旨，午時三刻夢斬涇河老龍".to_string());

    // 觀音菩薩——領佛旨，上東土尋取經人。
    state.knowledge.push(GUANYIN.to_string());
    state
        .knowledge
        .push("觀音菩薩領佛旨，上東土尋取經人，夜聞鬼泣神號，特來喝退業龍".to_string());

    // 酆都判官崔判官——魏徵遺書所託。
    state.knowledge.push(CUI_PAN_GUAN.to_string());
    state
        .knowledge
        .push("魏徵遣使賫書赴冥府，託酆都掌案判官崔判官".to_string());

    // 唐太宗死而復生——歷六道輪迴、枉死城。
    state.knowledge.push(TANG_TAI_ZONG.to_string());
    state.knowledge.push(NETHERWORLD.to_string());
    state.knowledge.push(SIX_PATHS.to_string());
    state.knowledge.push(WRONG_DEATH_CIVIL.to_string());
    state
        .knowledge
        .push("唐太宗死而復生，歷六道輪迴、枉死城，賜錢賙鬼，得歸陽世".to_string());
}
