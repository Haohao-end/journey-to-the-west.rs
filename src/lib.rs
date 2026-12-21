//! 《西游记 · Rust 重制版》世界模型。
//!
//! 本 crate 以原著一百回为剧情基准（Project Gutenberg 公版 pg23962），
//! 用 Rust 的所有权、生命周期、类型状态等机制重构西游世界：
//! 唐僧不可 Clone / Copy，妖怪抓走唐僧即取得所有权；
//! 天庭权限经类型安全重构；八十一难如实记录于集成测试。

#![forbid(unsafe_code)]

pub mod chapters;
pub mod world;

pub use world::{Character, CharacterId, CharacterKind, CharacterStatus, ItemId, Tribulation, TribulationId};
pub use world::WorldState;
