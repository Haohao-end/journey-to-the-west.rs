//! 第七四回：長庚傳報魔頭狠　行者施為變化能
//!
//! 唐僧師徒行至獅駝嶺，太白金星化身老者報信：山中有三個魔頭，
//! 一稱青毛獅子，一稱黃牙老象，一稱雲程萬里鵬，手下四萬八千
//! 妖兵。行者變小和尚試探，又變小妖聽取口風，得知獅子吞天兵、
//! 象捲人如捲草、鵬有陰陽二氣瓶之能。行者奪得小妖牌，冒充
//! 總巡風，唬得滿山小妖四散。

use crate::world::{TribulationId, WorldState};

const SHI_TUO_LING: &str = "獅駝嶺";
const SHI_TUO_DONG: &str = "獅駝洞";
const SHI_TUO_GUO: &str = "獅駝國";

pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 第七十四回：長庚傳報魔頭狠，行者施為變化能。
    assert_eq!(_chapter, 74);

    // 劫難簿：第六十一難，路阻獅駝。
    let _karma = TribulationId::of(61);
    let _ = _karma;

    // 唐僧師徒行至獅駝嶺，山高聳入雲，太白金星化身老者攔路報信。
    next.locations.push(SHI_TUO_LING.to_string());
    next.knowledge.push(SHI_TUO_LING.to_string());
    next.knowledge.push("太白金星".to_string());

    // 老者道此山名獅駝嶺，中間有座獅駝洞，洞中三個魔頭，
    // 手下小妖南嶺五千、北嶺五千，東西路口各一萬，共四萬八千。
    next.knowledge.push(SHI_TUO_DONG.to_string());
    next.knowledge.push("四萬八千小妖".to_string());
    next.knowledge.push("三個魔頭".to_string());

    // 八戒前去問信，嚇得蹲地出恭。行者笑他大話。
    next.knowledge.push("獅駝山".to_string());

    // 行者變小和尚、小妖，敲梆搖鈴，詐得小妖口風。
    next.knowledge.push("小鑽風".to_string());

    // 三魔本相：青毛獅子一口曾吞十萬天兵；黃牙老象一鼻捲人，
    // 鐵背銅身；雲程萬里鵬隨身有陰陽二氣瓶，裝人一時三刻化為漿水。
    next.knowledge.push("青毛獅子".to_string());
    next.knowledge.push("黃牙老象".to_string());
    next.knowledge.push("雲程萬里鵬".to_string());
    next.knowledge.push("陰陽二氣瓶".to_string());

    // 行者奪牌變做「總巡風」，將三魔本事聽得明白。
    next.knowledge.push("總巡風".to_string());
    next.knowledge.push("金牌威鎮諸魔".to_string());

    // 行者又使話術，唬得滿山小妖棄洞逃散。
    next.knowledge.push("小妖四散".to_string());

    // 唐僧師徒沿山邊潛行，不意被三個魔頭發現，一場大戰一觸即發。
    next.knowledge.push("魔頭出洞".to_string());
    next.locations.push(SHI_TUO_GUO.to_string());
}
