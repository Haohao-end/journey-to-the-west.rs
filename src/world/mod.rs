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
/// 释放（release_*）不得销毁或重建实体——实体持久化于 held，
/// 由世界持有或持有者个人持有。
#[derive(Debug, Default)]
pub struct HeldEntities {
    /// 唐僧本体——世界内唯一，无持有者即 `None`（回归自由身）。
    pub tang: Option<Character>,
    /// 金箍棒实体——由龙宫入悟空手，可易主。
    pub staff: Option<GoldenStaff>,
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
    /// 劫难簿（第八十九难簿）。
    pub tribulations: Vec<TribulationId>,
    /// 真经取得状态——由第 98 回真实更新，第 100 回核验。
    pub sutra: SutraState,
    /// 团队返程状态——第 99 回最后一难（老黿淬水）完成后真实置位。
    pub return_home: bool,
    /// 世界已发生的重大事实（如"悟空已得长生妙道"），供跨章节剧情核验。
    pub knowledge: Vec<String>,
    /// 已到达过的地点。
    pub locations: Vec<String>,
    /// 唐僧自由身实体——唐僧被解救后回归自由身时持久保存于此，
    /// 下次 capture 直接复用（Option::take 转移），不重建。
    pub free_tang: Option<Character>,
    /// 金箍棒当前真实持有者——保存真正的当前持有者，实体持久化于 held.staff。
    pub held_staff_holder: Option<CharacterId>,
    /// 金箍棒自由身实体——被释放后持久保存，等待下次转移。
    pub free_staff: Option<GoldenStaff>,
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
            free_tang: None,
            held_staff_holder: None,
            free_staff: None,
        }
    }

    /// 唐僧被持有：原持有者失去实体（`Option::take`），转移给 `by`。
    /// 错误角色 ID（未注册）拒绝——不得通过重建实体模拟。
    pub fn capture(&mut self, held: CharacterId, by: CharacterId) -> Result<(), String> {
        if !held.is_known() {
            return Err(format!(
                "capture 失败：唐僧持有者 {} 是未注册的角色 ID",
                Character::name_of(held)
            ));
        }
        if !by.is_known() {
            return Err(format!(
                "capture 失败：捕获者 {} 是未注册的角色 ID",
                Character::name_of(by)
            ));
        }
        // held 必须是被操作的唐僧本体——其他已注册角色不得被错误识别为唐僧。
        if held != CharacterId::TANG_SANZANG {
            return Err(format!(
                "capture 失败：持有者 {} 不是唐僧，无法按唐僧实体转移",
                Character::name_of(held)
            ));
        }
        // 优先复用 free_tang（解救后回归自由身的实体），
        // 而非重建——实体从 free_tang 取回，再入池前标记为 `by` 捕获。
        let mut tang = self.free_tang.take().unwrap_or_else(|| {
            self.held
                .tang
                .take()
                .unwrap_or_else(Character::tang_sanzang)
        });
        tang.status = CharacterStatus::Captured { by };
        tang.items = None;
        self.held.tang = Some(tang);
        Ok(())
    }

    /// 唐僧被释放：实体从 held 取回，回归自由身。
    /// 实体不得销毁或重建——持久化回 free_tang，再次 capture 直接复用。
    /// 错误角色 ID（未注册）拒绝。
    pub fn rescue(&mut self, held: CharacterId, by: CharacterId) -> Result<(), String> {
        if !held.is_known() {
            return Err(format!(
                "rescue 失败：唐僧持有者 {} 是未注册的角色 ID",
                Character::name_of(held)
            ));
        }
        if !by.is_known() {
            return Err(format!(
                "rescue 失败：解救者 {} 是未注册的角色 ID",
                Character::name_of(by)
            ));
        }
        // held 必须是被操作的唐僧本体——其他已注册角色不得被错误识别为唐僧。
        if held != CharacterId::TANG_SANZANG {
            return Err(format!(
                "rescue 失败：持有者 {} 不是唐僧，无法按唐僧实体解救",
                Character::name_of(held)
            ));
        }
        // 实体归还自由身——仅在确实取回实体时更新 free_tang（防止重复 rescue 覆盖已有实体）。
        // 同时恢复唐僧 Alive 状态（复用 Character::rescued_by）。
        if let Some(mut tang) = self.held.tang.take() {
            tang.rescued_by(by);
            self.free_tang = Some(tang);
        }
        Ok(())
    }

    /// 金箍棒被持有：原持有者失去实体（`Option::take`），转移给 `by`。
    /// 错误ItemId/角色ID拒绝。
    pub fn take_item(&mut self, item: ItemId, by: CharacterId) -> Result<(), String> {
        if !item.is_known() {
            return Err(format!("take_item 失败：法宝 {:?} 是未注册的 ID", item));
        }
        if !by.is_known() {
            return Err(format!(
                "take_item 失败：持有者 {} 是未注册的角色 ID",
                Character::name_of(by)
            ));
        }
        // 易主必须转移同一实体：优先复用 held.staff（当前持有者失去），
        // 否则复用 free_staff（释放后持久化的），否则新建。
        // held.staff 实体必须与请求的法宝 ID 一致——其他法宝不得被错误识别为金箍棒。
        let staff = match self.held.staff.take() {
            Some(existing) if existing.id == item => existing,
            Some(existing) => {
                // 实体 ID 与请求法宝不一致——实体保留在 held，不得以其他法宝冒充金箍棒。
                let name = existing.name;
                self.held.staff = Some(existing);
                return Err(format!(
                    "take_item 失败：当前持有实体是 {}，请求的法宝 {:?} 不是金箍棒",
                    name, item
                ));
            }
            None => {
                // held 与 free_staff 均空——金箍棒首次入持有者。
                // 其他法宝不得被错误识别为金箍棒——仅允许 JIN_GU_BANG。
                if item != ItemId::JIN_GU_BANG {
                    return Err(format!(
                        "take_item 失败：法宝 {:?} 不是金箍棒，不得以其他法宝冒充",
                        item
                    ));
                }
                self.free_staff.take().unwrap_or(GoldenStaff {
                    id: item,
                    name: "如意金箍棒",
                })
            }
        };
        self.held.staff = Some(staff);
        self.held_staff_holder = Some(by);
        Ok(())
    }

    /// 金箍棒被释放：持有者失去实体，回归自由身。
    /// 实体不得销毁——持久化回 free_staff，等待下次 take_item 转移。
    /// 错误ItemId拒绝。
    pub fn drop_item(&mut self, item: ItemId) -> Result<(), String> {
        if !item.is_known() {
            return Err(format!("drop_item 失败：法宝 {:?} 是未注册的 ID", item));
        }
        // 必须释放的只有金箍棒——其他已注册法宝不得被错误识别为金箍棒，
        // 且原实体状态必须保持不变。
        if item != ItemId::JIN_GU_BANG {
            return Err(format!(
                "drop_item 失败：法宝 {:?} 不是金箍棒，无法释放",
                item
            ));
        }
        let _ = item;
        // 实体回归自由身——仅在确实取回实体时更新 free_staff（防止重复 drop 覆盖已有实体）。
        if let Some(staff) = self.held.staff.take() {
            self.free_staff = Some(staff);
            self.held_staff_holder = None;
        }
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
