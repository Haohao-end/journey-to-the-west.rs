//! 第八〇回：鎮海寺心猿知怪　黑松林三眾尋師
//!
//! 唐僧師徒至鎮海禪林寺，眾僧相接，僧房安歇。深夜唐僧起夜解
//! 手，不曾戴帽，覺風吹頭痛，連臥三日不起。行者問得寺中僧
//! 眾悲啼，方知山中妖精夜間出沒，吞食六個小僧，只露僧帽僧
//! 鞋。行者欲往拿妖，唐僧苦勸止之。行者夜半獨往，變小和尚
//! 敲磬念經，忽見一美貌女子登殿，行者隨其至後園，被絆倒，
//! 女怪掐其要害，行者現身一棍打死，正欲追擊，女怪脫下左足
//! 花鞋，變作假身舞劍，真身乘風攝唐僧而去，徑投陷空山無底
//! 洞。次日行者見師父不見，怒打八戒、沙僧，沙僧苦勸，三眾
//! 方尋師父，一路直至黑松林，遇山神土地，知唐僧已被攝去
//! 千里之外的陷空山無底洞。八戒先往山凹打聽，三眾分頭尋訪。

use crate::world::{Character, TribulationId, WorldState};

const ZHEN_HAI_SI: &str = "鎮海禪林寺";
const HEI_SONG_LIN: &str = "黑松林";
const XIAN_KONG_SHAN: &str = "陷空山";
const WU_DI_DONG: &str = "無底洞";

pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 第八十回：鎮海寺心猿知怪，黑松林三眾尋師。
    assert_eq!(_chapter, 80);

    // 劫難簿：第七十一難，隱霧山遇魔（第七十八難：虎豹妖魔，
    // 此處為第七十五難之變異）。
    let _karma = TribulationId::of(71);
    let _ = _karma;

    // 唐僧師徒至鎮海禪林寺，眾僧相接，僧房安歇。
    next.knowledge.push(ZHEN_HAI_SI.to_string());
    next.knowledge.push("鎮海禪林寺".to_string());
    next.knowledge.push("眾僧安歇".to_string());

    // 唐僧深夜起夜，不曾戴帽，風吹頭痛，連臥三日不起。
    next.knowledge.push("風吹頭痛".to_string());
    next.knowledge.push("唐僧臥病".to_string());
    next.knowledge.push("臥病三日".to_string());

    // 行者問得寺中僧眾悲啼，方知山中妖精夜間出沒，吞食六
    // 個小僧，只露僧帽僧鞋。
    next.knowledge.push("六小僧被害".to_string());
    next.knowledge.push("僧帽僧鞋".to_string());
    next.knowledge.push("山中妖精".to_string());

    // 行者夜半獨往，變小和尚敲磬念經，見一美貌女子登殿。
    next.knowledge.push("變小和尚".to_string());
    next.knowledge.push("美貌女子".to_string());
    next.knowledge.push("登殿".to_string());

    // 女子邀行者至後園，絆倒掐其要害，行者現身一棍打死。
    // 正欲追擊，女怪脫下左足花鞋，變作假身舞劍，真身乘風
    // 攝唐僧而去。
    next.knowledge.push("花鞋戲行者".to_string());
    next.knowledge.push("女怪假身".to_string());
    next.knowledge.push("攝唐僧而去".to_string());

    // 次日行者見師父不見，怒打八戒、沙僧，沙僧苦勸，三眾
    // 方尋師父，一路直至黑松林。
    next.knowledge.push("三眾尋師".to_string());
    next.knowledge.push(HEI_SONG_LIN.to_string());
    next.knowledge.push("黑松林".to_string());
    next.knowledge.push("山神土地".to_string());

    // 山神土地知唐僧已被攝去千里之外的陷空山無底洞。
    next.knowledge.push(XIAN_KONG_SHAN.to_string());
    next.knowledge.push(WU_DI_DONG.to_string());
    next.knowledge.push("陷空山".to_string());
    next.knowledge.push("無底洞".to_string());
    next.knowledge.push("千里之外".to_string());

    // 八戒先往山凹打聽，三眾分頭尋訪。
    next.knowledge.push("八戒打聽".to_string());
    next.knowledge.push("三眾分頭尋訪".to_string());

    // 鎮海寺心猿知怪，黑松林三眾尋師。
    Character::sun_wukong();
    Character::zhu_bajie();
    Character::tang_sanzang();
    Character::sha_wujing();
}
