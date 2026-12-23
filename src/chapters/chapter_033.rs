//! 第三三回：外道迷真性　元神助本心
//!
//! 金角、銀角二魔王執念外道，欲以善術迷唐僧真心；卻不知正法
//! 自有元神護持。行者先以移山法被二魔困壓，幸得土地、山神、
//! 揭諦相助脫困；又變老道誑騙精細鬼、伶俐蟲，以裝天之術換得
//! 紫金紅葫蘆、羊脂玉淨瓶兩件寶貝。八戒、沙僧仍被縛於蓮花洞，
//! 唐僧危在旦夕。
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

/// 老道——行者變化誑騙二小妖之相。
const OLD_TAOIST: &str = "老道";

/// 裝天——行者以哪吒太子皂雕旗遮日月星辰，哄小妖以為真。
const ZHUANG_TIAN: &str = "裝天";

/// 哪吒太子——南天門助行者遮天顯聖。
const NEZHA: &str = "哪吒太子";

/// 皂雕旗——真武大帝處借來遮天之物。
const BLACK_FLAG: &str = "皂雕旗";

/// 移山法——二魔使五座大山壓行者之術。
const YISHAN_FORM: &str = "移山倒海法";

/// 釋迦牟尼——真如正法之祖。
const SAKYAMUNI: &str = "釋迦牟尼";

/// 播放第三三回：外道迷真性，元神助本心。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 八戒被錯拿——二魔見其是唐僧一路之人，不肯放，欲醃晒。
    state
        .knowledge
        .push("八戒被金角、銀角二魔錯拿，禁於蓮花洞淨水池".to_string());

    // 外道迷真——二魔變老道跌折雙腿，以慈悲試唐僧。
    state
        .knowledge
        .push("金角、銀角二魔變作老道，以慈悲相試唐僧".to_string());

    // 行者護持——唐僧、沙僧得行者清淨身法護衛，不被二魔攝去。
    state
        .knowledge
        .push("行者以清淨身法護持師父、沙僧，不被外道所迷".to_string());

    // 二魔遣山——三座大山壓住行者，幸土地、山神、揭諦相助，放行者出。
    state
        .knowledge
        .push("二魔遣三座大山壓行者，土地、山神、揭諦助其脫困".to_string());

    // 行者變老道——以裝天騙精細鬼、伶俐蟲，換得紫金紅葫蘆、羊脂玉淨瓶。
    state.knowledge.push(format!(
        "行者變老道，以{}騙{}、{}，換得{}、{}",
        ZHUANG_TIAN, XIFENGUI, LINGLICEHONG, RED_GOURD, WHITE_JADE_BOTTLE
    ));

    // 哪吒太子攜皂雕旗助行者遮天，方成「裝天」之戲。
    state
        .knowledge
        .push("哪吒太子攜皂雕旗遮日月星辰，助行者裝天".to_string());

    // 蓮花洞路過。
    if !state.locations.iter().any(|l| l.contains(LOTUS_CAVE)) {
        state.locations.push(LOTUS_CAVE.to_string());
    }

    // 劫難簿：蓮花洞高懸（第 25 難）。

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _sha = CharacterId::SHA_WUJING;
    let _tang = CharacterId::TANG_SANZANG;
    state.tribulations.push(TribulationId::of(26));
}
