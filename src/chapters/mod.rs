//! 章节分发器。每一回对应 `src/chapters/chapter_XXX.rs` 一个模块，
//! 按 `chapter` 编号分发到对应实现。

pub mod chapter_001;
pub mod chapter_002;
pub mod chapter_003;
pub mod chapter_004;
pub mod chapter_005;
pub mod chapter_006;
pub mod chapter_007;
pub mod chapter_008;
pub mod chapter_009;
pub mod chapter_010;
pub mod chapter_011;
pub mod chapter_012;
pub mod chapter_013;
pub mod chapter_014;
pub mod chapter_015;
pub mod chapter_016;
pub mod chapter_017;
pub mod chapter_018;
pub mod chapter_019;
pub mod chapter_020;
pub mod chapter_021;
pub mod chapter_022;
pub mod chapter_023;
pub mod chapter_024;
pub mod chapter_025;
pub mod chapter_026;
pub mod chapter_027;
pub mod chapter_028;
pub mod chapter_029;
pub mod chapter_030;
pub mod chapter_031;
pub mod chapter_032;
pub mod chapter_033;
pub mod chapter_034;
pub mod chapter_035;
pub mod chapter_036;
pub mod chapter_037;
pub mod chapter_038;
pub mod chapter_039;
pub mod chapter_040;
pub mod chapter_041;
pub mod chapter_042;
pub mod chapter_043;
pub mod chapter_044;
pub mod chapter_045;
pub mod chapter_046;
pub mod chapter_047;
pub mod chapter_048;
pub mod chapter_049;
pub mod chapter_050;
pub mod chapter_051;
pub mod chapter_052;
pub mod chapter_053;
pub mod chapter_054;
pub mod chapter_055;
pub mod chapter_056;
pub mod chapter_057;
pub mod chapter_058;
pub mod chapter_059;
pub mod chapter_060;
pub mod chapter_061;
pub mod chapter_062;
pub mod chapter_063;
pub mod chapter_064;
pub mod chapter_065;
pub mod chapter_066;
pub mod chapter_067;
pub mod chapter_068;
pub mod chapter_069;
pub mod chapter_070;
pub mod chapter_071;
pub mod chapter_072;
pub mod chapter_073;
pub mod chapter_074;
pub mod chapter_075;
pub mod chapter_076;
pub mod chapter_077;
pub mod chapter_078;
pub mod chapter_079;
pub mod chapter_080;
pub mod chapter_081;
pub mod chapter_082;
pub mod chapter_083;
pub mod chapter_084;
pub mod chapter_085;
pub mod chapter_086;
pub mod chapter_087;
pub mod chapter_088;
pub mod chapter_089;
pub mod chapter_090;
pub mod chapter_091;
pub mod chapter_092;
pub mod chapter_093;
pub mod chapter_094;
pub mod chapter_095;
pub mod chapter_096;
pub mod chapter_097;
pub mod chapter_098;
pub mod chapter_099;
pub mod chapter_100;

use crate::world::Tribulation;

