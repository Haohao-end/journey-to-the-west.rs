//! 第三四回：魔王巧算困心猿　大聖騰那騙寶貝
//!
//! 二魔以金角、銀角之名施巧算：行者被三山困壓，沙僧、唐僧被攝入
//! 蓮花洞。行者借太白金星護身法脫困，潛至洞前，識破精細鬼、伶俐
//! 蟲攜紫金紅葫蘆、羊脂玉淨瓶前來捉拿。行者變作蓬萊山神仙，以
//! 「裝天」騙倆小妖換寶；又變作巴山虎、倚海龍，趕路途中一棍打死
//! 二妖，奪得寶貝，潛至蓮花洞。
//! 本章對應劫難：第二十五難「蓮花洞高懸」。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 蓮花洞——二魔巢穴。
const LOTUS_CAVE: &str = "蓮花洞";

/// 金角大王——太上老君看金爐童子，隨身紫金紅葫蘆。
const GOLDEN_HORN: &str = "金角大王";

/// 銀角大王——太上老君看銀爐童子，隨身羊脂玉淨瓶。
const SILVER_HORN: &str = "銀角大王";

/// 精細鬼——二魔手下小妖。
const XIFENGUI: &str = "精細鬼";

/// 伶俐蟲——二魔手下小妖。
const LINGLICEHONG: &str = "伶俐蟲";

/// 紫金紅葫蘆——金角大王寶貝，可裝千人。
const RED_GOURD: &str = "紫金紅葫蘆";

/// 羊脂玉淨瓶——銀角大王寶貝，可裝千人。
const WHITE_JADE_BOTTLE: &str = "羊脂玉淨瓶";

/// 巴山虎、倚海龍——二魔手下小妖。
const BASHANH: &str = "巴山虎";

/// 倚海龍——二魔手下小妖。
const YIHAILONG: &str = "倚海龍";

/// 九尾狐狸——壓龍洞老奶奶，二魔之祖母。
const NINE_TAIL_FOX: &str = "九尾狐狸";

/// 蓬萊山——太白金星護持之所。
const PENG_LAI_MOUNTAIN: &str = "蓬萊山";

/// 裝天——行者以哪吒太子皂雕旗遮日月星辰，哄小妖以為真。
const ZHUANG_TIAN: &str = "裝天";

/// 太白金星——護持行者脫三山之困。
const GOLDEN_SPARKLE: &str = "太白金星";

/// 金角、銀角——二魔以巧算捉唐僧。
const TWO_DEMONS: &str = "金角、銀角";

/// 播放第三四回：魔王巧算困心猿，大聖騰那騙寶貝。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 魔王巧算——行者被三山困壓，幸得太白金星現身護持，破山而出。
    state
        .knowledge
        .push("金角、銀角巧算困住行者，太白金星現身護其脫三山".to_string());

    // 唐僧、沙僧被攝——二魔攜紫金紅葫蘆、羊脂玉淨瓶，攝唐僧、沙僧入洞。
    state
        .knowledge
        .push("唐僧、沙僧被金角、銀角攝入蓮花洞".to_string());

    // 行者脫困——太白金星為其解縛，徑尋二魔。
    state
        .knowledge
        .push("行者得太白金星護持，脫三山困厄".to_string());

    // 行者遇精細鬼、伶俐蟲——倆小妖攜寶貝來捉行者。
    state
        .knowledge
        .push("行者途中遇精細鬼、伶俐蟲攜紫金紅葫蘆、羊脂玉淨瓶".to_string());

    // 行者變蓬萊山神仙——以「裝天」騙倆小妖換寶。
    state.knowledge.push(format!(
        "行者變蓬萊山神仙，以{}騙{}、{}換得{}、{}",
        ZHUANG_TIAN, XIFENGUI, LINGLICEHONG, RED_GOURD, WHITE_JADE_BOTTLE
    ));

    // 行者一棍打死二妖——奪寶貝，潛往蓮花洞。
    state
        .knowledge
        .push("行者一棍打死精細鬼、伶俐蟲，奪寶潛入蓮花洞".to_string());

    // 蓮花洞路過。
    if !state.locations.iter().any(|l| l.contains(LOTUS_CAVE)) {
        state.locations.push(LOTUS_CAVE.to_string());
    }

    // 劫難簿：蓮花洞高懸（第 25 難）。

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _sha = CharacterId::SHA_WUJING;
    let _tang = CharacterId::TANG_SANZANG;
    state.tribulations.push(TribulationId::of(27));
    state.tribulations.push(TribulationId::of(28));
}
