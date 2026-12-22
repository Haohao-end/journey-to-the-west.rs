//! 西游世界核心模块。

use std::collections::HashMap;

pub mod characters;
pub mod tribulations;

pub use characters::{Character, CharacterId, CharacterKind, CharacterStatus, ItemId};
pub use tribulations::{Tribulation, TribulationId};

/// 取经状态——第 98 回取得真经后由 `SutraState::ACQUIRED` 真实标记。
/// 第 100 回核验的正是这个状态，而非字符串Contains。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SutraState {
    /// 真经尚未取得。
    #[default]
    PENDING,
    /// 第 98 回已在灵山大雷音寺取得真经。
    ACQUIRED,
}

/// 世界当前状态。章节播放时逐章更新。
///
/// 实体持有关系由两个显式注册表表达：
/// - `holders`：被持有实体 → 持有者（如“唐僧被黄狮精持有”）；
/// - `item_holders`：法宝 → 持有者（如“金箍棒在悟空手中”）。
///
/// 所有权转移 = 插入/删除映射；`pilgrims` 记录随行名单，三者独立。
#[derive(Debug, Clone, Default)]
pub struct WorldState {
    /// 随行团队持有的角色 ID（顺序=随行的状态）。
    pub pilgrims: Vec<CharacterId>,
    /// 被持有实体 → 当前持有者。唐僧被妖怪抓走即插入此表。
    pub holders: HashMap<CharacterId, CharacterId>,
    /// 法宝 → 当前持有者。金箍棒自龙宫入悟空手即插入此表。
    pub item_holders: HashMap<ItemId, CharacterId>,
    /// 已记录劫难（第八十九难簿）。
    pub tribulations: Vec<TribulationId>,
    /// 真经取得状态——由第 98 回真实更新，第 100 回核验。
    pub sutra: SutraState,
    /// 团队返程状态——第 99 回最后一难（老黿淬水）完成后真实置位。
    pub return_home: bool,
    /// 世界已发生的重大事实（如"悟空已得长生妙道"），供跨章节剧情核验。
    pub knowledge: Vec<String>,
    /// 已到达过的地点。
    pub locations: Vec<String>,
}

impl WorldState {
    /// 记录一处地点——去重，已到达过则不重复登记。
    pub fn record_location(&mut self, place: &str) {
        if !self.locations.iter().any(|l| l.contains(place)) {
            self.locations.push(place.to_string());
        }
    }

    /// 所有权转移：`by` 持有 `held`。
    /// 若 `held` 原本被他人持有，旧持有者自动失去持有权。
    pub fn capture(&mut self, held: CharacterId, by: CharacterId) {
        self.holders.insert(held, by);
    }

    /// 脱困：`held` 被 `by` 救出，持有者回归（持有关系清零）。
    pub fn rescue(&mut self, held: CharacterId, _by: CharacterId) {
        self.holders.remove(&held);
    }

    /// 法宝易主：`by` 取得 `item` 的所有权。
    pub fn take_item(&mut self, item: ItemId, by: CharacterId) {
        self.item_holders.insert(item, by);
    }

    /// 丢弃/失去法宝：清除持有记录。
    pub fn drop_item(&mut self, item: ItemId) {
        self.item_holders.remove(&item);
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
