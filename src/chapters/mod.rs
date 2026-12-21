//! 第一百回对应源码实现。章节按 `chapter` 分发。

pub mod chapter_001;

/// 播放第 `chapter` 回，更新世界状态。
///
/// # Errors
/// 若章节未实现（`src/chapters/chapter_{chapter:03}.rs` 不存在），
/// 返回明确错误，而非静默返回成功。
pub fn run(chapter: u32, state: &crate::world::WorldState, next: &mut crate::world::WorldState) -> Result<(), String> {
    match chapter {
        1 => {
            chapter_001::run_chapter(chapter, state, next);
            Ok(())
        }
        chapter => Err(format!(
            "第 {} 回尚未实现，请实现 src/chapters/chapter_{:03}.rs 后重试。",
            chapter, chapter
        )),
    }
}
