//! 第六二回：滌垢洗心惟掃塔　縛魔歸主乃修身
//!
//! 唐僧師徒至祭賽國，金光寺僧披枷戴鎖，誣稱盜塔寶。三藏掃塔，行者
//! 同往。塔頂二怪賭酒，行者擒之，得悉萬聖龍王奪舍利、九頭駙馬偷九葉
//! 靈芝之事。行者偕八戒上朝，國王大喜。二人擒龍王公主拷打之際，
//! 九頭蟲現形擄走八戒。行者變蟹潛入龍宮，偷出八戒釘鈀。二郎顯聖
//! 率梅山六兄弟助戰，打死老龍，九頭蟲被細犬咬頭敗走北海。行者變作
//! 九頭蟲模樣，騙取佛寶舍利與九葉靈芝。金光寺寶塔重光，賜名伏龍寺。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 祭賽國——西邦上邦，曾有四夷朝貢。
const JISAI_STATE: &str = "祭賽國";

/// 金光寺——敕建護國金光寺，塔寶被污，僧眾負冤。
const GOLDEN_LIGHT_TEMPLE: &str = "金光寺";

/// 伏龍寺——塔寶重光，金光寺易名。
const FULONG_TEMPLE: &str = "伏龍寺";

/// 九頭蟲——九頭駙馬，萬聖龍王之婿，掠國偷寶之妖。
const NINE_HEADED_DEMON: &str = "九頭蟲";

/// 奔波兒灞——魚怪，巡塔小妖。
const BENBO_BAHA: &str = "奔波兒灞";

/// 灞波兒奔——黑魚精，巡塔小妖。
const BAPOLBEN: &str = "灞波兒奔";

/// 舍利佛寶——金光寺塔頂舍利，被萬聖龍王奪去。
const SHARIRA宝: &str = "舍利佛寶";

/// 九葉靈芝草——王母娘娘宮前靈芝，溫養舍利使其生光。
const JIUYE_LINGZHI: &str = "九葉靈芝";

/// 播放第六二回：滌垢洗心惟掃塔，縛魔歸主乃修身。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 祭賽國——三藏掃塔，遇負冤僧眾。
    for place in [JISAI_STATE, GOLDEN_LIGHT_TEMPLE, FULONG_TEMPLE].iter() {
        if !state.locations.iter().any(|l| l.contains(place)) {
            state.locations.push(place.to_string());
        }
    }

    // 掃塔捉妖——塔頂賭酒二怪，被行者擒獲。
    state
        .knowledge
        .push("唐僧掃塔，行者擒塔頂賭酒二怪奔波兒灞、灞波兒奔".to_string());

    // 金光寺負冤——僧眾披枷戴鎖，誣陷盜塔寶。
    state
        .knowledge
        .push("金光寺僧披枷戴鎖，誣稱盜塔寶而負冤".to_string());

    // 塔寶被污——血雨污塔，舍利佛寶被萬聖龍王奪去。
    state
        .knowledge
        .push("金光寺塔寶被污，舍利佛寶為萬聖龍王所奪".to_string());

    // 九葉靈芝——龍女偷取溫養舍利，塔寶生光之源。
    state
        .knowledge
        .push("九葉靈芝草溫養舍利佛寶，金光塔頂重放光彩".to_string());

    // 九頭蟲被縛——二郎顯聖助戰，細犬咬其頭，九頭蟲敗走北海；
    // 佛寶、靈芝由行者詐取而復歸塔中。
    state
        .knowledge
        .push("九頭蟲為二郎神所敗，舍利佛寶與九葉靈芝復歸塔中".to_string());

    // 劫難簿——賽城掃塔（第 50 難）。

    // 角色——行者擒妖、八戒助戰、二郎顯聖援手。
    let _wukong = CharacterId::SUN_WUKONG;
    let _bajie = CharacterId::ZHU_BAJIE;
    let _nine = NINE_HEADED_DEMON;
    state.tribulations.push(TribulationId::of(49));
}
