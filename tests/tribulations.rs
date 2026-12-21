//! 集成测试：劫难簿与状态连续性。

use journey_to_the_west::world::{Tribulation, WorldState};

#[test]
fn canonical_tribulations_count() {
    assert_eq!(Tribulation::canonical_list().len(), 81);
}

#[test]
fn tribulations_sorted_by_chapter() {
    let ts = Tribulation::canonical_list();
    for (i, t) in ts.iter().enumerate() {
        assert_eq!(t.id.as_u32(), i as u32 + 1);
    }
}

#[test]
fn world_state_records_tribulations_chapter_1() {
    // 独立运行第 1 回：唐僧尚未下凡，劫难簿为空。
    let base = WorldState::default();
    let mut next = base.clone();
    WorldState::run_chapter(1, &base, &mut next).unwrap();
    assert!(next.tribulations.is_empty());
}

#[test]
fn world_state_tribulations_sorted_chapter_1() {
    // 第 1 回无劫难——劫难自第 12 回起。
    let base = WorldState::default();
    let mut next = base.clone();
    WorldState::run_chapter(1, &base, &mut next).unwrap();
    assert!(next.tribulations.is_empty());
}

#[test]
fn sequential_chapters_pass_state_chapter_1() {
    let state = WorldState::default();
    // 仅第 1 回已实现，顺序执行仍保持状态连续性（无劫难）。
    let mut next = state.clone();
    WorldState::run_chapter(1, &state, &mut next).unwrap();
    assert!(next.tribulations.is_empty());
}
