//! 第五五回：色邪淫戲唐三藏　性正修持不壞身
//!
//! 師徒離西梁女國，行至毒敵山琵琶洞，一夥蝎子精攝唐僧入洞，要強配道
//! 伴。三藏堅守清修，寧死不從，反遭綑綁；行者搗門救師，被蝎精尾上倒馬毒
//! 扎傷頭目，痛徹骨髓。路遇老母，原來觀音菩薩顯化，指示告請昴日星官。
//! 星官現大雄雞本相，一叫蝎精酥軟伏法，琵琶洞解，唐僧獲救。
use crate::world::sun_wukong;
use crate::world::{Character, WorldState};

/// 毒敵山琵琶洞——蝎子精所據，洞前石屏六字為記。
const PILPA_DONG: &str = "琵琶洞";

/// 倒馬毒——蝎子精尾上毒鉤，能扎傷修行者頭目，痛不可忍。
const DAOMADU: &str = "倒馬毒";

/// 昴日星官——居東天門光明宮，現大雄雞本相，能制服蝎精。
const MAORI_XINGGUAN: &str = "昴日星官";

/// 光明宮——昴日星官所居，在東天門外。
const GUANGMING_GONG: &str = "光明宮";

/// 唐僧被蝎子精攝入琵琶洞——三藏堅守清修，不為色誘所動。
const TANG_CAUGHT_XIEJING: &str = "唐僧被蝎子精攝入琵琶洞";

/// 行者被倒馬毒扎傷頭目——此毒連修煉成真之頭亦不能免。
const WUKONG_ZHONG_DAOMADU: &str = "行者被倒馬毒扎傷頭目";

/// 觀音顯化指示——蝎精乃雷音寺聽經之蝎，曾扎如來拇指，非菩薩近身可得。
const GUANYIN_REVEALS_XIEJING: &str = "觀音顯化指示蝎精本末";

/// 播放第五五回：蝎精色誘，三藏不壞，星官現形，琵琶洞解。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 毒敵山琵琶洞——石屏後的六字門楣，八戒欲以釘鈀築門，被行者止住。
    if !state.locations.iter().any(|l| l.contains(PILPA_DONG)) {
        state.locations.push(PILPA_DONG.to_string());
    }

    // 唐僧被攝——女怪分person肉餡、鄧沙餡兩盤麵食，要強唐僧做道伴；
    // 三藏寧死不從，衣不解帶、身未沾床，終被綑綁於房廊。
    state
        .knowledge
        .push(format!("{}被{}攝入{}", "唐僧", "蝎子精", PILPA_DONG));
    state
        .knowledge
        .push("唐僧堅守清修，不為色誘所動".to_string());
    state.knowledge.push("唐僧寧死不屈，被蝎精綑綁".to_string());

    // 倒馬毒——行者搗門反被尾鉤扎中，疼痛難禁，敗陣而走；
    // 八戒探路亦被扎嘴唇。此毒非刀斧所傷可比。
    state.knowledge.push(format!("{}使用{}", "蝎子精", DAOMADU));
    state.knowledge.push(format!("{}被{}扎傷", "行者", DAOMADU));
    state
        .knowledge
        .push("八戒探路亦被倒馬毒扎中嘴唇".to_string());

    // 觀音顯化——女怪原是雷音寺聽經之蝎，昔年如來手推，她懷恨以鉤扎
    // 如來拇指；菩薩示現魚籃之像，言己亦近她不得。
    state
        .knowledge
        .push(format!("{}指示告請{}", "觀音菩薩", MAORI_XINGGUAN));
    state
        .knowledge
        .push("蝎子精昔在雷音寺聽經，曾扎如來拇指".to_string());

    // 昴日星官——自光明宮而下，現大雄雞本相，連叫兩聲，蝎精酥軟伏法。
    if !state.locations.iter().any(|l| l.contains(GUANGMING_GONG)) {
        state.locations.push(GUANGMING_GONG.to_string());
    }
    state
        .knowledge
        .push(format!("{}現大雄雞本相，制服蝎精", MAORI_XINGGUAN));
    state
        .knowledge
        .push("琵琶洞解，唐僧獲救，群女得釋".to_string());

    // 劫難簿：琵琶洞受苦。

    let _wukong = sun_wukong();
    let _bajie = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
}
