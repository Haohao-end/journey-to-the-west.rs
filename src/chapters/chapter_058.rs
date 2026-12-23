//! 第五八回：二心攪亂大乾坤　一體難修真寂滅
//!
//! 假行者負金箍棒至靈山，欲取代唐僧師徒；真行者亦至，兩猴爭持，
//! 從靈山打到靈霄殿，天兵各顯神通而不能辨。李天王以照妖鏡照之，
//! 二猴皆有真像；閻君查生死簿，幽冥亦無假行者之名；地藏王菩薩令
//! 諦聽查勘，諦聽言神通無二，不能助力擒拿，只可道破本像。
//!
//! 如來金口示眾：六耳猕猴善聆人心，能知天下之事，故能假作行者
//! 模樣，擾亂大乘；非真行者也。喚「噤聲」，命孫悟空「還不降去」；
//! 悟空一棒打死六耳猕猴，二心既滅，真性乃存。唐僧師徒復行，迤邤
//! 向西。
use crate::world::{sun_wukong, Character, CharacterId, WorldState};

/// 靈山——如來道場，兩猴爭持於蓮台之前。
const LING_SHAN: &str = "靈山";

/// 靈霄殿——天庭寶殿，二猴打到此處，天兵圍守而不能擒。
const LINGXIAO_HALL: &str = "靈霄殿";

/// 森羅殿——閻君府衙，生死簿中無假行者之名。
const SENLUO_HALL: &str = "森羅殿";

/// 地藏王菩薩——道場在幽冥，令諦聽查勘。
const DI_ZANG_PUSA: &str = "地藏王菩薩";

/// 諦聽——地藏菩薩經案下伏獸，善察賢愚，言不能助力擒拿。
const DIDING: &str = "諦聽";

/// 六耳猕猴——善聆人心，假作行者之貌，謄文造偽。
const LIUERS_MIHOU: &str = "六耳猕猴";

/// 照妖鏡——李天王兵器，照物見形，然二猴皆有真像。
const ZHAOYAO_JING: &str = "照妖鏡";

/// 生死簿——幽冥所掌，查無假行者之名。
const SHENGSI_BUK: &str = "生死簿";

/// 真假美猴王——二心既亂，難以分清，直至靈山如來說破。
const ZHENJIA_MEIHOU: &str = "真假美猴王";

/// 如來說破——六耳猕猴善聆人心，能知天下之事；一棒打死，二心歸一。
const RULAI_REVEALS_TRUTH: &str = "如來說破六耳猕猴本末";

/// 二心滅——真性存，師徒團聚，復向西行。
const TWO_HEARTS_UNIFIED: &str = "二心既滅真性存";

/// 鬆箍兒咒——行者求褪金箍，如來命觀音送返，不得放歸。
const SONGGU_ZHOU: &str = "鬆箍兒咒";

/// 播放第五八回：真假美猴王爭持，如來說破，二心歸一。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 靈山——假行者負金箍棒至靈山，欲取代唐僧師徒，真行者亦至，
    // 兩猴爭持，一棒對一棒。
    if !state.locations.iter().any(|l| l.contains(LING_SHAN)) {
        state.locations.push(LING_SHAN.to_string());
    }
    state.knowledge.push(format!(
        "{}假行者負棒至{}，欲取代唐僧師徒",
        "假猴王", LING_SHAN
    ));
    state
        .knowledge
        .push("真行者亦至，兩猴爭持於如來之前".to_string());

    // 靈霄殿——天兵圍守，雷公電母、二十八宿齊出，皆不能辨、不能擒。
    if !state.locations.iter().any(|l| l.contains(LINGXIAO_HALL)) {
        state.locations.push(LINGXIAO_HALL.to_string());
    }
    state
        .knowledge
        .push("二猴打到靈霄殿，天兵圍守而不能擒".to_string());
    state
        .knowledge
        .push("李天王以照妖鏡照之，二猴皆有真像".to_string());

    // 森羅殿——陰君查生死簿，更無假行者之名；諦聽言神通無二，
    // 幽冥之神法力有限，不能助力擒拿。
    if !state.locations.iter().any(|l| l.contains(SENLUO_HALL)) {
        state.locations.push(SENLUO_HALL.to_string());
    }
    state
        .knowledge
        .push("陰君查生死簿，無假行者之名".to_string());
    state
        .knowledge
        .push(format!("{}言神通無二，不能擒拿", DIDING));

    // 照妖鏡——天鏡之下，真假難辨，蓋六耳猕猴善聆人心，能作人形。
    state
        .knowledge
        .push(format!("{}能聆人心，善作人形", LIUERS_MIHOU));

    // 如來說破——此猴乃天地靈猴，因擾亂大乘，假作行者之貌；
    // 喚「噤聲」，命悟空打之。悟空奮威一棒，六耳猕猴頓死。
    state
        .knowledge
        .push(format!("{}道破{}", RULAI_REVEALS_TRUTH, LIUERS_MIHOU));
    state
        .knowledge
        .push("六耳猕猴善聆人心，能知千里外之事".to_string());
    state.knowledge.push("孫悟空一棒打死六耳猕猴".to_string());

    // 行者求褪金箍——如來命觀音送返，不得放歸，功成當坐蓮臺。
    state
        .knowledge
        .push(format!("{}求褪{}", "行者", SONGGU_ZHOU));
    state.knowledge.push("如來命觀音送行者回唐僧處".to_string());

    // 二心歸一——真性存，唐僧師徒團聚，復向西行，迤邤不題。
    state.knowledge.push(format!("{}", TWO_HEARTS_UNIFIED));

    // 劫難簿：難辨獼猴。

    let _wukong = sun_wukong();
    let _bajie = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
    let _guanyin = CharacterId::GUANYIN;
}
