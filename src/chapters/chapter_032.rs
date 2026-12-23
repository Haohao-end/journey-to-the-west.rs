//! 第三二回：平頂山功曹傳信　蓮花洞木母逢災
//!
//! 師徒至平頂山，樵子傳言山中有金角、銀角二大王，隨身有五件寶貝。
//! 日值功曹現形報信，行者疑八戒巡山懈怠，變蟭蟟蟲暗隨監看。
//! 八戒偷懶被釘醒，回到謊稱石頭山、石頭洞。行者笑其編謊，
//! 八戒再探被金角、銀角小妖擒獲，擄入蓮花洞。
//! 本章對應劫難：第二十四難「平頂山逢魔」、第二十五難「蓮花洞高懸」。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 平頂山——金角、銀角大王所在，山徑六百里。
const PINGDING_MOUNTAIN: &str = "平頂山";

/// 蓮花洞——二魔巢穴。
const LOTUS_CAVE: &str = "蓮花洞";

/// 金角大王——太上老君看金爐童子，隨身紫金紅葫蘆。
const GOLDEN_HORN: &str = "金角大王";

/// 銀角大王——太上老君看銀爐童子，隨身羊脂玉淨瓶。
const SILVER_HORN: &str = "銀角大王";

/// 日值功曹——值日功曹變化樵夫，送報山中之險。
const RIZHI_GONGCAO: &str = "日值功曹";

/// 蟭蟟蟲——行者變化監視八戒之蟲。
const CICADA: &str = "蟭蟟蟲";

/// 啄木蟲——行者再變，啄醒貪睡的八戒。
const WOODPECKER: &str = "啄木蟲";

/// 石頭山——八戒編謊所答之山名。
const STONE_MOUNTAIN: &str = "石頭山";

/// 石頭洞——八戒編謊所答之洞名。
const STONE_CAVE: &str = "石頭洞";

/// 鐵葉門——八戒編謊所答之門名。
const IRON_DOOR: &str = "鐵葉門";

/// 精細鬼、伶俐蟲——二魔手下小妖。
const XIFENGUI: &str = "精細鬼";

/// 伶俐蟲——二魔手下小妖。
const LINGLICEHONG: &str = "伶俐蟲";

/// 巴山虎、倚海龍——二魔手下小妖，奉命請老奶奶。
const BASHANH: &str = "巴山虎";

/// 倚海龍——二魔手下小妖。
const YIHAILONG: &str = "倚海龍";

/// 八戒——唐僧弟子，木母。本章木母逢災。
const BAJIE: &str = "八戒";

/// 九尾狐狸——壓龍洞老奶奶，二魔之祖母。
const NINE_TAIL_FOX: &str = "九尾狐狸";

/// 壓龍洞——老奶奶居所。
const YALONG_CAVE: &str = "壓龍洞";

/// 七星寶劍——銀角大王兵器。
const SEVEN_STAR_SWORD: &str = "七星寶劍";

/// 芭蕉扇——老君扇火之寶扇。
const BANJIAO_FAN: &str = "芭蕉扇";

/// 幌金繩——老奶奶的勒袍寶帶，可縛神通。
const HUANGJIN_ROPE: &str = "幌金繩";

/// 播放第三二回：功曹傳信，木母（八戒）逢災。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 平頂山——樵子傳言：山中有金角、銀角二魔，畫影圖形捉唐僧。
    state
        .knowledge
        .push(format!("樵子告言{}有金角、銀角二魔", PINGDING_MOUNTAIN));

    // 日值功曹顯形——行者在雲端趕上責問，功曹囑其護持師父。
    state
        .knowledge
        .push(format!("{}現形報信，行者趕上叱退", RIZHI_GONGCAO));

    // 行者變蟭蟟蟲監視八戒巡山。
    state
        .knowledge
        .push(format!("行者變{}，暗隨八戒監其巡山", CICADA));

    // 八戒偷懶——鑽草坡酣睡，被啄木蟲啄醒，又逢行者再啄。
    state
        .knowledge
        .push("八戒巡山偷懶酣睡，被啄木蟲啄醒".to_string());

    // 行者再變啄木蟲——八戒疑心四起，驚疑自亂。
    state
        .knowledge
        .push(format!("行者變{}，八戒驚疑自亂", WOODPECKER));

    // 八戒回謊——以石頭山、石頭洞、釘釘鐵葉門、入內三層搪塞。
    state.knowledge.push(format!(
        "八戒編謊：{}、{}、{}、入內三層",
        STONE_MOUNTAIN, STONE_CAVE, IRON_DOOR
    ));
    state
        .knowledge
        .push("八戒朝石頭唱喏，當做唐僧、沙僧、行者三人問答".to_string());

    // 行者揭穿——「門上釘子有多少，只說老豬心忙記不真」。
    state.knowledge.push(format!("行者揭穿{}編謊", BAJIE));

    // 八戒再探——被銀角小妖擒獲，擄入蓮花洞。
    state
        .knowledge
        .push("八戒巡山再遇群魔，被擄入蓮花洞".to_string());

    // 師徒路過。
    for place in [PINGDING_MOUNTAIN, LOTUS_CAVE].iter() {
        if !state.locations.iter().any(|l| l.contains(place)) {
            state.locations.push(place.to_string());
        }
    }

    // 劫難簿：平頂山逢魔（第 24 難）、蓮花洞高懸（第 25 難）。

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _tang = CharacterId::TANG_SANZANG;
    let _sha = CharacterId::SHA_WUJING;
    state.tribulations.push(TribulationId::of(25));
}
