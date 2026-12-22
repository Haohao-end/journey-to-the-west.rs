//! 第七一回：行者假名降怪　觀音現像伏妖王
//!
//! 賽太歲佔麒麟山獬豸洞，擄朱紫國王后為妻。孫悟空變化入洞，
//! 先變蒼蠅窺探，又變侍婢春嬌，乘妖王酒酣之際，以毫毛化作
//! 虱蚤臭蟲蝕之，盜回紫金鈴。觀音現像，原來金毛犼乃其座騎，
//! 因牧童盹睡走下山來，與國王三世冤愆相償。行者尋得草龍，
//! 護送王后還朝，國王一見剌手，乃是棕衣所化，張紫陽真人
//! 解魘還原。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

const QILIN_MOUNTAIN: &str = "麒麟山";
const ZHAI_ZHI_CAVE: &str = "獬豸洞";
const ZIJIN_BELL: &str = "紫金鈴";
const HUI_HUANG_LAND: &str = "朱紫國";
const GOLDEN_HOOD: &str = "金毛犼";
const BROWN_ROBE: &str = "棕衣";
const CAO_LONG: &str = "草龍";

pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 第七十一回：行者假名降怪，觀音現像伏妖王。
    assert_eq!(_chapter, 71);

    // 劫難簿：第五十八難，降妖取后。

    // 麒麟山獬豸洞，賽太歲佔據，擄國王之后。
    next.locations.push(ZHAI_ZHI_CAVE.to_string());
    next.locations.push(QILIN_MOUNTAIN.to_string());
    next.knowledge.push("賽太歲".to_string());

    // 行者先變蒼蠅，潛入宮中窺探金圣宮娘娘。
    // 娘娘悲泣：前生燒了斷頭香，今世遭逢潑怪王。
    next.knowledge.push("斷頭香".to_string());

    // 行者假名：稱朱紫國差來的外公，哄得妖王鬆懈。
    // 變作宮女春嬌，伏侍妖王，乘酒酣以毫毛化作虱蚤臭蟲蝕之。
    next.knowledge.push("假名外公".to_string());

    // 妖王搜身上衣，剝至第三層，露出紫金鈴。
    // 假春嬌借捉虱之名，盜走真鈴，以毫毛化作假鈴還之。
    next.knowledge.push(ZIJIN_BELL.to_string());

    // 行者現身，掄棒打門，高叫："賽太歲，還我金聖娘娘來！"
    next.knowledge.push("還我金圣娘娘".to_string());

    // 妖王要取鈴放煙火燒猴；行者奪真鈴一搖，紅火青煙黃沙滾出。
    next.knowledge.push("煙火黃沙".to_string());

    // 賽太歲魄散魂飛，半空中觀音現身：孫悟空，我來也。
    // 楊枝甘露一拂，煙火俱無。
    next.knowledge.push("觀音現身".to_string());
    next.locations.push(CharacterId::RULAI.to_string());

    // 賽太歲本相：觀音座下金毛犼，因牧童盹睡，咬斷鐵索走下山來。
    // 三世前朱紫國王射傷孔雀，佛母吩咐拆鳳三年，今來消災。
    next.knowledge.push(GOLDEN_HOOD.to_string());
    next.knowledge.push("拆鳳三年".to_string());

    // 行者請打二十棒，觀音道：看在分上饒了罷。
    // 行者狡獪，菩薩喝道賊猴，行者方將鈴呈出。
    next.knowledge.push("還我鈴來".to_string());

    // 行者打進獬豸洞，剿除群妖，尋得軟草扎草龍，護送娘娘回朝。
    next.knowledge.push(CAO_LONG.to_string());

    // 國王接后，只叫手疼——沾身則疼，此棕衣毒也。
    next.knowledge.push(BROWN_ROBE.to_string());

    // 紫陽真人現身，一拂解魘，娘娘遍體如舊。
    next.knowledge.push("張紫陽真人".to_string());

    // 國王設宴酬謝四僧，唐僧辭行西去。
    next.knowledge.push(HUI_HUANG_LAND.to_string());
    next.locations.push("金鑾殿".to_string());
    next.knowledge.push("送王后回朝".to_string());
    next.tribulations.push(TribulationId::of(60));
}
