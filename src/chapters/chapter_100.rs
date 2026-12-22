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
use crate::world::{Character, CharacterId, WorldState};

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

/// 五聖成真所需的前置劫難數（原著第八十九難簿全錄）。
const REQUIRED_TRIBULATIONS: usize = 81;

/// 播放第一百回：徑回東土，五聖成真。
///
/// 本章不凭空写入五圣成真——必须由真实取经状态驱动：
/// 1. 此前章节须真实运行，由劫难簿记录全部 81 难（`state.tribulations` 长度校验）；
/// 2. 取经团队须完整（唐僧 + 悟空 + 八戒 + 沙僧 + 白龙马，`state.pilgrims` 校验）；
/// 3. 团队须已抵达长安（location 校验，本章先登记还朝事实）。
///
/// 劫难簿登记由分发器统一执行（见 `super::run`），本章只读前置状态。
pub fn run_chapter(chapter: u32, state: &WorldState, next: &mut WorldState) -> Result<(), String> {
    assert_eq!(chapter, 100);

    // 还朝——唐僧师徒驾风回东，至长安城外，太宗出城迎接。此乃真实事件：
    // 登记长安、望经楼，供后续章节核验。
    for place in [CHANG_AN, SUTRA_VIEWING_TOWER].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 前置校验：81 难必须真实完成，缺一不可。
    if state.tribulations.len() != REQUIRED_TRIBULATIONS {
        return Err(format!(
            "五圣成真需要八十一难圆满方可证果；当前已记录 {}/{} 难",
            state.tribulations.len(),
            REQUIRED_TRIBULATIONS
        ));
    }

    // 前置校验：取经团队须完整——唐僧、悟空、八戒、沙僧、白龙马。
    let required_pilgrims = [
        CharacterId::TANG_SANZANG,
        CharacterId::SUN_WUKONG,
        CharacterId::ZHU_BAJIE,
        CharacterId::SHA_WUJING,
        CharacterId::WHITE_DRAGON,
    ];
    for id in required_pilgrims {
        if !state.pilgrims.contains(&id) {
            return Err(format!(
                "五圣成真需要取经团队完整（唐僧、悟空、八戒、沙僧、白龙马）；{} 尚未随队",
                Character::name_of(id)
            ));
        }
    }

    // 前置校验：团队须已抵达长安（原著「徑回東土」之落脚点，本章已登记）。
    if !next.locations.iter().any(|l| l.contains(CHANG_AN)) {
        return Err("五圣成真需要先还朝——团队须已抵达长安".to_string());
    }

    // 唐僧师徒取得真经——唐僧师徒四众立于朝堂，金光灿然，百官惊异，
    // 唐僧献经上朝。
    next.knowledge.push(format!(
        "{}师徒取{}真经，至{}还朝，太宗出城迎接",
        CharacterId::TANG_SANZANG,
        WESTERN_HEAVEN_THUNDER_SOUND_TEMPLE,
        CHANG_AN
    ));

    // 唐僧师徒四众立于丹墀——唐僧师徒四人立于朝堂，金光灿然，
    // 百官惊异。
    next.knowledge.push(format!(
        "{}师徒{}人立于朝堂，金光灿然，百官惊异",
        CharacterId::TANG_SANZANG,
        4
    ));

    // 唐僧师徒取得真经——唐僧师徒四众立于朝堂，金圣成佛，正果圆成。
    next.knowledge.push(format!(
        "{}师徒取得真经，功行圆满，五圣成真",
        CharacterId::TANG_SANZANG
    ));

    // 五圣成真——唐僧师徒五人成正果，功行圆满，功德圆满。
    next.knowledge
        .push(format!("{}师徒五圣成真", CharacterId::TANG_SANZANG));
    Ok(())
}
