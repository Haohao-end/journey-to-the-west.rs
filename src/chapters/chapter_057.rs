//! 第五七回：真行者落伽山訴苦　假猴王水簾洞謄文
//!
//! 行者被逐，萬念俱灰，回見唐僧，反遭更甚之咒，乃嘆「和尚負了我心」，
//! 徑往南海落伽山普陀崖拜告觀音菩薩。菩薩嘆言：唐僧不久即有傷身之
//! 難，專待行者。行者只得皈依侍立。
//!
//! 唐僧獨坐路上，饑渴交煎；八戒、沙僧尋食取水不返。行者忽現，佯稱取
//! 得涼水，掄棒擊倒長老，搶走青氈包袱。八戒化齋歸，見師父昏絕，沙僧
//! 驚哭，扶起長老，方知行者復來。
//!
//! 沙僧往東勝神洲花果山水簾洞尋討，只見孫行者高坐石臺，朗誦通關文
//! 牒，言不保唐僧，願自向西天取經，送還東土，獨立功果，教南贍部洲人
//! 立其為祖。沙僧大怒，一杖打死偽造之猴精，被圍走脫，奔南海普陀崖求
//! 告菩薩。菩薩曰：行者已在此四日，何曾放歸花果山？命沙僧同往水簾洞
//! 辨真假。
use crate::world::sun_wukong;
use crate::world::{Character, CharacterId, WorldState};

/// 落伽山普陀崖——觀音菩薩道場，行者負笈往此告求。
const LUOGA_SHAN: &str = "落伽山";

/// 普陀崖——菩薩坐崖聽訴，行者哀告。
const PUTUO_YA: &str = "普陀崖";

/// 水簾洞——行者本洞，假行者在此謄文造偽，自稱上西方取經。
const SHUILIAN_DONG: &str = "水簾洞";

/// 假猴王——偽造唐僧、八戒、沙僧，謄文言不保唐僧，自往西天取經。
const FALSE_WUKONG: &str = "假猴王";

/// 沙僧打死猴精——水簾洞中偽沙僧，被沙僧一杖打死。
const SHA_KILLS_DECOY: &str = "沙僧打死偽猴精";

/// 菩薩斷言——行者已在普陀四日，未嘗放歸花果山。
const RULAI_SENTENCES_TRUTH: &str = "菩薩斷言真假";

/// 行者在普陀崖——假行者先到菩薩處，以巧語影瞞。
const WUKONG_AT_PUTUO: &str = "行者已在普陀崖四日";

/// 播放第五七回：真行者落伽山訴苦，假猴王水簾洞謄文。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 落伽山普陀崖——行者被逐，悲憤交集，往普陀崖叩菩薩而訴。
    // 菩薩嘆言唐僧不久有傷身之難，行者皈依侍立。
    if !state.locations.iter().any(|l| l.contains(LUOGA_SHAN)) {
        state.locations.push(LUOGA_SHAN.to_string());
    }
    if !state.locations.iter().any(|l| l.contains(PUTUO_YA)) {
        state.locations.push(PUTUO_YA.to_string());
    }
    state
        .knowledge
        .push(format!("{}往{}，跪告{}", "行者", LUOGA_SHAN, "觀音菩薩"));
    state
        .knowledge
        .push("行者被逐，更遭惡咒，心如死灰".to_string());
    state
        .knowledge
        .push("菩薩嘆言唐僧不久有傷身之難".to_string());

    // 唐僧獨困——八戒尋食、沙僧取水皆失，行者復返，佯獻涼水，
    // 掄棒打倒長老，搶走青氈包袱。
    state
        .knowledge
        .push("行者復返，打倒唐僧，搶去青氈包袱".to_string());
    state.knowledge.push("唐僧饑渴交煎，昏倒在地".to_string());

    // 沙僧往水簾洞尋討——行者高坐石臺，朗誦通關文牒，揚言自往西天
    // 取經，送還東土，立己為祖。
    state
        .knowledge
        .push(format!("{}往{}尋討", "沙僧", SHUILIAN_DONG));
    state
        .knowledge
        .push("行者謄文自稱向西天取經，獨立功果".to_string());
    state
        .knowledge
        .push("偽行者變作唐僧、八戒、沙僧".to_string());
    state.knowledge.push(format!("{}", SHA_KILLS_DECOY));
    state
        .knowledge
        .push("沙僧被圍，走脫奔普陀崖求告菩薩".to_string());

    // 菩薩斷言——行者在此四日，未曾放歸花果山，命沙僧同往水簾洞
    // 辨真假。
    state
        .knowledge
        .push(format!("{}斷言{}", "菩薩", WUKONG_AT_PUTUO));
    state.knowledge.push("命沙僧同往水簾洞辨真假".to_string());

    // 劫難簿：難辨獼猴之前奏。

    let _wukong = sun_wukong();
    let _bajie = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
    let _guanyin = CharacterId::GUANYIN;
}
