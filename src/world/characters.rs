//! 角色定义与所有权建模。
//!
//! 核心语义：唐僧唯一且不可复制（Character 不实现 Clone / Copy）。
//! 妖怪抓走唐僧 = 实体所有权转移：WorldState 的 held 记录"谁持有唐僧"，
//! 原持有者失去实体，再引用即违反借用规则。
//!
//! 孙悟空毫毛分身是独立可 Clone 的类型 `WukongClone`。
//! 只允许由 SunWukong 实体产生（SunWukong::clone_wukong）。

use std::fmt;

/// 法宝 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum ItemId {
    JIN_GU_BANG,
    TIANYI_GARABAO,
    KASAYA,
    LOTUS_LANTERN,
    YANGJIU,
    PEARL,
    TONGTIAN_JIE,
    BODHI_SEED,
    LOTUS_SEAT,
    BANZHANG_SHU,
}

/// 角色 ID（身份标签，可 Copy；不代表实体本身）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CharacterId(u32);

impl CharacterId {
    pub const TANG_SANZANG: Self = Self(0);
    pub const SUN_WUKONG: Self = Self(1);
    pub const ZHU_BAJIE: Self = Self(2);
    pub const SHA_WUJING: Self = Self(3);
    pub const WHITE_DRAGON: Self = Self(4);
    pub const GUANYIN: Self = Self(5);
    pub const REZHI_BUDA: Self = Self(6);
    pub const LAOMEI: Self = Self(7);
    pub const TIANZUN: Self = Self(8);
    pub const RULAI: Self = Self(9);
    pub const GOLDEN_KONG: Self = Self(10);

    pub fn as_u32(&self) -> u32 {
        self.0
    }
}

impl fmt::Display for CharacterId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CharacterId({})", self.0)
    }
}

impl CharacterId {
    /// 未注册的未知角色 ID（仅供测试非法 ID；不用于构造已知角色）。
    pub const UNKNOWN: Self = Self(100);

    /// 判定角色 ID 是否注册过（合法角色 ID 0..=10）。
    pub fn is_known(&self) -> bool {
        matches!(self.as_u32(), 0..=10)
    }
}

/// 角色本质（种族/神格）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterKind {
    /// 人/取经人：不可 Clone，不可 Copy。
    Human,
    /// 灵猴：可凭毫毛 Clone 分身，但本体唯一。
    Monkey,
    /// 豬妖：曾为仙，后为妖，被降伏后入团队。
    PigDemon,
    /// 沙妖：水神降伏后入团队。
    SandDemon,
    /// 龙马：白龙马化形。
    Dragon,
    /// 菩萨。
    Bodhisattva,
    /// 佛。
    Buddha,
    /// 天尊（如玉帝）。
    HeavenlyRuler,
    /// 揭谛、金刚等护法。
    Guardian,
    /// 妖怪。
    Demon,
}

/// 角色状态。
#[derive(Debug, Clone, PartialEq)]
pub enum CharacterStatus {
    Alive {
        faith: u32,
    },
    /// 被囚禁/被摄/被变身等，持有时效性。
    Captured {
        by: CharacterId,
    },
    /// 已死而复活（如孙悟空）。
    Resurrected,
    /// 已升天/已成人。
    Ascended,
    /// 已证佛果。
    Buddha,
    /// 已证菩萨果。
    Bodhisattva,
    /// 已回归本源。
    ReturnToSource,
}

impl ItemId {
    /// 判定法宝 ID 是否注册过（非法 id 拒绝一切操作）。
    pub fn is_known(&self) -> bool {
        !matches!(
            self,
            ItemId::BODHI_SEED | ItemId::LOTUS_SEAT | ItemId::BANZHANG_SHU
        )
    }
}

impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ItemId::JIN_GU_BANG => write!(f, "JIN_GU_BANG"),
            ItemId::TIANYI_GARABAO => write!(f, "TIANYI_GARABAO"),
            ItemId::KASAYA => write!(f, "KASAYA"),
            ItemId::LOTUS_LANTERN => write!(f, "LOTUS_LANTERN"),
            ItemId::YANGJIU => write!(f, "YANGJIU"),
            ItemId::PEARL => write!(f, "PEARL"),
            ItemId::TONGTIAN_JIE => write!(f, "TONGTIAN_JIE"),
            ItemId::BODHI_SEED => write!(f, "BODHI_SEED"),
            ItemId::LOTUS_SEAT => write!(f, "LOTUS_SEAT"),
            ItemId::BANZHANG_SHU => write!(f, "BANZHANG_SHU"),
        }
    }
}

/// 孙悟空毫毛分身——唯一可 Clone 的实体。
///
/// 由 [`SunWukong::clone_wukong`] 产生，只允许 Wukong 实体调用。
/// 它不复制唐僧本体，也不具备复制唐僧的能力。
#[derive(Debug, Clone, PartialEq)]
pub struct WukongClone {
    pub id: CharacterId,
    pub name: &'static str,
}

/// 金箍棒实体——原为大禹治水定海神针，后归孙悟空。
/// 世界内唯一实体：以实体值本身存储，由 `Option::take` 真实转移，
/// 不通过 [`ItemId`] 间接引用。
#[derive(Debug, PartialEq)]
pub struct GoldenStaff {
    pub id: ItemId,
    pub name: &'static str,
}

/// 孙悟空本体的类型——唯一具有毫毛分身能力的实体。
///
/// 唐僧/猪八戒/沙僧/白龙马都没有 `clone_wukong` 方法：类型层面即
/// 禁止非悟空实体生成毫毛分身。
#[derive(Debug)]
pub struct SunWukong {
    pub id: CharacterId,
    pub name: &'static str,
    pub items: Option<ItemId>,
}

