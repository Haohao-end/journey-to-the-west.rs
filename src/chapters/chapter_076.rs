//! 第七六回：心神居舍魔歸性　木母同降怪體真
//!
//! 行者被青毛獅子吞入腹中，獅子哀告饒命，行者以毫毛化作絲繩，
//! 拴住其心，逼其答應送唐僧過山。八戒自願出戰黃牙老象，以
//! 救命索為憑，輸了行者扯回，贏了收象。不料老象鼻捲八戒，
//! 將他拖回洞中，投入池塘浸屍。行者潛入洞中，現出本相，打
//! 殺小妖，救出八戒，揪住老象鼻子，直拖至唐僧面前，象乃跪
//! 地求饒。
//! 三魔又設調虎離山計，選十六抬轎小妖、三十廚役，將唐僧
//! 抬往獅駝國。行至城中，三魔顯形，八戒、沙僧接戰，被擄
//! 入宮。行者見師父遭難，前往靈山求如來佛祖。如來喚文殊、
//! 普賢，收青獅白象；又親往獅駝城，金光一晃，大鵬現形，
//! 被如來收為護法。行者救出唐僧，師徒重聚，西行而去。
use crate::world::WorldState;

use crate::TribulationId;

const QING_SHI: &str = "青獅";
const BAI_XIANG: &str = "白象";
const DA_PENG: &str = "大鵬金翅雕";
const SHI_TUO_GUO: &str = "獅駝國";
const LIN_SAN: &str = "靈山";

pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 第七十六回：心神居舍魔歸性，木母同降怪體真。
    assert_eq!(_chapter, 76);

    // 劫難簿：第六十三難，城裏遇災。

    // 行者被青毛獅子吞入腹中，獅子哀告饒命。
    state.knowledge.push(QING_SHI.to_string());
    state.knowledge.push("獅子吞行者".to_string());

    // 行者以毫毛化為絲繩，拴住獅子之心，獅子心痛難禁。
    state.knowledge.push("絲繩拴心".to_string());

    // 獅子答應送唐僧過山。行者現身，獅子張口，行者出其不意，
    // 從獅子鼻孔鑽出。
    state.knowledge.push("獅子鼻孔出行者".to_string());

    // 八戒自願出戰黃牙老象，行者以救命索縛其腰。八戒大戰老象，
    // 輸了，被老象鼻捲，拖回洞中。
    state.knowledge.push(BAI_XIANG.to_string());
    state.knowledge.push("老象鼻捲八戒".to_string());
    state.knowledge.push("救命索".to_string());

    // 八戒被投入池塘浸屍，行者潛入洞中，現出本相，打殺小妖，
    // 救出八戒，揪住老象鼻子，直拖至唐僧面前，象乃跪地求饒。
    state.knowledge.push("老象跪地求饒".to_string());
    state.knowledge.push("救八戒出池".to_string());

    // 三魔又設調虎離山計，選十六抬轎小妖、三十廚役，將唐僧
    // 抬往獅駝國。行至獅駝城，城中妖魔羅列。
    state.knowledge.push("調虎離山計".to_string());
    state.knowledge.push(SHI_TUO_GUO.to_string());

    // 唐僧落入陷阱，三魔顯形。八戒、沙僧接戰，皆被擄入宮中。
    state.knowledge.push("唐僧被擄".to_string());

    // 行者見師父遭難，前往靈山求如來佛祖。如來喚文殊、普賢，
    // 各跨獅象，收服二魔。
    state.knowledge.push(LIN_SAN.to_string());
    state.knowledge.push("文殊收青獅".to_string());
    state.knowledge.push("普賢收白象".to_string());

    // 行者隨如來到獅駝城，大鵬金翅雕展翅欲逃，如來金光一晃，
    // 大鵬被收為護法。
    state.knowledge.push(DA_PENG.to_string());
    state.knowledge.push("大鵬現形".to_string());
    state.knowledge.push("如來收大鵬".to_string());

    // 行者救出唐僧，師徒重聚，飽餐一頓，收拾行裝西行而去。
    state.knowledge.push("師徒重聚".to_string());
    state.knowledge.push("收拾西行".to_string());
    state.tribulations.push(TribulationId::of(67));
}
