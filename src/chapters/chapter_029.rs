//! 第二九回：脫難江流來國土　承恩八戒轉山林
//!
//! 八戒、沙僧大戰黃袍怪不分勝負，唐僧在波月洞中悲啼思兒，百花羞公
//! 主憐憫其困，假意應承，令其往西方捎書，國王必饒；唐僧脫難，公主
//! 以書付之。八戒、沙僧趕回尋師父，至寶塔下見洞門閉，白玉石板上鐫
//! 「碗子山波月洞」六字，知是妖精巢穴。黃袍怪出迎，八戒謊稱師父在
//! 家，黃袍怪遂釋唐僧，命其往西方，八戒、沙僧鼠竊逃回。
//!
//! 師徒行二百九十九里，至寶象國。唐僧朝見國王，獻公主家書。國王
//! 讀書大哭，文武百官莫不哀念；國王問誰能捉妖魔，無人敢應，遂請
//! 唐僧降妖。唐僧實言兩個徒弟，八戒自稱會降妖，於殿前賣弄三十六
//! 般變化，變大如开路神，又拱青天窟窿，國王賜御酒，八戒遂往波月
//! 洞擒妖。
//!
//! 八戒沙僧至洞前，八戒以九齒釘鈀築裂石門；黃袍怪出戰，八戒漸漸
//! 不濟，借口出恭溜入蒿草叢臥倒不發，沙僧措手不及被擒，四馬攢蹄
//! 綑住。
//!
//! 本章對應劫難簿「寶象國捎書」（第 22 難）——唐僧脫難捎書，八戒
//! 往花果山請行者，事在第三〇、三一回。
use crate::world::sun_wukong;
use crate::world::{Character, WorldState};
use crate::TribulationId;

/// 波月洞——黃袍怪巢穴，碗子山寶塔下。
const BOTE_DONG: &str = "波月洞";

/// 碗子山——波月洞所在之山。
const WANZI_MOUNTAIN: &str = "碗子山";

/// 百花羞——寶象國三公主，黃袍怪之妻。
const BAOHUA_XIU: &str = "百花羞";

/// 寶象國——公主故國，唐僧朝見國王之處。
const BOXIANG_GUO: &str = "寶象國";

/// 黃袍怪——波月洞妖魔，擒唐僧，與公主假意和解。
const HUANG_PAOGUAI: &str = "黃袍怪";

/// 九齒釘鈀——八戒之兵器。
const NINE_TOOTH_RAKE: &str = "九齒釘鈀";

/// 白骨夫人——黃袍怪舊識，白骨夫人。
const WHITE_BONE_DEMON: &str = "白骨夫人";

/// 播放第二九回：脫難江流來國土，承恩八戒轉山林。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 波月洞——碗子山寶塔下，黃袍怪巢穴。
    for place in [BOTE_DONG, WANZI_MOUNTAIN, BOXIANG_GUO].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 公主捎書——百花羞憐憫唐僧，假意應承，令其往西方捎書；唐僧得
    // 脫，公主以書付之。
    next.knowledge.push(format!(
        "{}憐憫{}，假意應承黃袍怪，令其往西方捎書；{}得脫，公主以書付之",
        BAOHUA_XIU, "唐僧", "唐僧"
    ));

    // 八戒沙僧尋師父——至波月洞，見洞門閉，白玉石板上鐫「碗子山
    // 波月洞」六字，知是妖精巢穴。
    next.knowledge.push(format!(
        "{}、{}至{}，見洞門閉，白玉石板上鐫「{}波月洞」六字，知是妖精巢穴",
        Character::zhu_bajie().name,
        Character::sha_wujing().name,
        WANZI_MOUNTAIN,
        WANZI_MOUNTAIN
    ));

    // 黃袍怪出迎——八戒謊稱師父在家，黃袍怪遂釋唐僧，命往西方；
    // 八戒、沙僧鼠竊逃回。
    next.knowledge.push(format!(
        "{}出迎，八戒謊稱師父在家，{}遂釋{}，命往西方；{}、{}鼠竊逃回",
        HUANG_PAOGUAI,
        HUANG_PAOGUAI,
        "唐僧",
        Character::zhu_bajie().name,
        Character::sha_wujing().name
    ));

    // 寶象國朝見——唐僧朝見國王，獻公主家書。國王讀書大哭，文武
    // 百官莫不哀念。
    next.knowledge.push(format!(
        "{}朝見{}國王，獻公主家書；國王讀書大哭，文武百官莫不哀念",
        "唐僧", BOXIANG_GUO
    ));

    // 八戒賣弄變化——國王問誰能降妖，八戒自稱會降妖，殿前賣弄
    // 三十六般變化，變大如开路神，又拱青天窟窿。
    next.knowledge.push(format!(
        "{}自稱會降妖，殿前賣弄三十六般變化，變大如开路神，又拱青天\
        窟窿，國王賜御酒",
        Character::zhu_bajie().name
    ));

    // 八戒築門——九齒釘鈀一築裂石門，黃袍怪出戰，八戒漸漸不濟，藉
    // 口出恭溜入蒿草叢臥倒不發，沙僧被擒，四馬攢蹄綑住。
    next.knowledge.push(format!(
        "{}以{}築裂石門，黃袍怪出戰，{}漸漸不濟，藉口出恭溜入蒿草叢\
        臥倒不發，{}被擒，四馬攢蹄綑住",
        Character::zhu_bajie().name,
        NINE_TOOTH_RAKE,
        Character::zhu_bajie().name,
        Character::sha_wujing().name
    ));

    // 劫難簿——「黑松林失散」（第 21 難）餘波；「寶象國捎書」（第
    // 22 難）至此了結。

    let _monkey = sun_wukong();
    let _pig = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    next.tribulations.push(TribulationId::of(21));
    next.tribulations.push(TribulationId::of(22));
}
