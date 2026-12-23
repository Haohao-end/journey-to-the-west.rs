#![allow(dead_code)]
#![allow(clippy::useless_format)]
#![allow(clippy::needless_pass_by_value)]

//! 《西游记 · Rust 重制版》世界模型。
//!
//! 以原著一百回为剧情基准（Project Gutenberg 公版 pg23962），
//! 用 Rust 的所有权与类型系统表达西游世界的规则：
//! 唐僧唯一，妖怪抓走唐僧即取得所有权；八十一难如实记录于集成测试。

#![forbid(unsafe_code)]

pub mod chapters;
pub mod world;

pub use world::WorldState;
pub use world::{
    Character, CharacterId, CharacterKind, CharacterStatus, ItemId, Tribulation, TribulationId,
};
