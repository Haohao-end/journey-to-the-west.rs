//! 第三一回：豬八戒義激猴王　孫行者智降妖怪
//!
//! 唐僧在寶象國金鑾殿被黃袍怪變成了猛虎，沙僧被擒，白龍馬負傷。
//! 八戒被群猴擒獲，以「義激」之計求得悟空回山；行者智降黃袍怪，
//! 原來是奎木狼下界，玉帝命二十八宿收之。行者以紫金缽盂水退虎氣，
//! 救回唐僧，送百花羞公主還朝。
//! 本章對應劫難：第二十三難「金鑾殿變虎」至此完結。
use crate::world::sun_wukong;
use crate::world::{CharacterId, WorldState};
use crate::TribulationId;

/// 寶象國——百花羞公主故國，唐僧遇虎變之處。
const BOXIANG_GUO: &str = "寶象國";

/// 黃袍怪——奎木狼下界所變，攝唐僧、公主於波月洞。
const HUANG_PAOGUAI: &str = "黃袍怪";

/// 奎木狼——二十八宿之一，下界為黃袍怪。
const KUIMULANG: &str = "奎木狼";

/// 波月洞——黃袍怪巢穴。
const BOTE_DONG: &str = "波月洞";

/// 百花羞——寶象國三公主，黃袍怪之妻。
const BAOHUA_XIU: &str = "百花羞";

/// 猛虎——唐僧被妖術所變之形。
const TIGER_FORM: &str = "猛虎";

/// 紫金缽盂——裝退虎氣之水。
const GOLDEN_BOWL: &str = "紫金缽盂";

/// 二十八宿——天庭星官，收奎木狼回天。
const TWENTY_EIGHT_XIU: &str = "二十八宿";

/// 兜率宮——奎木狼貶謫立功之地。
const DOUSHUAI_MANSION: &str = "兜率宮";

/// 播放第三一回：八戒義激猴王，行者智降妖怪。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) -> Result<(), String> {
    // 唐僧在寶象國金鑾殿被黃袍怪變作猛虎——妖術魘住，口眼難開。
    state
        .knowledge
        .push("唐僧在寶象國金鑾殿被黃袍怪變作猛虎".to_string());

    // 八戒義激——行者聽黃袍怪辱罵，怒而決心除妖。
    state
        .knowledge
        .push("八戒義激猴王，行者誓報黃袍怪辱罵之仇".to_string());

    // 寶象國、波月洞皆已路過。
    for place in [BOXIANG_GUO, BOTE_DONG].iter() {
        if !state.locations.iter().any(|l| l.contains(place)) {
            state.locations.push(place.to_string());
        }
    }

    // 行者智賺內丹——變百花羞模樣，吸走黃袍怪舍利子玲瓏內丹。
    state.knowledge.push(format!(
        "行者變公主模樣，哄出黃袍怪寶貝，一口吞其舍利子內丹",
    ));

    // 奎木狼下界——玉帝查二十八宿，獨少奎宿，命收之上界，貶兜率宮。
    state.knowledge.push(format!(
        "{}下界十三年，玉帝命{}收之，貶往{}",
        KUIMULANG, TWENTY_EIGHT_XIU, DOUSHUAI_MANSION
    ));

    // 行者以紫金缽盂盛水噴虎，退妖術，唐僧復原。
    state
        .knowledge
        .push(format!("唐僧以{}水退虎氣，現本相", GOLDEN_BOWL));

    // 百花羞公主還朝——十三載婚姻成空，公主得歸父王。
    state
        .knowledge
        .push(format!("{}脫離妖怪，還朝見父王", BAOHUA_XIU));

    // 劫難簿：金鑾殿變虎（第 23 難）——唐僧脫虎形，師徒再行。

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _tang = CharacterId::TANG_SANZANG;
    let _sha = CharacterId::SHA_WUJING;

    // 行者歸隊——唐僧脫虎形，悟空返團，師徒重整。
    if !state.pilgrims.contains(&CharacterId::SUN_WUKONG) {
        state.pilgrims.push(CharacterId::SUN_WUKONG);
    }
    state
        .knowledge
        .push(format!("{}離隊復歸，師徒四人重整陣容", sun_wukong().name));

    state.tribulations.push(TribulationId::of(24));
    Ok(())
}
