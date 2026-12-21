//! 第五四回：法性西來逢女國　心猿定計脫煙花
//!
//! 師徒至西梁女國，滿街皆婦女，迎陽驛驛丞奏王求親。女王願以一國之富
//! 招唐僧為夫，行者定計假親脫網：先允親事，請女王倒換關文、書押手字，
//! 又受金銀綾錦之賜而不受；待出城之後，施定身法縛住君臣，唐僧得脫，
//! 順大路直往西行。正欲遠遁，路傍忽閃一女魅，捲起旋風，攝唐僧而去，
//! 不知所往。

use crate::world::{Character, TribulationId, WorldState};

/// 西梁女國——國中盡是婦女，更無男子。
const XIOLIANG_NU_GUO: &str = "西梁女國";

/// 迎陽驛——驛丞所居，唐僧師徒投宿之處。
const YINGYANG_YI: &str = "迎陽驛";

/// 照胎泉——驛外驗胎之水，女子二十歲以上方敢飲子母河水。
const ZHAOTAI_QUAN: &str = "照胎泉";

/// 關文——大唐通關文牒，女王印御寶、書手字花押，唐僧得以通行。
const GUAN_WEN: &str = "關文";

/// 假親脫網——行者定計假意允親，實欲脫身。
const JIA_QIN_TUO_WANG: &str = "假親脫網";

/// 定身法——行者施法，令女王君臣皆不能動。
const DINGSHEN_FA: &str = "定身法";

/// 風月魔——路傍女魅，捲旋風攝唐僧而去。
const FENGYUE_MO: &str = "風月魔";

/// 播放第五四回：西梁女國，假親脫網，唐僧被風月魔攝去。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 西梁女國——滿街婦女，呼「人種來了」；驛丞奏女王求親。
    if !next.locations.iter().any(|l| l.contains(XIOLIANG_NU_GUO)) {
        next.locations.push(XIOLIANG_NU_GUO.to_string());
    }
    next.knowledge.push("西梁女國國中盡是婦女".to_string());

    // 迎陽驛——驛丞啟奏女王，女王夢見金屏生彩艷、玉鏡展光明，
    // 遂欲招唐僧為夫，太師作媒、驛丞主婚。
    if !next.locations.iter().any(|l| l.contains(YINGYANG_YI)) {
        next.locations.push(YINGYANG_YI.to_string());
    }
    next.knowledge.push("女王願以國之富招唐僧為夫".to_string());

    // 假親脫網——行者定計：先允親事，求倒換關文、書押手字，
    // 受饋不貪，出城施定身法縛住君臣，唐僧騎馬西遁。
    next.knowledge.push(format!("{}定計", "假親脫網"));
    next.knowledge.push("唐僧得以倒換關文通行".to_string());

    // 定身法——行者施法，女王君臣皆不能動，唐僧得脫。
    next.knowledge.push(format!("{}縛住君臣", "定身法"));

    // 風月魔——正欲遠遁，路傍一女子捲旋風攝唐僧而去，不知下落。
    next.knowledge.push(format!("{}攝唐僧而去", "風月魔"));

    // 劫難簿：西梁國留婚。
    let _karma = TribulationId::of(43);

    let _wukong = Character::sun_wukong();
    let _bajie = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
}
