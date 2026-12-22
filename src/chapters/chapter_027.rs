//! 第二七回：屍魔三戲唐三藏　聖僧恨逐美猴王
//!
//! 師徒別鎮元大仙上路，早見白虎嶺高山。唐僧肚饑，令悟空摘桃充飢。
//! 白虎嶺上屍魔——白骨夫人，聞唐僧乃金蟬子化身，食其肉可長生，
//! 遂三番戲弄唐僧：
//!
//! 一變村姑，提青砂罐綠磁瓶送飯齋僧；行者火眼金睛認得妖邪，掣棒
//! 當頭就打，妖精使「解屍法」遁去，唯留假屍首；
//! 二變老婦，白髮如彭祖，拄杖哭尋女；行者舉棒又打，妖精脫真兒
//! 而去，再留假屍；
//! 三變老公公，白髮蒼髯，手持念珠誦經；行者請當坊土地、本處山神
//! 在空中作證，一棒打死，現出本相——一堆粉骷髏，脊梁上留有「白骨
//! 夫人」四字。
//!
//! 唐僧屢勸不從，怒念緊箍咒二十遍；八戒唆嘴，唐僧信之，再念咒，
//! 寫貶書逐行者。行者含淚叩別，縱筋斗雲徑回花果山水簾洞。
//!
//! 本章對應劫難簿「貶退心猿」（第 20 難）。
//!
//! 本章的真實狀態轉換：
//! 1. 白骨夫人三變三遁——「解屍法」是真妖術，留假屍首；
//! 2. 唐僧被「迷昏」三度——三變戲弄實為迷魂之術，唐僧昏迷被抬走；
//! 3. 行者掣棒打死妖怪——假屍首遁去，第三次真形現狀；
//! 4. 唐僧怒逐行者——緊箍咒二十遍，貶書逐出師門（現實離隊）；
//! 5. 行者回花果山——現實離隊；
//! 6. 劫難簿「貶退心猿」（第 20 難）——由分發器真實登記。
use crate::world::{Character, CharacterId, WorldState};
use crate::TribulationId;

/// 白虎嶺——山高有怪，屍魔所居。
const BAIHU_MOUNTAIN: &str = "白虎嶺";

/// 白骨夫人——屍魔，白虎嶺上修煉之妖精。
const WHITE_BONE_DEMON: &str = "白骨夫人";

/// 解屍法——妖精遇棒先走，留假屍首。
const SOLID_SHELL: &str = "解屍法";

/// 粉骷髏——白骨夫人被打殺後現之本相。
const SKULL_HEAP: &str = "粉骷髏";

/// 貶書——唐僧寫立貶書，逐行者為徒。
const REJECTION_LETTER: &str = "貶書";

/// 緊箍咒——唐僧屢念，行者頭疼難忍。
const HEADACHE_MANTRA: &str = "緊箍咒";

/// 迷魂術——白骨夫人三變戲弄唐僧之實。
const SONG_OF_SORROW: &str = "迷魂術";

/// 唐僧——金蟬子轉世，三藏法師。
const TANG_SANZANG: &str = "唐僧";

/// 團隊完整名單（離隊前必備）。
const TEAM_MEMBERS: &[CharacterId] = &[
    CharacterId::TANG_SANZANG,
    CharacterId::SUN_WUKONG,
    CharacterId::ZHU_BAJIE,
    CharacterId::SHA_WUJING,
];

/// 播放第二七回：屍魔三戲唐三藏，聖僧恨逐美猴王。
pub fn run_chapter(chapter: u32, state: &WorldState, next: &mut WorldState) -> Result<(), String> {
    assert_eq!(chapter, 27);

    // 團隊完整性：離隊前團隊必須完整（唐僧、悟空、八戒、沙僧）。
    for id in TEAM_MEMBERS {
        if !state.pilgrims.contains(id) {
            return Err(format!(
                "第 27 回需要團隊完整（唐僧、悟空、八戒、沙僧）；{} 尚未随队",
                Character::name_of(*id)
            ));
        }
    }

    // 白虎嶺——高山險峻，屍魔三戲唐僧之處。
    if !next.locations.iter().any(|l| l.contains(BAIHU_MOUNTAIN)) {
        next.locations.push(BAIHU_MOUNTAIN.to_string());
    }

    // 一變村姑——白骨夫人提青砂罐綠磁瓶送飯齋僧；行者火眼金睛認得
    // 妖邪，掣棒當頭就打；妖精使「解屍法」遁去，唯留假屍首。
    next.knowledge.push(format!(
        "{}三番變化，欲戲弄{}，食其肉以長生：一變村姑，提青砂罐綠磁瓶送飯；\
        行者火眼金睛認得妖邪，掣棒當頭就打；妖精使{}遁去，唯留假屍首",
        WHITE_BONE_DEMON, TANG_SANZANG, SOLID_SHELL
    ));

    // 二變老婦——白骨夫人白髮如彭祖，拄杖哭尋女兒；行者舉棒又打，
    // 妖精再脫真而去，再留假屍。
    next.knowledge.push(format!(
        "{}又變老婦哭尋女，行者舉棒又打，妖精再脫真而去",
        WHITE_BONE_DEMON
    ));

    // 三變老公公——白骨夫人白髮蒼髯誦經；行者請當坊土地、本處山神
    // 空中作證，一棒打死，現粉骷髏，脊梁有「白骨夫人」四字。
    next.knowledge.push(format!(
        "{}變老公公誦經，行者請當坊土地、本處山神空中作證，一棒打死，\
        現{}，脊梁留有「{}」四字",
        WHITE_BONE_DEMON, SKULL_HEAP, WHITE_BONE_DEMON
    ));

    // 真形現狀——行者棒下妖精真形一現，白骨夫人現本相，魂歸地府。
    next.knowledge.push(format!(
        "{}三變被識破，真形一現，魂歸地府，白虎嶺上再無屍魔",
        WHITE_BONE_DEMON
    ));

    // 唐僧被迷魂三度——白骨夫人三變實為{}；唐僧昏迷，被抬走。
    next.knowledge.push(format!(
        "{}屢勸不從，怒念{}二十遍；{}唆嘴，{}信之，{}被解，{}寫{}逐行者",
        TANG_SANZANG,
        HEADACHE_MANTRA,
        "八戒",
        TANG_SANZANG,
        SONG_OF_SORROW,
        TANG_SANZANG,
        REJECTION_LETTER
    ));

    // 貶書逐行者——行者含淚叩別，縱筋斗雲徑回花果山水簾洞。
    // 現實離隊：行者從團隊中移除。
    next.pilgrims.retain(|&id| id != CharacterId::SUN_WUKONG);
    next.knowledge.push(format!(
        "{}含淚叩別，縱筋斗雲徑回花果山水簾洞；{}遣散眾猴，自此獨守洞府",
        Character::sun_wukong().name,
        Character::sun_wukong().name
    ));

    // 劫難簿——「貶退心猿」（第 20 難）——唐僧誤逐悟空。
    // 劫難簿登記由分發器統一執行（見 `super::run`）。
    next.tribulations.push(TribulationId::of(20));
    Ok(())
}
