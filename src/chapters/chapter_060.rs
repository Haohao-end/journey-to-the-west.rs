//! 第六〇回：牛魔王罷戰赴華筵　孫行者二調芭蕉扇
//!
//! 火焰山土地言：真扇須尋大力王牛魔王。行者至積雷山摩雲洞，玉面公主
//! 先以財惑牛王招贅為夫，牛王卻與行者百十回合不分勝負，適有朋友相邀，
//! 中途辭去赴宴。行者變作清風隨行，至亂石山碧波潭，見牛王與老龍王眾
//! 精設宴。行者復變三十六斤螃蟹潛入，被擒假供，幸脫，遂盜辟水金睛獸，
//! 變作牛王模樣至芭蕉洞，賺得羅剎女吐露真扇法訣：左手大指捻第七縷紅
//! 絲，念「噓呵吸嘻吹呼」，扇便長一丈二尺。
use crate::world::sun_wukong;
use crate::world::{Character, CharacterId, WorldState};
use crate::TribulationId;

/// 積雷山摩雲洞——牛魔王棄羅剎所居，玉面公主招贅之處。
const JILEI_SHAN: &str = "積雷山";

/// 摩雲洞——牛魔王離羅剎另居之所。
const MOTAI_DONG: &str = "摩雲洞";

/// 玉面公主——積雷山萬年狐王遺女，百萬家私，招牛魔王入贅。
const YUMIAN_GONGZHU: &str = "玉面公主";

/// 亂石山碧波潭——蛟精龍王所居，牛王赴宴之處。
const LUANSHI_SHAN: &str = "亂石山";

/// 碧波潭——潭中玲瓏牌樓，龍宮設宴。
const BIBO_TAN: &str = "碧波潭";

/// 辟水金睛獸——牛王之座騎，行者偷之變作牛王模樣。
const BISHUI_JINJING_SHOU: &str = "辟水金睛獸";

/// 芭蕉洞——羅剎女居所，真扇法訣在此被騙出。
const BANJIAO_DONG: &str = "芭蕉洞";

/// 真扇法訣——捻第七縷紅絲，念「噓呵吸嘻吹呼」，扇長一丈二尺。
const REAL_FANGJUE: &str = "真扇法訣";

/// 螃蟹——行者變化潛入碧波潭的樣式。
const CRAB: &str = "螃蟹";

/// 二調芭蕉扇——借扇未果，反盜其法訣。
const SECOND_BORROW_SHAN: &str = "二調芭蕉扇";

/// 播放第六〇回：牛魔王赴宴，行者盜獸變身，賺得真扇法訣。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 積雷山摩雲洞——牛魔王撇下羅剎，往投玉面公主。公主有百萬家私，
    // 倒陪妝奩招贅。牛王棄舊戀新，羅剎聞訊憤恨交加。
    if !state.locations.iter().any(|l| l.contains(JILEI_SHAN)) {
        state.locations.push(JILEI_SHAN.to_string());
    }
    if !state.locations.iter().any(|l| l.contains(MOTAI_DONG)) {
        state.locations.push(MOTAI_DONG.to_string());
    }
    state
        .knowledge
        .push(format!("{}離{}住{}", "牛魔王", "羅剎女", MOTAI_DONG));
    state
        .knowledge
        .push(format!("{}百萬家私，招{}入贅", "玉面公主", "牛魔王"));

    // 行者鬥牛王——百十回合不分勝負；牛王假意赴友人之約，行者變清風
    // 尾隨，知其去向。
    state
        .knowledge
        .push("行者與牛王鬥經百十回合不分勝負".to_string());
    state.knowledge.push("牛王中途辭去赴宴".to_string());

    // 亂石山碧波潭——水底玲瓏牌樓，老龍王設宴，牛王與眾精觥籌交錯。
    if !state.locations.iter().any(|l| l.contains(LUANSHI_SHAN)) {
        state.locations.push(LUANSHI_SHAN.to_string());
    }
    if !state.locations.iter().any(|l| l.contains(BIBO_TAN)) {
        state.locations.push(BIBO_TAN.to_string());
    }
    state
        .knowledge
        .push(format!("{}與老龍王等設宴於{}", "牛魔王", BIBO_TAN));

    // 行者變蟹——三十六斤螃蟹潛入潭底，偽作蟹介士，假供脫險；
    // 盜走辟水金睛獸。
    state
        .knowledge
        .push(format!("{}變{}潛入碧波潭", "行者", CRAB));
    state
        .knowledge
        .push(format!("{}盜走{}", "行者", BISHUI_JINJING_SHOU));

    // 變牛王——以金睛獸騎至芭蕉洞，羅剎女肉眼不辨，接入洞中。
    state
        .knowledge
        .push(format!("{}變作{}至{}", "行者", "牛魔王", BANJIAO_DONG));
    state.knowledge.push(format!("{}認不出", "羅剎女"));

    // 真扇法訣——酒酣之際，羅剎女吐露：左手大指捻柄上第七縷紅絲，
    // 念「噓呵吸嘻吹呼」，扇即長一丈二尺；扇上有三十六縷紅絲。
    state
        .knowledge
        .push(format!("{}吐露{}", "羅剎女", REAL_FANGJUE));
    state
        .knowledge
        .push("第七縷紅絲捻動念咒扇長一丈二尺".to_string());

    // 行者現身——羅剎女知受欺騙，氣暈跌倒；牛王歸來不見金睛獸，
    // 方悟被盜，持雙劍趕來搶扇。
    state
        .knowledge
        .push("牛王發現金睛獸被盜，趕來搶扇".to_string());

    // 劫難簿：求取芭蕉扇。

    let _wukong = sun_wukong();
    let _bajie = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
    let _guanyin = CharacterId::GUANYIN;
    state.tribulations.push(TribulationId::of(48));
}
