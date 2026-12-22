//! 第三〇回：邪魔侵正法　意馬憶心猿
//!
//! 黃袍怪盤問百花羞公主是否修書，公主求情；沙僧被縛，直言公主之書
//! 乃唐僧被脅時所寫，國王大哭，黃袍怪遂與公主和解。
//!
//! 黃袍怪化俊俏文人入寶象國認親，國王識作三駙馬。國王命現本相，
//! 黃袍怪以黑眼定身法噴唐僧，唐僧真身隱去，變作斑斕猛虎。群臣亂砍
//! 不能傷，虎被鎖朝房鐵籠。黃袍怪夜宴宮娥，現形咬琵琶女，滿殿驚亂。
//!
//! 白龍馬聞師父變虎，化龍入殿，變宮娥斟酒「逼水法」，舞刀戲妖，
//! 銀安殿大戰八九回合，被黃袍怪以滿堂紅擊中後腿，遁御水河，回館驛
//! 伏槽。馬首吐人言，哭告八戒：師父變虎，請其回花果山請大師兄。
//!
//! 八戒赴花果山，見行者聚群妖稱萬歲，遂溜入猴群被尋出；八戒謊稱
//! 師父想念，行者怒而不信；二人同上山看景，吃果品，行者最終拒
//! 行，留語「既趕退了，再莫想我」。八戒罵猴歸去，行者大怒，叫
//! 「拿將來」，八戒被眾猴擒獲。
//!
//! 本章對應劫難簿「金鑾殿變虎」（第 23 難）。
use crate::world::{Character, WorldState};
use crate::TribulationId;

/// 百花羞——寶象國三公主，黃袍怪之妻。
const BAOHUA_XIU: &str = "百花羞";

/// 寶象國——國王朝堂，唐僧變虎之處。
const BOXIANG_GUO: &str = "寶象國";

/// 黃袍怪——化俊俏文人認親，黑眼定身法變唐僧為虎。
const HUANG_PAOGUAI: &str = "黃袍怪";

/// 三駙馬——黃袍怪假冒寶象國三駙馬之名。
const THIRD_CONSORT: &str = "三駙馬";

/// 黑眼定身法——黃袍怪噴水變虎之術。
const BLACK_EYE_STUNNING_MANTRA: &str = "黑眼定身法";

/// 斑斕猛虎——唐僧所變之形。
const TIGER_FORM: &str = "斑斕猛虎";

/// 猛虎——唐僧被妖術所變之形。
const TIGER: &str = "猛虎";

/// 朝房鐵籠——唐僧被鎖之處。
const TIGER_CAGE: &str = "朝房鐵籠";

/// 銀安殿——黃袍怪宴宮娥之處。
const YINIAN_HALL: &str = "銀安殿";

/// 宮娥——黃袍怪夜宴宮娥，現形咬琵琶女。
const PALACE_MAIDENS: &str = "宮娥";

/// 白龍馬——西海龍王三太子，化龍救師父。
const WHITE_DRAGON: &str = "白龍馬";

/// 御水河——白龍馬遁逃之處。
const YUSHUI_RIVER: &str = "御水河";

/// 花果山——八戒請行者之處。
const HUAGUO_MOUNTAIN: &str = "花果山";

/// 齊天大聖——行者自封。
const GIANT_HEAVEN_SAGE: &str = "齊天大聖";

/// 播放第三〇回：邪魔侵正法，意馬憶心猿。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 寶象國——黃袍怪認親朝堂，唐僧變虎。
    for place in [BOXIANG_GUO, HUAGUO_MOUNTAIN].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 公主求情——黃袍怪盤問公主修書之事，公主求情，沙僧直言之。
    next.knowledge.push(format!(
        "{}為黃袍怪盤問修書之事，{}求情，沙僧直言之，黃袍怪遂和解",
        BAOHUA_XIU, "沙僧"
    ));

    // 黃袍怪認親——化俊俏文人入寶象國認親，國王識作{}。
    next.knowledge.push(format!(
        "{}化俊俏文人入{}認親，國王識作{}",
        HUANG_PAOGUAI, BOXIANG_GUO, THIRD_CONSORT
    ));

    // 黑眼定身法——黃袍怪噴水變唐僧為{}，群臣亂砍不能傷，虎被鎖{}。
    next.knowledge.push(format!(
        "{}用{}噴{}，使{}真身隱去，變作{}；群臣亂砍不能傷，虎被鎖{}",
        HUANG_PAOGUAI, BLACK_EYE_STUNNING_MANTRA, "唐僧", "唐僧", TIGER_FORM, TIGER_CAGE
    ));

    // 黃袍怪夜宴——宴宮娥，現形咬琵琶女，滿殿驚亂。
    next.knowledge.push(format!(
        "{}夜宴{}，現形咬琵琶女，滿殿驚亂",
        HUANG_PAOGUAI, PALACE_MAIDENS
    ));

    // 白龍馬救師父——化龍入殿，變宮娥斟酒「逼水法」，舞刀戲妖，銀安
    // 殿大戰，被满堂红擊中後腿，遁御水河，回館驛伏槽。
    next.knowledge.push(format!(
        "{}化龍入{}，變宮娥斟酒「逼水法」，舞刀戲妖，銀安殿大戰，被{}\
        擊中後腿，遁{}，回館驛伏槽",
        WHITE_DRAGON, YINIAN_HALL, "滿堂紅", YUSHUI_RIVER
    ));

    // 意馬心猿——白龍馬吐人言，哭告八戒師父變虎，請其回花果山請大
    // 師兄孫悟空。
    next.knowledge.push(format!(
        "{}吐人言，哭告八戒：師父變{}，請其回{}請{}孫悟空",
        WHITE_DRAGON,
        TIGER,
        HUAGUO_MOUNTAIN,
        Character::sun_wukong().name
    ));

    // 八戒請行者——赴花果山，見{}聚群妖稱萬歲；謊稱師父想念，行者
    // 拒行，留語「既趕退了，再莫想我」；八戒罵猴歸去，被眾猴擒獲。
    next.knowledge.push(format!(
        "{}赴{}，見{}聚群妖稱「{}」；謊稱師父想念，{}拒行，留語「既\
        趕退了，再莫想我」；八戒罵猴歸去，被眾猴擒獲",
        Character::zhu_bajie().name,
        HUAGUO_MOUNTAIN,
        Character::sun_wukong().name,
        GIANT_HEAVEN_SAGE,
        Character::sun_wukong().name
    ));

    // 劫難簿「金鑾殿變虎」（第 23 難）——唐僧脫虎形之難伏筆，在第三
    // 一回以紫金缽盂水退虎氣而了結。

    let _monkey = Character::sun_wukong();
    let _pig = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
    next.tribulations.push(TribulationId::of(23));
}
