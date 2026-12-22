//! 第八五回：心猿妒木母　魔主計吞禪
//!
//! 師徒離欽法國，又見一座高山。唐僧憚險，行者道「佛在靈山莫遠求」，
//! 心淨則雷音不遠。正行處，忽起黑風怪霧，隱霧山折嶽連環洞中豹子精
//! 出而搦戰。八戒逞能迎敵，行者冷眼旁觀。妖精布下「分瓣梅花計」：
//! 千中選百、百中選十、十中選三，各變作大王的模樣，頂盔貫甲執杵，
//! 分伏三處，各戰一眾——先誘八戒上前，再以空心鈀戲之；及至行者、
//! 沙僧分頭攔截，妖精早已張開拿雲手，於半空中把唐僧一把撾去。
//! 禪心遭劫，唐僧被擄回洞，命將受蒸。
use crate::world::{Character, WorldState};

use crate::TribulationId;

/// 隱霧山——豹子精巢穴所在。
const YNW_MOUNTAIN: &str = "隱霧山";

/// 折嶽連環洞——南山豹子精老巢。
const ZHEUE_CAVER: &str = "折嶽連環洞";

/// 南山豹子精——以分瓣梅花計攝唐僧。
const LEOPARD_DEMON: &str = "南山豹子精";

/// 分瓣梅花計——妖精調開三眾、撾走唐僧之計。
const PLUM_BLOSSOM_TRAP: &str = "分瓣梅花計";

/// 空心鈀——行者假借癡，戲弄八戒。
const HOLLOW_PITCHFORK: &str = "空心鈀";

/// 播放第八五回：心猿妒木母，魔主計吞禪。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 隱霧山、折嶽連環洞。
    for place in [YNW_MOUNTAIN, ZHEUE_CAVER].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 豹子精以分瓣梅花計——三眾被調開，唐僧被撾去。
    next.knowledge.push(format!(
        "{}使出{}，調開{}、{}、{}三人；於半空中以拿雲手撾走唐僧",
        LEOPARD_DEMON, PLUM_BLOSSOM_TRAP, "心猿", "木母", "沙僧"
    ));

    // 八戒初戰遇挫，行者冷眼旁觀，心猿妒木母之意隱現。
    next.knowledge.push(format!(
        "{}逞能先戰，中{}計，被調開；{}冷眼旁觀，後乃出手",
        "木母", PLUM_BLOSSOM_TRAP, "心猿"
    ));

    // 唐僧被擄，禪心遭劫——命將受蒸。
    next.knowledge.push(format!(
        "{}把唐僧擄回{}，命小妖燒火準備蒸齋",
        LEOPARD_DEMON, ZHEUE_CAVER
    ));

    // 劫難簿——隱霧山遇魔（第七十一難）。

    // 唐僧被困，三眾失散——救援將在第八六回展開。
    let _tang = Character::tang_sanzang();
    let _ = _tang;
    next.tribulations.push(TribulationId::of(78));
}
