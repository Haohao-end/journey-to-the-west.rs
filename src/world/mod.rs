//! 西游世界核心模块。

pub mod characters;
pub mod tribulations;

pub use characters::{
    sun_wukong, Character, CharacterId, CharacterKind, CharacterStatus, GoldenStaff, ItemId,
    SunWukong, WukongClone,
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

/// 实体持有关系表。唐僧/金箍棒是真实非 Clone 实体，快照不复制持有权。
#[derive(Debug, Default)]
pub struct HeldEntities {
    /// 唐僧本体——世界内唯一，无持有者即 `None`（回归自由身）。
    pub tang: Option<Character>,
    /// 金箍棒实体——由龙宫入悟空手，可易主。
    pub staff: Option<GoldenStaff>,
}

impl HeldEntities {
    /// 唐僧被持有：原持有者失去实体（`Option::take`），转入 `by`。
    /// 唐僧本体已进入世界持有池，被标记为 `by` 捕获。
    pub fn take_tang(&mut self, by: CharacterId) -> Option<CharacterId> {
        match self.tang.take() {
            Some(tang) => {
                // 唐僧本体已在世界内（前一持有者）——转移给 `by`。
                let mut tang = tang;
                tang.status = CharacterStatus::Captured { by };
                tang.items = None;
                self.tang = Some(tang);
                // 原持有者失去实体（唐僧本体即 TANG_SANZANG）。
                Some(CharacterId::TANG_SANZANG)
            }
            None => {
                // 唐僧本体首次进入世界持有池——直接标记为被 `by` 捕获。
                let mut tang = Character::tang_sanzang();
                tang.status = CharacterStatus::Captured { by };
                tang.items = None;
                self.tang = Some(tang);
                None
            }
        }
    }

    /// 唐僧被释放：实体从 held 取回，回归自由身（`None`）。
    /// 唐僧不再被任何妖怪持有——实体不在 held 中，但世界内仍唯一存在。
    pub fn release_tang(&mut self) -> Option<CharacterId> {
        self.tang.take();
        None
    }

    /// 金箍棒被持有：原持有者失去实体（`Option::take`），转入 `by`。
    pub fn take_staff(&mut self, by: CharacterId) -> Option<CharacterId> {
        match self.staff.take() {
            Some(staff) => {
                // 金箍棒实体已在世界内——转移给 `by`（实体值相同）。
                self.staff = Some(staff);
                Some(by)
            }
            None => {
                // 金箍棒首次进入世界持有池。
                self.staff = Some(GoldenStaff {
                    id: ItemId::JIN_GU_BANG,
                    name: "如意金箍棒",
                });
                None
            }
        }
    }

    /// 金箍棒被释放：持有者失去实体，回归自由身。
    pub fn release_staff(&mut self) -> Option<CharacterId> {
        // 实体回归自由身。
        self.staff.take();
        None
    }
}

/// 世界当前状态。章节播放时逐章更新。
///
/// 实体持有关系由 `held` 直接表达：
/// - `pilgrims` 记录随行名单；
/// - `held.tang` / `held.staff` 记录唐僧/金箍棒的实体持有者。
#[derive(Debug, Default)]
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

    /// 新建世界状态（实体唯一，无 Clone 快照）。
    pub fn new() -> Self {
        WorldState {
            pilgrims: Vec::new(),
            held: HeldEntities {
                tang: None,
                staff: None,
            },
            tribulations: Vec::new(),
            sutra: SutraState::PENDING,
            return_home: false,
            knowledge: Vec::new(),
            locations: Vec::new(),
        }
    }

    /// 唐僧被持有：原持有者失去实体，妖怪取得唐僧本体。
    pub fn capture(&mut self, _held: CharacterId, by: CharacterId) -> Result<(), String> {
        self.held.take_tang(by);
        Ok(())
    }

    /// 唐僧被释放：持有者失去实体，唐僧回归自由身。
    pub fn rescue(&mut self, _held: CharacterId, _by: CharacterId) -> Result<(), String> {
        self.held.release_tang();
        Ok(())
    }

    /// 金箍棒被持有：原持有者失去实体，转入 `by`。
    pub fn take_item(&mut self, _item: ItemId, by: CharacterId) -> Result<(), String> {
        self.held.take_staff(by);
        Ok(())
    }

    /// 金箍棒被释放：持有者失去实体，回归自由身。
    pub fn drop_item(&mut self, _item: ItemId) -> Result<(), String> {
        self.held.release_staff();
        Ok(())
    }

    /// 播放第 `chapter` 回，更新世界状态。
    /// 独立运行某一回时， caller 必须先填入此前必要依赖（
    /// 例如独立运行第 12 回前，须先使唐僧进入世界状态）。
    ///
    /// # Errors
    /// 若章节未实现，返回明确错误，而非静默返回成功。
    pub fn run_chapter(&mut self, chapter: u32) -> Result<(), String> {
        crate::chapters::run(chapter, self)
    }
}
