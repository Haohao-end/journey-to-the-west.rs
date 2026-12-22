//! 第七三回：情因舊恨生災毒　心主遭魔幸破光
//!
//! 唐僧師徒至黃花觀，觀主迎入。原是盤絲洞蜘蛛精結拜的哥哥，
//! 與七女共謀毒害唐僧。行者識破毒茶，將鍾摔碎，與觀主相鬥。
//! 七女吐出絲繩，搭起天篷，将行者罩住，行者脫身。
//! 觀主脫去皂袍，兩脅下現千隻眼，放出金光，將悟空罩住。
//! 行者變穿山甲，從地底鑽出二十餘里。黎山老姆化孝婦，指點
//! 紫雲山千花洞毘藍婆菩薩。菩薩以昴日星官眼中煉成的繡花針，
//! 破除金光，收服蜈蚣精，又以解毒丹救了唐僧三人。
use crate::world::WorldState;

use crate::TribulationId;

const HUANG_HUA_GUAN: &str = "黃花觀";
const ZI_YUN_SHAN: &str = "紫雲山";
const QIAN_HUA_DONG: &str = "千花洞";
const PI_LAN_BO: &str = "毘藍婆菩薩";
const MAO_RI_XING_GUAN: &str = "昴日星官";

pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 第七十三回：情因舊恨生災毒，心主遭魔幸破光。
    assert_eq!(_chapter, 73);

    // 劫難簿：第六十難，多目遭傷。

    // 唐僧師徒路過黃花觀，觀主相邀入內。
    next.locations.push(HUANG_HUA_GUAN.to_string());
    next.knowledge.push(HUANG_HUA_GUAN.to_string());

    // 觀主是蜘蛛精的哥哥，七女從後院來投，哭訴前仇。
    next.knowledge.push("蜘蛛精".to_string());

    // 觀主以山中百鳥糞煉成的毒藥，塗在茶鍾上。
    // 行者眼乖，見鍾中有兩個黑棗，知是毒茶，將鍾摔碎。
    next.knowledge.push("毒茶".to_string());

    // 行者掄棒追打，七女吐絲成帳，將行者罩住。
    // 行者翻身打出天篷，與觀主大戰六十合。
    next.knowledge.push("絲帳罩天".to_string());

    // 觀主脫袍見本相：兩脅下千隻眼，金光耀眼。
    next.knowledge.push("千眼".to_string());

    // 行者被金光罩住，進退兩難，變穿山甲鑽地而出。
    let _pangolin = "穿山甲";
    next.knowledge.push("穿山甲".to_string());

    // 行者悲切間，忽見一婦人哭拜，乃是黎山老姆假扮。
    // 老姆指點紫雲山千花洞毘藍婆菩薩可破金光。
    next.knowledge.push("黎山老姆".to_string());
    next.locations.push(ZI_YUN_SHAN.to_string());
    next.knowledge.push(QIAN_HUA_DONG.to_string());
    next.knowledge.push(PI_LAN_BO.to_string());

    // 毘藍婆菩薩以昴日星官眼中煉成的繡花針，破除金光。
    next.knowledge.push(MAO_RI_XING_GUAN.to_string());
    next.knowledge.push("繡花針".to_string());

    // 觀主本相是一條七尺長的大蜈蚣精。菩薩收之而去。
    next.knowledge.push("蜈蚣精".to_string());
    next.knowledge.push("蜈蚣精".to_string());

    // 行者以解毒丹救了唐僧三人。唐僧師徒重整行裝西去。
    next.knowledge.push("解毒丹".to_string());
    next.locations.push(HUANG_HUA_GUAN.to_string());
    next.tribulations.push(TribulationId::of(63));
}
