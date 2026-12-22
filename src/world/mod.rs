//! 西游世界核心模块。

pub mod characters;
pub mod tribulations;

pub use characters::{Character, CharacterId, CharacterKind, CharacterStatus, ItemId};
pub use tribulations::{Tribulation, TribulationId};

/// 世界当前状态。章节播放时逐章更新。
#[derive(Debug, Clone, Default)]
pub struct WorldState {
    /// 随行团队持有的角色 ID（顺序=随行的状态）。
    pub pilgrims: Vec<CharacterId>,
    /// 已记录劫难（第八十九难簿）。
    pub tribulations: Vec<TribulationId>,
    /// 世界已发生的重大事实（如"悟空已得长生妙道"），供跨章节剧情核验。
    pub knowledge: Vec<String>,
    /// 已到达过的地点。
    pub locations: Vec<String>,
}

impl WorldState {
    /// 記錄一處地點——去重，已到達過則不重複登記。
    pub fn record_location(&mut self, place: &str) {
        if !self.locations.iter().any(|l| l.contains(place)) {
            self.locations.push(place.to_string());
        }
    }

    /// 播放第 `chapter` 回，更新世界状态。
    /// 独立运行某一回时， caller 必须先填入此前必要依赖（
    /// 例如独立运行第 12 回前，须先使唐僧进入世界状态）。
    ///
    /// # Errors
    /// 若章节未实现，返回明确错误，而非静默返回成功。
    pub fn run_chapter(
        chapter: u32,
        state: &WorldState,
        next: &mut WorldState,
    ) -> Result<(), String> {
        crate::chapters::run(chapter, state, next)
    }
}
