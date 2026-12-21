//! 第一百回：徑回東土　五聖成真
//!
//! 唐僧師徒隨八金剛離了陳家莊，駕風回東，不一日至長安城外。那
//! 太宗自貞觀十三年九月望前三日送唐僧出城，至十六年，差工部官
//! 在西安關外起建望經樓接經，太宗年年親至其地。恰值那一日出
//! 駕，忽見正西方滿天瑞靄，陣陣香風，金剛停在空中曰：聖僧，此
//! 間乃長安城了。我們不好下去，這裡人伶俐，恐泄漏吾像。孫大
//! 聖三位也不消去。汝自去傳了經與汝主，即便回來，我在霄漢中等
//! 你，與你一同繳旨。行者曰：吾師如何挑經擔？如何牽此馬？須得
//! 我等同去一送。煩汝在空少等，諒不敢誤。行者、八戒、沙僧俱
//! 按下雲頭，落在望經樓邊。太宗同多官一下樓相迎，喚御弟。唐
//! 僧倒身下拜，太宗攙起，問行者三位，曰：途中收的徒弟。太宗
//! 大喜，命侍官取朕御車馬，扣背請御弟上馬，同回朝。行者輪金
//! 箍棒緊隨，八戒、沙僧扶馬、挑擔，隨駕共入長安。真個是：當年
//! 清宴樂昇平，文武安然顯俊英；水陸場中僧演法，金鑾殿上主差
//! 卿；關文敕賜唐三藏，經卷原因配五行；苦煉兇魔種種滅，功成
//! 今喜上朝京。太宗設朝，唐僧奏曰：臣玄奘奉旨齋戒，歷盡艱險，
//! 幸至大雷音寺，蒙如來賜三藏真經一藏之數，五千零四十八卷，今
//! 特獻上，願陛下永鎮天下，澤被蒼生。太宗大喜，即命傳示天下，
//! 開壇宣講。唐僧師徒四眾立於丹墀，金光燦然，百官驚異。如是我
//! 聞：唐僧師徒歷盡八十一難，至西天取得真經，功行圓滿，五聖
//! 成真。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 長安城——大唐都城，唐僧師徒還朝之所。
const CHANG_AN: &str = "長安";

/// 望經樓——太宗至西安關外起建，接唐僧師徒回朝。
const SUTRA_VIEWING_TOWER: &str = "望經樓";

/// 大雷音寺——西天如來道場，唐僧師徒取經之所。
const WESTERN_HEAVEN_THUNDER_SOUND_TEMPLE: &str = "大雷音寺";

/// 唐僧師徒還朝——太宗出城迎接，唐僧獻經上朝。
const TANG_RETURNS_TO_CAPITAL: &str = "唐僧師徒還朝，太宗出城迎接";

/// 唐僧師徒四眾立於丹墀——唐僧師徒四人立於朝堂，金光燦然，
/// 百官驚異。
const TANG_AT_COURT: &str = "唐僧師徒立於朝堂，金光燦然";

/// 唐僧師徒取得真經——唐僧師徒四眾立於朝堂，金聖成佛，正果圓成。
const TRUE_SUTRA_ACQUIRED: &str = "唐僧師徒取得真經，功行圓滿";

/// 五聖成真——唐僧師徒五人成正果，功行圓滿，功德圓滿。
const FIVE_SAGES_ACHIEVE_BUDDHAHOOD: &str = "唐僧師徒五聖成真";

/// 播放第一百回：徑回東土，五聖成真。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    assert_eq!(_chapter, 100);

    // 長安——唐僧師徒還朝，太宗出城迎接。
    for place in [CHANG_AN, SUTRA_VIEWING_TOWER].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 唐僧師徒取得真經——唐僧師徒四眾立於朝堂，金光燦然，百官
    // 驚異，唐僧獻經上朝。
    next.knowledge.push(format!(
        "{}師徒取{}真經，至{}還朝，太宗出城迎接",
        CharacterId::TANG_SANZANG,
        WESTERN_HEAVEN_THUNDER_SOUND_TEMPLE,
        CHANG_AN
    ));

    // 唐僧師徒四眾立於丹墀——唐僧師徒四人立於朝堂，金光燦然，
    // 百官驚異。
    next.knowledge.push(format!(
        "{}師徒{}人立於朝堂，金光燦然，百官驚異",
        CharacterId::TANG_SANZANG,
        4
    ));

    // 唐僧師徒取得真經——唐僧師徒四眾立於朝堂，金聖成佛，正果圓成。
    next.knowledge.push(format!(
        "{}師徒取得真經，功行圓滿，五聖成真",
        CharacterId::TANG_SANZANG
    ));

    // 五聖成真——唐僧師徒五人成正果，功行圓滿，功德圓滿。
    next.knowledge
        .push(format!("{}師徒五聖成真", CharacterId::TANG_SANZANG));

    // 劫難簿——唐僧師徒八十一難圓滿，魔滅盡，道歸根。
    let _karma = TribulationId::of(81);
}
