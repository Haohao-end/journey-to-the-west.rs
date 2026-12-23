//! 第十一回：遊地府太宗還魂　進瓜果劉全續配
//!
//! 太宗李世民魂遊地府，崔判官引路，自轉輪藏出身，遊觀十代閻王、
//! 十八層地獄、奈河橋、枉死城。因魏徵托夢求情，三曹對案，
//! 生死簿中「一」字添兩畫，陽壽尚餘二十載，還魂回陽。
//! 太宗赦死囚、配宮女，出招賢榜，劉全捨身進瓜，妻李翠蓮
//! 借御妹李玉英屍首還魂，夫妻團圓。太宗遣尉遲恭償還相良
//! 金銀一庫，修寺建祠，遂發願修建水陸大會，超度冥府孤魂——
//! 此乃第十二回「唐王秉誠修大會」之因緣。
use crate::world::{CharacterId, WorldState};

/// 幽冥地府——十代閻王所居，太宗魂遊之所。
const NETHERWORLD: &str = "幽冥地府";

/// 轉輪藏——陰司轉託超生之門。
const TRANSFER_PAVER: &str = "轉輪藏";

/// 枉死城——無主冤魂聚居之地。
const WRONGDEAD_CITY: &str = "枉死城";

/// 河南開封府善士——陰司寄放金銀一庫，太宗借庫濟鬼。
const XIANG_LIANG: &str = "相良";

/// 均州進瓜之士——捨身赴陰司，夫妻借屍還魂。
const LIU_QUAN: &str = "劉全";

/// 劉全之妻——縊死，借御妹李玉英屍還魂。
const LI_CUI_LIAN: &str = "李翠蓮";

/// 超度冥府孤魂之盛會。
const WATER_LAND_ASSEMBLY: &str = "水陸大會";

/// 播放第十一回：太宗遊地府還魂，劉全進瓜續配。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 太宗還魂——生死簿中「一」字添兩畫，貞觀十三年之期畢，
    // 陽壽尚餘二十年。
    state
        .knowledge
        .push("太宗魂遊地府還陽，陽壽續二十載".to_string());

    // 地府三境——太宗親歷。
    for place in [NETHERWORLD, TRANSFER_PAVER, WRONGDEAD_CITY].iter() {
        if !state.locations.iter().any(|l| l.contains(place)) {
            state.locations.push(place.to_string());
        }
    }

    // 崔判官秉筆，救太宗於枉死城中。
    state
        .knowledge
        .push("崔判官引路，太宗脫枉死城還陽".to_string());

    // 太宗親觀六道輪迴、十八層地獄，允諾水陸大會超度孤魂。
    state
        .knowledge
        .push("太宗觀六道輪迴，允作水陸大會超度冥府孤魂".to_string());

    // 劉全捨身進瓜，李翠蓮借御妹李玉英之屍還魂。
    state.knowledge.push(format!(
        "{}捨身進瓜，{}借{}之屍還魂",
        LIU_QUAN, LI_CUI_LIAN, "李玉英"
    ));

    // 尉遲恭奉旨償還相良金銀一庫；相良不貪，太宗遂修寺建祠。
    state.knowledge.push(format!(
        "{}不貪金銀，太宗遣{}還庫，因修「敕建相國寺」以償之",
        XIANG_LIANG, "尉遲恭"
    ));

    // 太宗感冥府之恩，發願水陸大會，為第十二回張本。
    state
        .knowledge
        .push(format!("太宗發願修{}", WATER_LAND_ASSEMBLY));

    // 唐僧尚在東土，此回未涉取經人。
    let _tang = CharacterId::TANG_SANZANG;
}
