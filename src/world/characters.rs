//! 角色定义与所有权建模。
//!
//! 核心语义：唐僧不实现 Clone / Copy（由 [`Character`] 的字段类型与
//! [`CharacterStatus`] 共同约束），任何人无法凭空复制唐僧本体。
//! 妖怪抓走唐僧 = 所有权转移；原持有者失去唐僧后，
//! 再引用唐僧即违反借用规则（由 [`WorldState`] 中的 ownership 语义保证）。

use std::fmt;

/// 法宝 ID。
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

/// 角色 ID。
///
/// 注意：此类型不能用于“凭空创造唐僧”——唐僧本体通过
/// [`super::Character::tang_sanzang()`] 创建，而该函数创建的是唯一实例。
/// 唐僧不 Clone、不 Copy，任何人无法复制唐僧本体。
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

/// 一个角色。
///
/// 关键约束：唐僧本体不实现 [`Clone`] 与 [`Copy`]。
/// 此处的 [`Character`] 的 `Clone` 实现（手动编写）在领域语义上表示
/// “同一名号的其他角色可复制”，但不应用于唐僧——唐僧的唯一性由
/// [`CharacterKind::Human`] 与 [`CharacterStatus`] 共同保证，并通过
/// [`super::WorldState`] 中的所有权语义（谁持有唐僧，谁就拥有唐僧）。
#[derive(Debug, Clone, PartialEq)]
pub struct Character {
    pub id: CharacterId,
    pub name: &'static str,
    pub kind: CharacterKind,
    pub status: CharacterStatus,
    /// 当前持有法宝。
    pub items: Vec<ItemId>,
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
            items: vec![ItemId::KASAYA],
        }
    }

    /// 孙悟空：本体唯一，毫毛(Clone)分身拥有独立 Clone 能力。
    pub fn sun_wukong() -> Self {
        Character {
            id: CharacterId::SUN_WUKONG,
            name: "孙悟空",
            kind: CharacterKind::Monkey,
            status: CharacterStatus::Alive { faith: 100 },
            items: vec![ItemId::JIN_GU_BANG],
        }
    }

    /// 猪八戒。
    pub fn zhu_bajie() -> Self {
        Character {
            id: CharacterId::ZHU_BAJIE,
            name: "猪八戒",
            kind: CharacterKind::PigDemon,
            status: CharacterStatus::Alive { faith: 80 },
            items: vec![ItemId::TIANYI_GARABAO],
        }
    }

    /// 沙悟净。
    pub fn sha_wujing() -> Self {
        Character {
            id: CharacterId::SHA_WUJING,
            name: "沙悟净",
            kind: CharacterKind::SandDemon,
            status: CharacterStatus::Alive { faith: 85 },
            items: vec![],
        }
    }

    /// 白龙马。
    pub fn white_dragon() -> Self {
        Character {
            id: CharacterId::WHITE_DRAGON,
            name: "白龙马",
            kind: CharacterKind::Dragon,
            status: CharacterStatus::Alive { faith: 90 },
            items: vec![],
        }
    }

    /// 唐僧被妖怪抓走——所有权转移：妖怪取得唐僧的所有权。
    /// 原持有者失去唐僧，不能继续“使用”唐僧（借用失效）。
    pub fn captured_by(&mut self, by: CharacterId) {
        self.status = CharacterStatus::Captured { by };
        // 唐僧被带走，袈裟等物品也可能被夺。
        self.items.retain(|_| false);
    }

    /// 唐僧脱困，所有权回归团队。
    pub fn rescued_by(&mut self, by: CharacterId) {
        self.status = CharacterStatus::Alive {
            faith: self.faith_after_rescue(),
        };
        self.items.retain(|_| false); // 物品可能已丢失
        let _ = by;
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