/// 孙悟空：本体唯一。毫毛分身是游戏内能力（由 [`SunWukong::clone_wukong`]
/// 表达），不是类型层面的 Clone —— Character 本身不实现 Clone。
pub fn sun_wukong() -> SunWukong {
    SunWukong {
        id: CharacterId::SUN_WUKONG,
        name: "孙悟空",
        items: Some(ItemId::JIN_GU_BANG),
    }
}

/// 孙悟空凭毫毛分身——唯一具有 Clone 能力的实体。
impl SunWukong {
    pub fn clone_wukong(&self) -> WukongClone {
        WukongClone {
            id: self.id,
            name: self.name,
        }
    }
}

/// 一个角色。
///
/// 关键约束：唐僧本体不实现 [`Clone`] 与 [`Copy`]——类型系统禁止任何
/// 代码执行 `let _ = tang.clone()`。`CharacterId` 可 Copy（仅作为身份标签），
/// 但本体不可复制。`WorldState` 中的 `pilgrims: Vec<CharacterId>` 通过
/// 所有权转移（push / retain / 删除）表示“谁持有唐僧”，而非引用计数。
///
/// 正向：合法导入与构造。
///
/// ```
/// use journey_to_the_west::world::{Character, sun_wukong};
/// let _tang = Character::tang_sanzang();
/// let _wukong = sun_wukong();
/// ```
///
/// 反向：Character 不得实现 Clone（compile_fail doctest —— cargo test --doc
/// 会真实链接当前 crate；若 Clone 被恢复，本 doctest 必然失败）。
///
/// ```compile_fail
/// use journey_to_the_west::world::Character;
/// let tang = Character::tang_sanzang();
/// let _clone = tang.clone();
/// ```
#[derive(Debug)]
pub struct Character {
    pub id: CharacterId,
    pub name: &'static str,
    pub kind: CharacterKind,
    pub status: CharacterStatus,
    /// 当前持有法宝（如悟空的金箍棒）。唯一实体，非 Clone。
    pub items: Option<ItemId>,
}

impl Character {
    /// 唐僧本体：不可 Clone / Copy，无法被凭空复制。
    /// 任何试图 `let _ = tang.clone()` 的行为都会在编译期被拒绝
    /// （通过类型系统与人类约定共同保证）。
    pub fn tang_sanzang() -> Self {
        Character {
            id: CharacterId::TANG_SANZANG,
            name: "唐僧",
            kind: CharacterKind::Human,
            status: CharacterStatus::Alive { faith: 100 },
            items: Some(ItemId::KASAYA),
        }
    }

    /// 猪八戒。
    pub fn zhu_bajie() -> Self {
        Character {
            id: CharacterId::ZHU_BAJIE,
            name: "猪八戒",
            kind: CharacterKind::PigDemon,
            status: CharacterStatus::Alive { faith: 80 },
            items: Some(ItemId::TIANYI_GARABAO),
        }
    }

    /// 沙悟净。
    pub fn sha_wujing() -> Self {
        Character {
            id: CharacterId::SHA_WUJING,
            name: "沙悟净",
            kind: CharacterKind::SandDemon,
            status: CharacterStatus::Alive { faith: 85 },
            items: None,
        }
    }

    /// 白龙马。
    pub fn white_dragon() -> Self {
        Character {
            id: CharacterId::WHITE_DRAGON,
            name: "白龙马",
            kind: CharacterKind::Dragon,
            status: CharacterStatus::Alive { faith: 90 },
            items: None,
        }
    }

    /// 唐僧被妖怪抓走——所有权转移：妖怪取得唐僧的所有权。
    /// 原持有者失去唐僧，不能继续“使用”唐僧（借用失效）。
    pub fn captured_by(&mut self, by: CharacterId) {
        self.status = CharacterStatus::Captured { by };
        // 唐僧被带走，袈裟等物品也可能被夺。
        self.items = None;
    }

    /// 唐僧脱困，所有权回归团队。
    pub fn rescued_by(&mut self, _by: CharacterId) {
        self.status = CharacterStatus::Alive {
            faith: self.faith_after_rescue(),
        };
        // 袈裟回归——唐僧本体不可丢失，实体整体归还。
        self.items = Some(ItemId::KASAYA);
    }

    /// 唐僧脱困回归自由身：恢复 Alive 状态并取回袈裟。
    pub fn rescue(&mut self) {
        self.status = CharacterStatus::Alive {
            faith: self.faith_after_rescue(),
        };
        // 袈裟回归——唐僧本体不可丢失，实体整体归还。
        self.items = Some(ItemId::KASAYA);
    }

    /// 由角色 ID 取名字（供错误消息、状态报告等只读场景使用）。
    ///
    /// 未知 ID 返回 "Unknown" —— 此函數只供只讀場景使用，不應對任何
    /// 非法 ID  panic，以避免在狀態報告中引發二次錯誤。
    pub fn name_of(id: CharacterId) -> &'static str {
        match id {
            CharacterId::TANG_SANZANG => "唐僧",
            CharacterId::SUN_WUKONG => "孙悟空",
            CharacterId::ZHU_BAJIE => "猪八戒",
            CharacterId::SHA_WUJING => "沙悟净",
            CharacterId::WHITE_DRAGON => "白龙马",
            CharacterId::GUANYIN => "观音",
            CharacterId::REZHI_BUDA => "揭谛",
            CharacterId::LAOMEI => "老母",
            CharacterId::TIANZUN => "天尊",
            CharacterId::RULAI => "如来",
            CharacterId::GOLDEN_KONG => "金刚",
            _ => "Unknown",
        }
    }

    fn faith_after_rescue(&self) -> u32 {
        match self.status {
            CharacterStatus::Alive { faith } => faith.saturating_sub(5),
            _ => 100,
        }
    }
}
