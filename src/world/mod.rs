//! 西游世界核心模块。

pub mod characters;
pub mod tribulations;

pub use characters::{
    sun_wukong, Character, CharacterId, CharacterKind, CharacterStatus, ItemId, SunWukong,
    WukongClone,
};
pub use tribulations::{Tribulation, TribulationId};

/// 取经状态——第 98 回取得真经后由 `SutraState::ACQUIRED` 真实标记。
/// 第 100 回核验的正是这个状态，而非字符串 contains。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SutraState {
    /// 真经尚未取得。
    #[default]
    PENDING,
    /// 第 98 回已在灵山大雷音寺取得真经。
    ACQUIRED,
}

/// 世界内唯一实体类型。每个实体在同一时刻最多只有一个持有者。
///
/// 注意：`EntityKind` 不 `Copy` —— `HashMap::insert` 以值取键，每次
/// 插⼊都是实体键的实移动用（实体身份被“拿走”），持有关系随之迁移。
/// 需要克隆时显式调用 `clone()`（如 `HashMap::clone`）。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EntityKind {
    Character(CharacterId),
    Item(ItemId),
}

/// 持有关系表：实体 → 持有者（`None` = 未被持有，即“实体回归自由身”）。
///
/// 这是实体所有权转移的直接表达，每次变更用 `Option::take`：
/// - 唐僧被抓走：`held.insert(...)` 后 `take` 出 `None`（原无持有者），
///   现持有者为妖怪；
/// - 唐僧被解救：`take()` 出 `Some(by)`（旧持有者失去实体），现值
///   `None`（唐僧回归自由身）；
/// - 金箍棒易主：`take()` 出原持有者，转入新持有者。
#[derive(Debug, Clone, Default)]
pub struct HeldEntities {
    pub held: std::collections::HashMap<EntityKind, Option<CharacterId>>,
}

impl HeldEntities {
    /// 实体被持有——移出原持有者（`Option::take` 取走），转入 `by`。
    /// 返回被替换的旧持有者（有的话）。
    pub fn take(&mut self, kind: EntityKind, by: CharacterId) -> Option<CharacterId> {
        self.held.insert(kind, Some(by)).flatten()
    }

    /// 实体被释放——持有关系清零（`Option::take` 取走持有者，实体回归自由身）。
    /// 返回旧持有者（有的话）。
    pub fn release(&mut self, kind: &EntityKind) -> Option<CharacterId> {
        self.held.remove(kind).flatten()
    }
}

/// 世界当前状态。章节播放时逐章更新。
///
/// 实体持有关系由 `held` 直接表达：
/// - `pilgrims` 记录随行名单；
/// - `held` 记录每个实体（唐僧/金箍棒）当前被谁持有。
#[derive(Debug, Clone, Default)]
pub struct WorldState {
    /// 随行团队持有的角色 ID（顺序=随行的状态）。
    pub pilgrims: Vec<CharacterId>,
    /// 实体 → 当前持有者。唐僧被妖怪抓走即插入此表。
    pub held: HeldEntities,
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

    /// 实体被持有：移出原持有者，转入 `by`。
    pub fn capture(&mut self, held: CharacterId, by: CharacterId) {
        self.held.take(EntityKind::Character(held), by);
    }

    /// 实体被释放：持有关系清零。
    pub fn rescue(&mut self, held: CharacterId, _by: CharacterId) {
        self.held.release(&EntityKind::Character(held));
    }

    /// 法宝被持有：移出原持有者，转入 `by`。
    pub fn take_item(&mut self, item: ItemId, by: CharacterId) {
        self.held.take(EntityKind::Item(item), by);
    }

    /// 法宝被释放：持有关系清零。
    pub fn drop_item(&mut self, item: ItemId) {
        self.held.release(&EntityKind::Item(item));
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
