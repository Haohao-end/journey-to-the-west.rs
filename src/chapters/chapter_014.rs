//! 第十四回：心猿歸正　六賊無蹤
//!
//! 劉伯欽送唐僧至兩界山，忽聞山腳下一聲「師父來也」，乃五行山下
//! 石匣中老猿——五百年前大鬧天宮之齊天大聖，今被壓在此山。唐僧
//! 依猴言，上山揭去如來金字壓帖，悟空脫身而出，拜唐僧為師。
//! 唐僧見其形貌如小頭陀，與之起混名，稱為「行者」。
//! 悟空拔毫毛變化牛耳尖刀，剥虎皮縫製遮羞，又示金箍棒真形，
//! 唐僧暗喜。
//!
//! 行路至傍晚，路傍莊院，行者因「五百年不曾洗浴」請老莊客燒湯，
//! 又借針線，換上白布直裰，圍虎皮裙——行者衣裝由此而定。
//! 次日清晨，师徒離莊上路。忽遇六个剪徑強徒，自稱「眼看喜、
//! 耳聽怒、鼻嗅愛、舌嘗思、意欲、身本憂」六賊，行者一棍殄滅，
//! 奪其衣物盤纏。唐僧責其傷生，行者不服，使性縱身回東洋大海，
//! 入水晶宮找龍王討茶。龍王以「圯橋三進履」張良事諷之，
//! 行者慚而返。行至南海，觀音菩薩喚其「趕早回去，莫錯過念頭」，
//! 行者遂回。
//!
//! 唐僧路旁枯坐，行者現形。老母——觀音所化——持綿布直裰、嵌金花帽
//! 相贈，暗授「定心真言」，又名「緊箍兒咒」。唐僧教行者戴上，
//! 行者初念咒頭痛，久之金箍生根，再不敢違。行者以真言降服心猿，
//! 自此「心猿歸正」，執鞭護唐僧西行。
//!
//! 六賊殲滅，名為「六賊無蹤」——眼、耳、鼻、舌、身、意六根之賊，
//! 盡數掃卻，正合「心猿歸正」之義。
use crate::world::sun_wukong;
use crate::world::{CharacterId, WorldState};
use crate::TribulationId;

/// 五行山——又名兩界山，悟空被如來佛祖壓服五百年之處。
const FIVE_ELEMENTS_MOUNTAIN: &str = "五行山";

/// 如來佛祖金字壓帖——揭帖則神猴出。
const BUDDHAS_INSCRIPTION: &str = "如來佛祖金字壓帖";

/// 齊天大聖——五百年前大鬧天宮，今脫困為唐僧之徒。
const GREAT_SAGE: &str = "齊天大聖";

/// 行者——唐僧與悟空所起之混名。
const XINGZHE: &str = "行者";

/// 金箍棒——天河鎮底神珍鐵，如意金箍棒。
const GOLDEN_BULLET_STAFF: &str = "如意金箍棒";

/// 六賊——眼、耳、鼻、舌、身、意，剪徑之強徒。
const SIX_THIEVES: &str = "六賊";

/// 定心真言——觀音菩薩所授緊箍兒咒。
const CALM_MIND_MANTRA: &str = "定心真言";

/// 緊箍兒——金箍，咒則緊勒，降伏心猿。
const TIGHT_BAND: &str = "緊箍兒";

/// 觀音菩薩所化老母——授唐僧衣帽真言。
const GUANYIN_AS_MOTHER: &str = "觀音菩薩";

/// 唐僧與悟空——師徒相從，西行取經。
const MASTER_AND_DISCIPLE: &str = "唐僧與悟空";

/// 播放第十四回：收悟空為徒，六賊殲滅，心猿歸正。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) -> Result<(), String> {
    // 團隊完整性：收悟空前，唐僧已在團隊。
    if !state.pilgrims.contains(&CharacterId::TANG_SANZANG) {
        return Err("第 14 回需要唐僧已在团队".to_string());
    }

    // 揭去如來佛祖金字壓帖——神猴脫困，拜唐僧為師。
    state
        .knowledge
        .push("揭去如來佛祖金字壓帖，悟空脫五行山，拜唐僧為師".to_string());

    // 唐僧賜名「行者」——混名由此而定。
    state.knowledge.push("唐僧賜混名「行者」".to_string());

    // 五行山、兩界山——此地一別，師徒西行。
    if !state
        .locations
        .iter()
        .any(|l| l.contains(FIVE_ELEMENTS_MOUNTAIN))
    {
        state.locations.push(FIVE_ELEMENTS_MOUNTAIN.to_string());
    }

    // 金箍棒——天河鎮底神珍鐵，如意金箍棒。
    state.knowledge.push("悟空持如意金箍棒".to_string());

    // 六賊殲滅——眼、耳、鼻、舌、身、意六賊，皆被行者一棍打殺。
    state.knowledge.push("行者殲滅六賊".to_string());
    state.knowledge.push(format!(
        "六賊者，{}、{}、{}、{}、{}、{}也",
        "眼看喜", "耳聽怒", "鼻嗅愛", "舌嘗思", "意欲", "身本憂"
    ));

    // 行者負氣回龍宮——老龍王以張良「圯橋三進履」諷之。
    state
        .knowledge
        .push("行者回龍宮，老龍王以圯橋三進履諷之".to_string());

    // 觀音菩薩喚回行者——「趕早去，莫錯過念頭」。
    state
        .knowledge
        .push("觀音菩薩喚行者速回，莫錯過念頭".to_string());

    // 觀音菩薩顯化老母——授綿布直裰、嵌金花帽，及「定心真言」。
    state
        .knowledge
        .push("觀音菩薩顯化老母，授唐僧密語緊箍咒".to_string());

    // 緊箍兒——金箍生根，再不可拔。
    state
        .knowledge
        .push("行者戴緊箍兒，咒起金箍生根".to_string());

    // 心猿歸正——行者執鞭護唐僧，從此西行不輟。
    state.knowledge.push("心猿歸正，行者護唐僧西行".to_string());

    // 劫難簿：兩界山頭（第 8 難），此回以 CharacterId 記錄。

    let _monkey = CharacterId::SUN_WUKONG;
    let _tang = CharacterId::TANG_SANZANG;

    // 收悟空入團隊——行者執鞭護唐僧，自此師徒西行。
    if state.pilgrims.contains(&CharacterId::SUN_WUKONG) {
        return Err("孙悟空已在团队，不可重复登记".to_string());
    }
    state.pilgrims.push(CharacterId::SUN_WUKONG);
    state
        .knowledge
        .push(format!("{}加入西行团队，执鞭护唐僧西行", sun_wukong().name));

    state.tribulations.push(TribulationId::of(8));
    state.tribulations.push(TribulationId::of(9));
    Ok(())
}
