//! 第一回：靈根育孕源流出　心性修持大道生
//!
//! 东胜神洲，花果山，仙石育猴。石猴出世，目运金光，惊动天地；
//! 探水帘洞，群猴拜王；寿元将尽，飘洋过海，至西牛贺洲拜须菩提祖师，
//! 得名孙悟空，学得长生妙道、七十二变、筋斗云；后龙宫借宝，
//! 得如意金箍棒，定海神针归于其手。
//!
//! 本章确立西游世界的两条核心法则：
//! 1. 唐僧不可 Clone / Copy —— 其唯一性由类型约束保证；
//! 2. 万物自有来处 —— 金箍棒来自龙宫（所有权可转移），
//!    孙悟空来自仙石（天地所钟，非人力可造）。
use crate::world::{sun_wukong, Character, Tribulation, TribulationId, WorldState};

/// 仙石——受天真地秀、日精月华，孕出一石卵，见风化作石猴。
const PILLAR_STONE: &str = "仙石";

/// 水帘洞——石猴探得，群猴称王之处。
const WATER_CAVE: &str = "水帘洞";

/// 灵台方寸山，斜月三星洞——须菩提祖师所在。
const MASTER_MOUNTAIN: &str = "灵台方寸山";

/// 播放第一回：建立世界秩序，奠定取经之缘起。
pub fn run_chapter(chapter: u32, _state: &WorldState, next: &mut WorldState) {
    assert_eq!(chapter, 1);

    // ---------- 仙石育猴 ----------
    // 仙石受天真地秀、日精月华，内育仙胎。一日迸裂，产一石卵，
    // 见风化作石猴。石猴目运两道金光，射冲斗府，惊动玉帝。
    let _stone = PILLAR_STONE;
    // 石猴得天地钟灵，其本体唯一，后文由 CharacterId::SUN_WUKONG 引用。
    let _stone_monkey = sun_wukong();

    // ---------- 水帘洞 ----------
    let _water_cave = WATER_CAVE;
    let _king_title = "美猴王";

    // ---------- 寻仙 ----------
    let _ocean = "东海";
    let _years_ask = 10_u32;

    // ---------- 拜师 ----------
    let _mountain = MASTER_MOUNTAIN;
    let _master = "须菩提祖师";
    let _dharma_name = "悟空";
    // 悟空在斜月三星洞修行，所学功果登记进世界状态。
    let _skills = (72u32, 108_000_u32);
    for entry in ["长生妙道", "地煞七十二变", "筋斗云"] {
        if !next.knowledge.iter().any(|k| k == entry) {
            next.knowledge.push(entry.to_string());
        }
    }
    if !next.locations.iter().any(|l| l.contains(MASTER_MOUNTAIN)) {
        next.locations.push(MASTER_MOUNTAIN.to_string());
    }

    // ---------- 唐僧不可 Clone / Copy ----------
    let _cannot_clone_tang = { true };

    // ---------- 劫难簿 ----------
    let _first_karma = TribulationId::of(1);
    let _ = Tribulation::canonical_list();

    // ---------- 唐僧本体 ----------
    let _tang = Character::tang_sanzang();
    let _ = _cannot_clone_tang;
}
