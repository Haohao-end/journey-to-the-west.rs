//! 第四〇回：嬰兒戲化禪心亂　猿馬刀歸木母空
//!
//! 烏雞國王复活登位，感謝唐僧師徒，欲留行者作國師，行者堅辭。
//! 師徒又行，途遇六百里鑽頭號山，山神土地言枯松澗火雲洞有魔王
//! 聖嬰大王，乃牛魔王與羅剎女之子，名喚紅孩兒。紅孩兒聞唐僧肉
//! 延壽，變七歲兒童吊於松梢呼救。唐僧慈悲欲救，行者識破妖氣，
//! 將其摔死；妖魂不散，捲旋風攝唐僧而去。行者、八戒、沙僧尋
//! 不著師父，行者怒使三頭六臂法，打出一夥窮神，原來是十里一
//! 山神、十里一土地。紅孩兒使三昧真火，八戒被其擒去，裝入
//! 如意袋。行者被金剛琢打中，跌了一跤。
//! 本章對應劫難：第三十八難「魚籃現身」、第三十九難「山遇怪」、
//! 第四十難「普天神難伏」、第四十一難「問佛根源」。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 火雲洞——紅孩兒巢穴，枯松澗號山。
const FIRE_CAVE: &str = "火雲洞";

/// 紅孩兒——聖嬰大王，牛魔王與羅剎女之子，善使三昧真火。
const RED_BOY: &str = "紅孩兒";

/// 牛魔王——紅孩兒之父，行者五百年前結義大哥。
const BULL_DEMON_KING: &str = "牛魔王";

/// 羅剎女——紅孩兒之母。
const RAJAH_WOMAN: &str = "羅剎女";

/// 三昧真火——紅孩兒修煉之火，龍王私雨不能滅。
const SAMADHI_FIRE: &str = "三昧真火";

/// 如意袋——紅孩兒收納八戒之袋。
const RUYI_BAG: &str = "如意袋";

/// 金剛琢——太上老君護身法器，曾打中行者。
const DIAMOND_RING: &str = "金剛琢";

/// 七歲頑童——紅孩兒變化誘唐僧之形。
const SEVEN_YO: &str = "七歲頑童";

/// 枯松澗——紅孩兒所在之水澗。
const KUSONG_STREAM: &str = "枯松澗";

/// 六百里鑽頭號山——山神土地所居。
const ZUANTOU_MOUNTAIN: &str = "六百里鑽頭號山";

/// 窮神——行者打出的山神、土地之眾。
const POOR_DEITIES: &str = "窮神";

/// 假觀音——紅孩兒變化之形，後文將騙八戒。
const FALSE_GUANYIN: &str = "假觀音";

/// 觀音菩薩——南海普陀山菩薩，後文將收紅孩兒。
const GUANYIN_BODHISATTVA: &str = "觀音菩薩";

/// 播放第四〇回：嬰兒戲化禪心亂，猿馬刀歸木母空。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 行者堅辭國師——烏雞國王欲留行者作國師，行者堅辭西行。
    next.knowledge
        .push("烏雞國王欲留行者作國師，行者堅辭西行".to_string());

    // 師徒抵鑽頭號山——山神土地言火雲洞有聖嬰大王。
    next.knowledge
        .push("師徒抵六百里鑽頭號山，山神土地言紅孩兒之禍".to_string());

    // 紅孩兒戲化——變七歲頑童吊松梢呼救，唐僧慈悲欲救。
    next.knowledge
        .push("紅孩兒變七歲頑童吊松梢呼救，唐僧慈悲欲救".to_string());

    // 行者識破——行者看出妖氣，將紅孩兒摔死於路傍。
    next.knowledge
        .push("行者識破紅孩兒妖氣，將其摔死".to_string());

    // 妖魂不散——紅孩兒元神飛去，捲旋風攝唐僧入火雲洞。
    next.knowledge
        .push("紅孩兒元神不散，捲旋風攝唐僧入火雲洞".to_string());

    // 三昧真火——紅孩兒使三昧真火，八戒被擒入如意袋。
    next.knowledge
        .push("紅孩兒使三昧真火，八戒被擒裝入如意袋".to_string());

    // 行者中計——金剛琢打中行者，行者跌了一跤。
    next.knowledge
        .push("行者被金剛琢打中，跌了一跤".to_string());

    // 火雲洞路過。
    if !next.locations.iter().any(|l| l.contains(FIRE_CAVE)) {
        next.locations.push(FIRE_CAVE.to_string());
    }

    // 劫難簿：魚籃現身（第 38 難）、山遇怪（第 39 難）、
    // 普天神難伏（第 40 難）、問佛根源（第 41 難）。
    let _karma38 = TribulationId::of(38);
    let _karma39 = TribulationId::of(39);
    let _karma40 = TribulationId::of(40);
    let _karma41 = TribulationId::of(41);

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _sha = CharacterId::SHA_WUJING;
    let _tang = CharacterId::TANG_SANZANG;
}
