//! 第九六回：寇員外喜待高僧　唐長老不貪富貴
//!
//! 唐僧師徒西行半月，忽見一城垣。長老問地名，行者在街廊下遇見二
//! 老者，答曰：此銅臺府地靈縣，府後有寇員外家，門前懸「萬僧不阻」
//! 之牌。師徒至其門，員外寇洪，字大寬，虛度六十四歲，自四十歲起
//! 許齋萬僧，今已圓滿九千九百九十六員，止少四眾。天降唐僧師徒，
//! 正足萬僧之數，遂強留半月，辦圓滿道場。唐僧思歸，謂昔年聖君送
//! 出關時誤答三年可回，今已歷十四載，取經未卜，豈敢再違圣旨？
//! 員外之母遂生妒恨，陰教二子寇梁、寇棟告狀：唐僧点燈、八戒殺人、
//! 沙僧劫銀、行者打死員外。長老聞之惶懼，遂堅辭。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 銅臺府——天竺國之城。
const TONGTAI_PREFECTURE: &str = "銅臺府";

/// 地靈縣——銅臺府屬縣。
const DILING_COUNTY: &str = "地靈縣";

/// 寇員外家——門前懸「萬僧不阻」之牌，寇洪齋僧圓滿之所。
const BENEFACITOR_KOU_MANSION: &str = "寇員外家";

/// 寇洪——員外，字大寬，許齋萬僧圓滿，被強盜踢死，幽魂還陽。
const BENEFACITOR_KOU: &str = "寇洪";

/// 華光行院——唐僧師徒避雨之所，牌坊傾塌。
const HUAGUANG_COURT: &str = "華光行院";

/// 唐僧師徒離去——寇員外之母懷恨，遂教子告狀，此即第 79 難
/// 「銅臺府監禁」之起因。
const TANG_DEPARTS_FOR_KOU: &str = "唐僧師徒離去，寇員外之母懷恨教子告狀";

/// 播放第九六回：寇員外喜待高僧，唐長老不貪富貴。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    assert_eq!(_chapter, 96);

    // 銅臺府地靈縣——師徒至此，得遇寇員外。
    for place in [TONGTAI_PREFECTURE, DILING_COUNTY].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 寇員外齋僧圓滿——六十四歲，自四十歲起許齋萬僧，今已圓滿九千
    // 九百九十六員，唐僧師徒至，正足其數，遂強留半月，辦圓滿道場。
    next.knowledge.push(format!(
        "{}齋僧圓滿：許齋萬僧，已齋九千九百九十六員，唐僧師徒至，正足其數，遂強留半月，辦圓滿道場",
        BENEFACITOR_KOU
    ));

    // 唐僧辭行——唐僧思歸，謂聖君送行時誤答三年可回，今已歷十四載，
    // 取經未卜，豈敢再違？遂堅辭。
    next.knowledge.push(format!(
        "{}堅辭：昔年聖君送行誤答三年可回，今已歷十四載，取經未卜，豈敢再違？遂堅辭",
        CharacterId::TANG_SANZANG
    ));

    // 劫難簿「銅臺府監禁」（第 79 難）——此回起因，第 97 回明正。
    let _karma = TribulationId::of(79);
}
