//! 第四四回：法身元運逢車力　心正妖邪度脊關
//!
//! 車迟國二十餘年敬道滅僧，三仙號稱虎力、鹿力、羊力大仙。
//! 行者變雲水全真入城，探知冤情；夜闖三清觀，假扮三清受用供養，
//! 以尿尿作聖水戲弄三仙。次日金鑾殿上，三藏護持關文，與三仙周旋。
//! 本章為三難之首「搬運車遲」，伏線於車迟國滅妖。

use crate::world::{CharacterId, TribulationId, WorldState};

/// 車迟國——敬道滅僧之國。
const CHECHI_STATE: &str = "車迟國";

/// 三清觀——三仙修齋之所。
const THREE_PURITIES_TEMPLE: &str = "三清觀";

/// 虎力大仙——車迟國第一國師。
const TIGER_IMMORTAL: &str = "虎力大仙";

/// 鹿力大仙——車迟國第二國師。
const DEER_IMMORTAL: &str = "鹿力大仙";

/// 羊力大仙——車迟國第三國師。
const SHEEP_IMMORTAL: &str = "羊力大仙";

/// 智淵寺——唐僧夜宿之所。
const ZHIYUAN_TEMPLE: &str = "智淵寺";

/// 五穀輪迴之所——三清觀廁所，三仙聖像被棄之地。
const GRAIN_CYCLE_SECRET: &str = "五穀輪迴之所";

/// 播放第四四回：法身元運逢車力，心正妖邪度脊關。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 車迟國敬道滅僧——三仙惑主，拆寺毀像。
    for place in [CHECHI_STATE, THREE_PURITIES_TEMPLE, ZHIYUAN_TEMPLE].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }
    next.knowledge
        .push("車迟國敬道滅僧，拆寺毀像，追僧度牒".to_string());

    // 行者變雲水全真入城——探知三仙惑君之事。
    next.knowledge
        .push("行者變雲水全真，入城探知三仙惑君滅僧之冤".to_string());

    // 夜闖三清觀——毀三清聖像，塞廁所，受用供養。
    next.knowledge
        .push("行者夜闖三清觀，假扮三清，毀聖像，塞五穀輪迴之所".to_string());

    // 尿作聖水——三仙誤飲臊尿，計謀敗露。
    next.knowledge
        .push("行者以尿作聖水，三仙誤飲，計敗".to_string());

    // 打殺兩道士——行者在城外以鐵棒懲治追打道士。
    next.knowledge
        .push("行者打死追打之二道士，惹出人命".to_string());

    // 劫難簿：搬運車遲（第 33 難）——此回起三難之端。
    let _karma33 = TribulationId::of(33);

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _tang = CharacterId::TANG_SANZANG;
}
