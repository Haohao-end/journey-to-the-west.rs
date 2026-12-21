//! 第二七回：屍魔三戲唐三藏　聖僧恨逐美猴王
//!
//! 師徒別鎮元大仙上路，早見白虎嶺高山。唐僧肚饑，令悟空摘桃充饑。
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

use crate::world::{Character, TribulationId, WorldState};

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

/// 播放第二七回：屍魔三戲唐三藏，聖僧恨逐美猴王。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 白虎嶺——高山險峻，屍魔三戲唐僧之處。
    if !next.locations.iter().any(|l| l.contains(BAIHU_MOUNTAIN)) {
        next.locations.push(BAIHU_MOUNTAIN.to_string());
    }

    // 屍魔三戲——白骨夫人三番變化，欲食唐僧肉以長生。
    next.knowledge.push(format!(
        "{}三番變化，欲戲弄{}，食其肉以長生：一變村姑，再變老婦，\
        三變老公公",
        WHITE_BONE_DEMON, "唐僧"
    ));

    // 村姑送飯——村姑提青砂罐綠磁瓶送飯，行者掣棒當頭就打，妖精用
    // 「解屍法」遁去，留假屍首。
    next.knowledge.push(format!(
        "{}使{}遁去，唯留假屍首；{}以為行兇打死平人",
        WHITE_BONE_DEMON, SOLID_SHELL, "唐僧"
    ));

    // 老婦哭尋女——白骨夫人又變老婦哭尋女兒，行者舉棒又打，妖精再
    // 脫真而去。
    next.knowledge.push(format!(
        "{}又變老婦哭尋女，行者舉棒又打，妖精再脫真而去",
        WHITE_BONE_DEMON
    ));

    // 老公公誦經——白骨夫人變老公公誦經，行者請當坊土地、本處山神
    // 空中作證，一棒打死，現粉骷髏，脊梁有「白骨夫人」四字。
    next.knowledge.push(format!(
        "{}變老公公誦經，行者請當坊土地、本處山神空中作證，一棒打死，\
        現{}，脊梁留有「{}」四字",
        WHITE_BONE_DEMON, SKULL_HEAP, WHITE_BONE_DEMON
    ));

    // 唐僧怒逐——唐僧屢勸不從，怒念{}二十遍；八戒唆嘴，唐僧信之，
    // 再念咒，寫{}逐行者。
    next.knowledge.push(format!(
        "{}屢勸不從，怒念{}二十遍；八戒唆嘴，{}信之，再念咒，寫{}逐行者",
        "唐僧", HEADACHE_MANTRA, "唐僧", REJECTION_LETTER
    ));

    // 行者被逐——行者含淚叩別，縱筋斗雲徑回花果山水簾洞。
    next.knowledge.push(format!(
        "{}含淚叩別，縱筋斗雲徑回花果山水簾洞；{}遣散眾猴，自此獨守洞府",
        Character::sun_wukong().name,
        Character::sun_wukong().name
    ));

    // 劫難簿「貶退心猿」（第 20 難）——唐僧誤逐悟空。
    let _karma20 = TribulationId::of(20);

    let _monkey = Character::sun_wukong();
    let _pig = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
}
