//! 章节分发器。每一回对应 `src/chapters/chapter_XXX.rs` 一个模块，
//! 按 `chapter` 编号分发到对应实现。

pub mod chapter_001;
pub mod chapter_002;
pub mod chapter_018;
pub mod chapter_019;
pub mod chapter_020;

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
    match chapter {
        1 => {
            chapter_001::run_chapter(chapter, state, next);
            Ok(())
        }
        2 => {
            chapter_002::run_chapter(chapter, state, next);
            Ok(())
        }
        18 => {
            chapter_018::run_chapter(chapter, state, next);
            Ok(())
        }
        19 => {
            chapter_019::run_chapter(chapter, state, next);
            Ok(())
        }
        20 => {
            chapter_020::run_chapter(chapter, state, next);
            Ok(())
        }
        chapter => Err(format!(
            "第 {} 回尚未实现，请实现 src/chapters/chapter_{:03}.rs 后重试。",
            chapter, chapter
        )),
    }
}
