//! 第六五回：妖邪假設小雷音　四眾皆遭大厄難
//!
//! 唐僧不聽行者勸阻，錯認小雷音寺為真靈山，率眾入拜。黃眉老佛現出
//! 真身，以金鐃罩住行者，眾羅漢、揭諦圍擒三藏。二十八宿奉旨救場，
//! 亦被黃眉后天袋一袋收取。行者智脫，喚回諸神再戰，妖怪再次以袋
//! 收眾。行者遁入樓閣，盜回唐僧衣缽，天明諸神復圍，黃眉再撒後天袋，
//! 唐僧、八戒、沙僧及眾神皆被擄獲，懸梁吊縛。行者力不能支，南瞻部
//! 洲請蕩魔天尊出山，龜蛇二將、五龍隨行者再討小西天。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 小雷音寺——黃眉老佛僭建之假雷音。
const SMALL_LEIYIN_TEMPLE: &str = "小雷音寺";

/// 金鐃——黃眉僭用如來法器，罩行者無縫。
const JINNAO: &str = "金鐃";

/// 后天袋——黃眉所得彌勒寶袋，又名人種袋，能收諸神。
const HOUTIAN_DAI: &str = "后天袋";

/// 黃眉老佛——彌勒司磬童子僭稱佛祖。
const HUANGMEI_DEMON: &str = "黃眉老佛";

/// 播放第六五回：妖邪假設小雷音，四眾皆遭大厄難。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 小雷音寺——假雷音在彼，三藏入拜被擒。
    if !state
        .locations
        .iter()
        .any(|l| l.contains(SMALL_LEIYIN_TEMPLE))
    {
        state.locations.push(SMALL_LEIYIN_TEMPLE.to_string());
    }

    // 四眾被擒——唐僧、八戒、沙僧、白馬俱遭綁縛。
    state
        .knowledge
        .push("唐僧師徒四人一馬皆被黃眉怪擒獲，懸梁吊縛".to_string());

    // 諸天神遭困——二十八宿、五方揭諦盡被后天袋裝去。
    state
        .knowledge
        .push("二十八宿、五方揭諦盡被黃眉后天袋收縛".to_string());

    // 金鐃被困——行者遭金鐃合縫罩困，亢金龍借角度出。
    state
        .knowledge
        .push("行者為金鐃所罩，亢金龍以角透鐃救之".to_string());

    // 劫難簿——小雷音遇難（第 53 難）、諸天神遭困（第 54 難）。

    // 黃眉老佛——彌勒座前司磬童子，僭號小西天。
    let _wukong = CharacterId::SUN_WUKONG;
    let _tang = CharacterId::TANG_SANZANG;
    let _bajie = CharacterId::ZHU_BAJIE;
    let _wujing = CharacterId::SHA_WUJING;

    // 金鐃、后天袋——黃眉之兩大寶貝。
    let _jiao = JINNAO;
    let _dai = HOUTIAN_DAI;

    // 金鐃、后天袋——黃眉之兩大寶貝。
    let _jiao = JINNAO;
    let _dai = HOUTIAN_DAI;
    state.tribulations.push(TribulationId::of(53));
    state.tribulations.push(TribulationId::of(54));
}
