//! 第五三回：禪主吞餐懷鬼孕　黃婆運水解邪胎
//!
//! 師徒路飲子母河水，唐僧、八戒皆成胎氣，腹痛如絞。尋至解陽山破兒洞，
//! 如意真仙乃紅孩兒之叔、牛魔王之兄，因侄之怨，護泉不與，反與行者相爭。
//! 行者使調虎離山之計，沙僧乘機取水；如意真仙知大勢已去，自悻悻而退。
//! 黃婆運水解邪胎，禪主胎氣消散，师徒復行。

use crate::world::{Character, TribulationId, WorldState};

/// 子母河——西梁女國城外之河，飲其水則結胎氣。
const ZIMU_RIVER: &str = "子母河";

/// 照胎泉——迎陽驛外驗胎之水；女子二十歲以上方敢飲子母河水。
const ZHONGTAI_SPRING: &str = "照胎泉";

/// 解陽山破兒洞——落胎泉所在，今為如意真仙所居之聚仙庵。
const POLER_DONG: &str = "破兒洞";

/// 如意真仙——牛魔王之兄、紅孩兒之叔，護住落胎泉不與人。
const RUYI_ZHENXIAN: &str = "如意真仙";

/// 落胎泉——能解胎氣之水，需以瓦缽半盞，細細呷之。
const LUOTAI_SPRING: &str = "落胎泉";

/// 唐僧、八戒飲子母河水成胎——此難（第三十三難「吃水遭毒」
/// 之外，西梁女國另有一難）之起因。
const PREGNANT_TANG_BAJIE: &str = "唐僧八戒飲子母河水成胎";

/// 播放第五三回：行者請水，真仙挾仇，調虎離山得水，邪胎得解。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 子母河——師徒飲水成胎，腹中血團肉塊，骨突骨突亂動。
    if !next.locations.iter().any(|l| l.contains(ZIMU_RIVER)) {
        next.locations.push(ZIMU_RIVER.to_string());
    }
    next.knowledge.push(format!("{}飲水成胎", "唐僧"));
    next.knowledge.push(format!("{}飲水成胎", "八戒"));

    // 解陽山破兒洞——如意真仙護泉，因紅孩兒之怨，不肯與水。
    if !next.locations.iter().any(|l| l.contains(POLER_DONG)) {
        next.locations.push(POLER_DONG.to_string());
    }
    next.knowledge.push(format!("{}挾仇護泉", RUYI_ZHENXIAN));
    next.knowledge
        .push(format!("{}乃紅孩兒之叔", RUYI_ZHENXIAN));

    // 行者請水被拒——真仙要禮有獅吼之態，行者賠笑，反被如意鉤連挫。
    next.knowledge
        .push("行者求落胎泉之水，如意真仙不與".to_string());

    // 調虎離山——行者出言挑釁，真仙提鉤追至山坡；沙僧趁機闖庵，
    // 擊傷道人，取水而歸。
    next.knowledge
        .push("沙僧趁行者誘敵之時取走落胎泉水".to_string());
    next.knowledge
        .push("如意真仙見大勢已去，自悻悻而退".to_string());

    // 黃婆運水解邪胎——真水調和，半盞入喉，腹中絞痛隨止，血團化散；
    // 八戒歡呼「水來了」，師徒復行。
    next.knowledge.push("落胎泉水解胎氣成功".to_string());

    // 劫難簿：西梁女國留婚前之插曲。
    let _karma = TribulationId::of(42);

    // 唐僧、八戒已解邪胎，身體漸復。
    next.knowledge.push("唐僧八戒邪胎已解".to_string());
    let _tang = Character::tang_sanzang();
    let _bajie = Character::zhu_bajie();
    let _wukong = Character::sun_wukong();
    let _sha = Character::sha_wujing();
}
