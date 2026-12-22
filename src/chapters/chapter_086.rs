//! 第八六回：木母助威征怪物　金公施法滅妖邪
//!
//! 唐僧被擄，行者、八戒、沙僧尋至隱霧山，正遇豹子精。妖精故技重施，
//! 拋出假人頭——實乃柳樹根所制——哄八戒、沙僧相信唐僧已死。行者火眼
//! 金睛，一棒擊破，原形畢露。妖精反手拋出真人頭，三人共哭。八戒掘坑
//! 葬頭，立塚設供。行者大怒，同八戒殺入洞府，妖精率群妖出戰；行者
//! 使分身法，霎時敗眾小妖，豹子精遁走，前門被堵。行者潛入地洞，
//! 變作螻蟻，見唐僧綁在後園大樹之下，性命無恙。妖精計吃唐僧之謀，
//! 行者使瞌睡蟲迷倒群妖，救出唐僧，又解救了被擄三日之樵子。
//! 樵子之母八十有三，倚門痛哭。師徒飽以野菜，辭別上山，投西而去。
use crate::world::{Character, WorldState};

use crate::TribulationId;

/// 隱霧山——豹子精巢穴所在。
const YNW_MOUNTAIN: &str = "隱霧山";

/// 折嶽連環洞——南山豹子精老巢。
const ZHEUE_CAVER: &str = "折嶽連環洞";

/// 南山豹子精——分瓣梅花計攝唐僧之妖。
const LEOPARD_DEMON: &str = "南山豹子精";

/// 後園大樹——唐僧被縛之處。
const BACKYARD_TREE: &str = "後園大樹";

/// 播放第八六回：木母助威征怪物，金公施法滅妖邪。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 隱霧山、折嶽連環洞。
    for place in [YNW_MOUNTAIN, ZHEUE_CAVER].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 假人頭——柳樹根所制；真人頭——妖精從剥皮亭取來。
    next.knowledge.push(format!(
        "{}拋假人頭，{}擊破，原形乃柳樹根；妖精復拋真人頭，三人共葬之",
        LEOPARD_DEMON, "心猿"
    ));

    // 豹子精率群妖出戰——行者使分身法，霎時敗眾小妖。
    next.knowledge.push(format!(
        "{}率眾出戰，{}使分身法，敗群妖；{}遁走，前門被堵",
        LEOPARD_DEMON, "金公", LEOPARD_DEMON
    ));

    // 行者潛入，救出唐僧、樵子——唐僧性命無恙。
    next.knowledge.push(format!(
        "{}潛入地洞，變作螻蟻，見唐僧綁於{}之下；使瞌睡蟲迷倒群妖，救出唐僧及樵子",
        "金公", BACKYARD_TREE
    ));

    // 樵子八十有三之母——母女團圓，野菜酬謝。
    next.knowledge
        .push("樵子之母八十有三，倚門痛哭；師徒飽以野菜而去".to_string());

    // 劫難簿——隱霧山遇魔（第七十一難）至此畫句。

    // 唐僧脫困，重歸三眾。
    let _tang = Character::tang_sanzang();
    let _ = _tang;
    next.tribulations.push(TribulationId::of(79));
}
