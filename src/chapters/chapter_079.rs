//! 第七九回：尋洞擒妖逢老壽　當朝正主救嬰兒
//!
//! 國丈敗走，行者追至，國王哀求，行者許其擒妖。夜半行者、
//! 八戒變作侍臣模樣，潛入清華洞，奪取藥櫃，將白鹿、白面狐
//! 精擒獲。壽星趕至，認出白鹿乃自己腳力，鹿乃其仙童所騎，
//! 因與东华帝君賭棋未終，走失下山。壽星跨鹿牽妖而回。次日
//! 國王大開東閣，設宴酬謝壽星，唐僧師徒列坐。八戒饞嘴，
//! 見壽星袖中靈棗，貪食未得。國王吞棗病退，壽星留方而去。
//! 國王命設宴三個月，四眾辭行，國王送行。
use crate::world::sun_wukong;
use crate::world::{Character, WorldState};
use crate::TribulationId;

const HUANG_HUA_GUAN: &str = "黃花觀";
const QING_HUA_DONG: &str = "清華洞";
const TAI_JI_QIAN_KUN_JING: &str = "太極先天";
const SHOU_XING_JIA_MAO: &str = "壽星腳力";

pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 第七十九回：尋洞擒妖逢老壽，當朝正主救嬰兒。
    assert_eq!(_chapter, 79);

    // 劫難簿：第六十五難，比丘救子。

    // 國丈敗走，行者追至，國王哀求，行者許其擒妖。
    state.knowledge.push("國丈敗走".to_string());
    state.knowledge.push("行者追妖".to_string());

    // 夜半行者、八戒變作侍臣模樣，潛入清華洞，奪取藥櫃，
    // 將白鹿、白面狐精擒獲。
    state.knowledge.push(QING_HUA_DONG.to_string());
    state.knowledge.push("藥櫃".to_string());
    state.knowledge.push("白鹿".to_string());
    state.knowledge.push("白面狐精".to_string());
    state.knowledge.push("夜半潛入".to_string());

    // 壽星趕至，認出白鹿乃自己腳力，鹿乃其仙童所騎，因與
    // 东华帝君賭棋未終，走失下山。壽星跨鹿牽妖而回。
    state.knowledge.push("壽星".to_string());
    state.knowledge.push("东华帝君".to_string());
    state.knowledge.push("賭棋走失".to_string());
    state.knowledge.push("仙童所騎".to_string());

    // 次日國王大開東閣，設宴酬謝壽星，唐僧師徒列坐。
    state.knowledge.push("東閣設宴".to_string());
    state.knowledge.push("國國王宴客".to_string());
    state.knowledge.push("壽星首席".to_string());
    state.knowledge.push("唐僧次席".to_string());

    // 八戒饞嘴，見壽星袖中靈棗，貪食未得。國王吞棗病退，
    // 壽星留方而去。
    state.knowledge.push("靈棗".to_string());
    state.knowledge.push("壽星留方".to_string());
    state.knowledge.push("國王病退".to_string());

    // 國王命設宴三個月，四眾辭行，國王送行。
    state.knowledge.push("三個月宴".to_string());
    state.knowledge.push("四眾辭行".to_string());
    state.knowledge.push("國王送行".to_string());

    // 比丘憐子之仁。
    Character::tang_sanzang();

    // 行者追妖之勇。
    sun_wukong();

    // 國王禮賢下士。
    state.knowledge.push("國王拜師".to_string());
    state.tribulations.push(TribulationId::of(70));
}
