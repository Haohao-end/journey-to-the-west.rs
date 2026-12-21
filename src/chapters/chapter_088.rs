//! 第八八回：禪到玉華施法會　心猿木母授門人
//!
//! 師徒至玉華州，玉華王宗室之子三小王子好武，見行者、八戒、沙僧三人
//! 兵器顯聖，遙空舞弄，驚服之下願拜師。三王子焚香拜天地，行者傳以
//! 神力，使三人各舉得起師之兵器。次日，王子請造兵器，鐵匠依樣打造。
//! 金箍棒、九齒釘鈀、降妖寶杖，一放光芒，瑞氣沖天，妖氣潛至——豹頭山
//! 虎口洞黃獅精夜盜三寶，奔其祖翁九靈元聖處去也。

use crate::world::{Character, TribulationId, WorldState};

/// 玉華州——三王子受教之地。
const YUHUA_STATE: &str = "玉華州";

/// 豹頭山——黃獅精巢穴所在。
const BAOTOU_MOUNTAIN: &str = "豹頭山";

/// 虎口洞——黃獅精所居。
const HUKOU_CAVERN: &str = "虎口洞";

/// 暴紗亭——師徒演武授藝之處。
const BAO_SHA_PAVILION: &str = "暴紗亭";

/// 三小王子——好武求師，拜行者等為師。
const THREE_PRINCES: &str = "三小王子";

/// 九齒釘鈀——八戒之兵，曾受三王子观摩。
const PIG_FORK: &str = "九齒釘鈀";

/// 降妖寶杖——沙僧之兵。
const DEMON_CANE: &str = "降妖寶杖";

/// 播放第八八回：禪到玉華施法會，心猿木母授門人。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 玉華州。
    if !next.locations.iter().any(|l| l.contains(YUHUA_STATE)) {
        next.locations.push(YUHUA_STATE.to_string());
    }

    // 三小王子求師——焚香拜天地，受神力。
    next.knowledge.push(format!(
        "{}好武，見{}等兵器顯聖，願拜師；焚香拜天地，受神力",
        THREE_PRINCES, "心猿、木母、沙僧"
    ));

    // 行者傳神力——三王子各舉得起師之兵器。
    next.knowledge.push(format!(
        "行者傳以神力，大王子舉金箍棒，二王子掄九齒釘鈀，三王子舉降妖寶杖",
    ));

    // 鐵匠依樣打造兵器——霞光沖天，瑞氣罩地。
    next.knowledge.push(format!(
        "鐵匠依樣打造金箍棒、九齒釘鈀、降妖寶杖；一放光芒，瑞氣沖天",
    ));

    // 豹頭山黃獅精夜盜三寶——奔祖翁九靈元聖而去。
    next.knowledge.push(format!(
        "{}夜盜三寶，奔豹頭山{}而去，投其祖翁九靈元聖",
        "黃獅精", HUKOU_CAVERN
    ));

    // 劫難簿——黃獅精虛設釘鈀宴、金木土計鬧豹頭山（第七十三、七十四難）。
    let _karma = TribulationId::of(73);
    let _karma2 = TribulationId::of(74);

    // 唐僧、八戒、沙僧——皆在場。
    let _tang = Character::tang_sanzang();
    let _zhu = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _ = (_tang, _zhu, _sha);
}
