//! 第七八回：比丘憐子遣陰神　金殿識魔談道德
//!
//! 唐僧師徒至比丘國，改稱小子城。滿城人家門首皆設鵝籠，籠中
//! 皆小孩子，大者不滿七歲，小者只有五歲。唐僧問驛丞，驛丞
//! 懼，低言：國中無道，國丈以一千一百一十一箇小兒心肝煎湯
//! 作引，指望千年不老。行者施法，遣城隍土地社令真官等眾神，
//! 當夜陰風滾滾，將滿城鵝籠小兒盡數攝出城外山凹樹林深處藏
//! 匿，以果子食之，不敢驚啼。次日唐僧上朝，國王老弱無能，
//! 國丈自稱道人，滿殿皆呼「惟道獨稱尊」。行者識其妖邪，暫
//! 隱金鑾殿上。適有五城兵馬官奏言冷風刮去小兒，國王悵然。
//! 國丈轉云：天送長生，別有藥引，乃是唐僧心肝，服之可延萬
//! 年之壽。昏君信之，傳旨圍館驛，請唐僧取心。行者變作唐僧
//! 模樣，同往金殿，解衣剖腹，現出百種不善之心，獨無黑心，
//! 識破國丈是妖精。國丈化為寒光遁去。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

const BI_CHU_GUO: &str = "比丘國";
const XIAO_ZI_CHENG: &str = "小子城";
const JIN_TING_GUAN_YI: &str = "金亭館驛";

pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 第七十八回：比丘憐子遣陰神，金殿識魔談道德。
    assert_eq!(_chapter, 78);

    // 劫難簿：第六十五難，比丘救子。

    // 唐僧師徒至比丘國，改稱小子城。滿城門首皆設鵝籠，籠中
    // 皆小孩子，大者不滿七歲，小者只有五歲。
    state.knowledge.push(BI_CHU_GUO.to_string());
    state.knowledge.push(XIAO_ZI_CHENG.to_string());
    state.knowledge.push("鵝籠".to_string());
    state.knowledge.push("千餘小兒".to_string());
    state.knowledge.push("鵝籠藏兒".to_string());

    // 唐僧問驛丞，驛丞懼，低言國中無道，國丈以一千一百一十一
    // 箇小兒心肝煎湯作引，指望千年不老。
    state.knowledge.push("國王無道".to_string());
    state.knowledge.push("小兒心肝".to_string());
    state.knowledge.push("千年不老".to_string());

    // 行者施法，遣城隍土地社令真官等眾神，當夜陰風滾滾，將
    // 滿城鵝籠小兒盡數攝出城外山凹樹林深處藏匿，以果子食之，
    // 不敢驚啼。
    state.knowledge.push("陰神遣使".to_string());
    state.knowledge.push("攝兒出城".to_string());
    state.knowledge.push("山凹藏兒".to_string());
    state.knowledge.push("果子供食".to_string());

    // 次日唐僧上朝，國王老弱無能，國丈自稱道人，滿殿皆呼
    // 「惟道獨稱尊」。行者識其妖邪，暫隱金鑾殿上。
    state.knowledge.push("惟道獨稱尊".to_string());
    state.knowledge.push("金亭館驛".to_string());
    state.knowledge.push("識破國丈".to_string());
    state.knowledge.push("金鑾殿".to_string());

    // 五城兵馬官奏言冷風刮去小兒，國王悵然。國丈轉云：天送
    // 長生，別有藥引，乃是唐僧心肝，服之可延萬年之壽。
    state.knowledge.push("天送長生".to_string());
    state.knowledge.push("唐僧心肝".to_string());
    state.knowledge.push("萬年之壽".to_string());

    // 昏君信之，傳旨圍館驛，請唐僧取心。行者變作唐僧模樣，
    // 同往金殿，解衣剖腹，現出百種不善之心，獨無黑心，識破
    // 國丈是妖精。
    state.knowledge.push("變作唐僧".to_string());
    state.knowledge.push("剖腹驗心".to_string());
    state.knowledge.push("黑心".to_string());
    state.knowledge.push("百種不善之心".to_string());

    // 國丈化為寒光遁去。
    state.knowledge.push("國丈遁走".to_string());
    state.knowledge.push(CharacterId::RULAI.to_string());
    state.tribulations.push(TribulationId::of(69));
}