/// 播放第 `chapter` 回，更新世界状态。
///
/// # Errors
/// 若章节未实现（`src/chapters/chapter_{chapter:03}.rs` 不存在），
/// 返回明确错误，而非静默返回成功。
pub fn run(
    chapter: u32,
    state: &crate::world::WorldState,
    next: &mut crate::world::WorldState,
) -> Result<(), String> {
    let chapter_result: Result<(), String> = match chapter {
        1 => {
            chapter_001::run_chapter(chapter, state, next);
            Ok(())
        }
        2 => {
            chapter_002::run_chapter(chapter, state, next);
            Ok(())
        }
        3 => {
            chapter_003::run_chapter(chapter, state, next);
            Ok(())
        }
        4 => {
            chapter_004::run_chapter(chapter, state, next);
            Ok(())
        }
        5 => {
            chapter_005::run_chapter(chapter, state, next);
            Ok(())
        }
        6 => {
            chapter_006::run_chapter(chapter, state, next);
            Ok(())
        }
        7 => {
            chapter_007::run_chapter(chapter, state, next);
            Ok(())
        }
        8 => {
            chapter_008::run_chapter(chapter, state, next);
            Ok(())
        }
        9 => {
            chapter_009::run_chapter(chapter, state, next);
            Ok(())
        }
        10 => {
            chapter_010::run_chapter(chapter, state, next);
            Ok(())
        }
        11 => {
            chapter_011::run_chapter(chapter, state, next);
            Ok(())
        }
        12 => {
            chapter_012::run_chapter(chapter, state, next)?;
            Ok(())
        }
        13 => {
            chapter_013::run_chapter(chapter, state, next);
            Ok(())
        }
        14 => {
            chapter_014::run_chapter(chapter, state, next)?;
            Ok(())
        }
        15 => {
            chapter_015::run_chapter(chapter, state, next);
            Ok(())
        }
        16 => {
            chapter_016::run_chapter(chapter, state, next);
            Ok(())
        }
        17 => {
            chapter_017::run_chapter(chapter, state, next);
            Ok(())
        }
        18 => {
            chapter_018::run_chapter(chapter, state, next);
            Ok(())
        }
        19 => {
            chapter_019::run_chapter(chapter, state, next)?;
            Ok(())
        }
        20 => {
            chapter_020::run_chapter(chapter, state, next);
            Ok(())
        }
        21 => {
            chapter_021::run_chapter(chapter, state, next);
            Ok(())
        }
        22 => {
            chapter_022::run_chapter(chapter, state, next)?;
            Ok(())
        }
        23 => {
            chapter_023::run_chapter(chapter, state, next);
            Ok(())
        }
        24 => {
            chapter_024::run_chapter(chapter, state, next);
            Ok(())
        }
        25 => {
            chapter_025::run_chapter(chapter, state, next)?;
            Ok(())
        }
        26 => {
            chapter_026::run_chapter(chapter, state, next);
            Ok(())
        }
        27 => {
            chapter_027::run_chapter(chapter, state, next)?;
            Ok(())
        }
        28 => {
            chapter_028::run_chapter(chapter, state, next);
            Ok(())
        }
        29 => {
            chapter_029::run_chapter(chapter, state, next);
            Ok(())
        }
        30 => {
            chapter_030::run_chapter(chapter, state, next);
            Ok(())
        }
        31 => {
            chapter_031::run_chapter(chapter, state, next)?;
            Ok(())
        }
        32 => {
            chapter_032::run_chapter(chapter, state, next);
            Ok(())
        }
        33 => {
            chapter_033::run_chapter(chapter, state, next);
            Ok(())
        }
        34 => {
            chapter_034::run_chapter(chapter, state, next);
            Ok(())
        }
        35 => {
            chapter_035::run_chapter(chapter, state, next);
            Ok(())
        }
        36 => {
            chapter_036::run_chapter(chapter, state, next);
            Ok(())
        }
        37 => {
            chapter_037::run_chapter(chapter, state, next);
            Ok(())
        }
        38 => {
            chapter_038::run_chapter(chapter, state, next);
            Ok(())
        }
        39 => {
            chapter_039::run_chapter(chapter, state, next);
            Ok(())
        }
        40 => {
            chapter_040::run_chapter(chapter, state, next);
            Ok(())
        }
        41 => {
            chapter_041::run_chapter(chapter, state, next);
            Ok(())
        }
        42 => {
            chapter_042::run_chapter(chapter, state, next);
            Ok(())
        }
        43 => {
            chapter_043::run_chapter(chapter, state, next);
            Ok(())
        }
        44 => {
            chapter_044::run_chapter(chapter, state, next);
            Ok(())
        }
        45 => {
            chapter_045::run_chapter(chapter, state, next);
            Ok(())
        }
        46 => {
            chapter_046::run_chapter(chapter, state, next);
            Ok(())
        }
        47 => {
            chapter_047::run_chapter(chapter, state, next);
            Ok(())
        }
        48 => {
            chapter_048::run_chapter(chapter, state, next);
            Ok(())
        }
        49 => {
            chapter_049::run_chapter(chapter, state, next);
            Ok(())
        }
        50 => {
            chapter_050::run_chapter(chapter, state, next);
            Ok(())
        }
        51 => {
            chapter_051::run_chapter(chapter, state, next);
            Ok(())
        }
        52 => {
            chapter_052::run_chapter(chapter, state, next);
            Ok(())
        }
        53 => {
            chapter_053::run_chapter(chapter, state, next);
            Ok(())
        }
        54 => {
            chapter_054::run_chapter(chapter, state, next);
            Ok(())
        }
        55 => {
            chapter_055::run_chapter(chapter, state, next);
            Ok(())
        }
        56 => {
            chapter_056::run_chapter(chapter, state, next);
            Ok(())
        }
        57 => {
            chapter_057::run_chapter(chapter, state, next);
            Ok(())
        }
        58 => {
            chapter_058::run_chapter(chapter, state, next);
            Ok(())
        }
        59 => {
            chapter_059::run_chapter(chapter, state, next);
            Ok(())
        }
        60 => {
            chapter_060::run_chapter(chapter, state, next);
            Ok(())
        }
        61 => {
            chapter_061::run_chapter(chapter, state, next);
            Ok(())
        }
        62 => {
            chapter_062::run_chapter(chapter, state, next);
            Ok(())
        }
        63 => {
            chapter_063::run_chapter(chapter, state, next);
            Ok(())
        }
        64 => {
            chapter_064::run_chapter(chapter, state, next);
            Ok(())
        }
        65 => {
            chapter_065::run_chapter(chapter, state, next);
            Ok(())
        }
        66 => {
            chapter_066::run_chapter(chapter, state, next);
            Ok(())
        }
        67 => {
            chapter_067::run_chapter(chapter, state, next);
            Ok(())
        }
        68 => {
            chapter_068::run_chapter(chapter, state, next);
            Ok(())
        }
        69 => {
            chapter_069::run_chapter(chapter, state, next);
            Ok(())
        }
        70 => {
            chapter_070::run_chapter(chapter, state, next);
            Ok(())
        }
        71 => {
            chapter_071::run_chapter(chapter, state, next);
            Ok(())
        }
        72 => {
            chapter_072::run_chapter(chapter, state, next);
            Ok(())
        }
        73 => {
            chapter_073::run_chapter(chapter, state, next);
            Ok(())
        }
        74 => {
            chapter_074::run_chapter(chapter, state, next);
            Ok(())
        }
        75 => {
            chapter_075::run_chapter(chapter, state, next);
            Ok(())
        }
        76 => {
            chapter_076::run_chapter(chapter, state, next);
            Ok(())
        }
        77 => {
            chapter_077::run_chapter(chapter, state, next);
            Ok(())
        }
        78 => {
            chapter_078::run_chapter(chapter, state, next);
            Ok(())
        }
        79 => {
            chapter_079::run_chapter(chapter, state, next);
            Ok(())
        }
        80 => {
            chapter_080::run_chapter(chapter, state, next);
            Ok(())
        }
        81 => {
            chapter_081::run_chapter(chapter, state, next);
            Ok(())
        }
        82 => {
            chapter_082::run_chapter(chapter, state, next);
            Ok(())
        }
        83 => {
            chapter_083::run_chapter(chapter, state, next);
            Ok(())
        }
        84 => {
            chapter_084::run_chapter(chapter, state, next);
            Ok(())
        }
        85 => {
            chapter_085::run_chapter(chapter, state, next);
            Ok(())
        }
        86 => {
            chapter_086::run_chapter(chapter, state, next);
            Ok(())
        }
        87 => {
            chapter_087::run_chapter(chapter, state, next);
            Ok(())
        }
        88 => {
            chapter_088::run_chapter(chapter, state, next);
            Ok(())
        }
        89 => {
            chapter_089::run_chapter(chapter, state, next);
            Ok(())
        }
        90 => {
            chapter_090::run_chapter(chapter, state, next);
            Ok(())
        }
        91 => {
            chapter_091::run_chapter(chapter, state, next);
            Ok(())
        }
        92 => {
            chapter_092::run_chapter(chapter, state, next);
            Ok(())
        }
        93 => {
            chapter_093::run_chapter(chapter, state, next);
            Ok(())
        }
        94 => {
            chapter_094::run_chapter(chapter, state, next);
            Ok(())
        }
        95 => {
            chapter_095::run_chapter(chapter, state, next);
            Ok(())
        }
        96 => {
            chapter_096::run_chapter(chapter, state, next);
            Ok(())
        }
        97 => {
            chapter_097::run_chapter(chapter, state, next);
            Ok(())
        }
        98 => {
            chapter_098::run_chapter(chapter, state, next);
            Ok(())
        }
        99 => {
            chapter_099::run_chapter(chapter, state, next);
            Ok(())
        }
        100 => {
            chapter_100::run_chapter(chapter, state, next)?;
            Ok(())
        }
        chapter => Err(format!(
            "第 {} 回尚未实现，请实现 src/chapters/chapter_{:03}.rs 后重试。",
            chapter, chapter
        )),
    };

    // 劫难簿——按原著第八十九难簿（第九十九回揭谛呈簿），每难有固定回次。
    // 章节真实运行成功后，方登记入劫难簿；章节失败则不记。
    // 各回各自以 `_karmaN = TribulationId::of(N)` 记录的做法（死变量）一律
    // 废弃：劫难由 canonical_list() 按回次统一、唯一地登记。
    if chapter_result.is_ok() {
        for t in Tribulation::canonical_list() {
            if t.chapter == chapter && !next.tribulations.contains(&t.id) {
                next.tribulations.push(t.id);
            }
        }
    }

    chapter_result
}
