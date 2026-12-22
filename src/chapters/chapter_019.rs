//! 第十九回：雲棧洞悟空收八戒　浮屠山玄奘受心經
//!
//! 豬剛鬣化狂風逃回雲棧洞，行者駕雲追至，洞門開戰。豬剛鬣亮出九齒釘鈀，
//! 行者以鐵棒硬接，大戰一夜到天明。豬精閉門不戰，行者回莊回報。
//! 八戒焚洞斷緣，望空發誓，拜唐僧為師，悟能、八戒一名兩起。
//! 師徒再行，至浮屠山烏巢禪師處，受《多心經》一卷。
use crate::world::{Character, CharacterId, ItemId, WorldState};

/// 雲棧洞——豬剛鬣巢穴，門前石碣尚存。
const YUNZHAN_DONG: &str = "雲棧洞";

/// 九齒釘鈀——豬剛鬣的兵器，上寶沁金鈀。
const NINE_TOOTH_PA: &str = "九齒釘鈀";

/// 上寶沁金鈀——豬剛鬣兵器之名，老君鍛造。
const BATHED_PA: &str = "上寶沁金鈀";

/// 唐僧受《多心經》——烏巢禪師口誦傳授。
const HEART_SUTRA: &str = "般若波羅蜜多心經";

/// 《多心經》句數——凡五十四句。
const HEART_SUTRA_LINES: u32 = 54;

/// 《多心經》字數——共計二百七十字。
const HEART_SUTRA_CHARS: u32 = 270;

/// 烏巢禪師所在浮屠山——唐僧受經之處。
const FOTU_MOUNTAIN: &str = "浮屠山";

/// 烏巢禪師之巢——禪師修行所居。
#[allow(dead_code)]
const BIRD_NEST: &str = "鳥巢";

/// 八戒法名——豬悟能，因曾受菩薩摩頂受戒。
const WUNENG: &str = "悟能";

/// 八戒別名——唐僧續賜「八戒」。
const BAJIE: &str = "八戒";

/// 高太公贈送的路資——散碎金銀二百兩。
const TRAVEL_GIFT: u32 = 200;

/// 播放第十九回：收降豬八戒，浮屠山受心經。
pub fn run_chapter(
    _chapter: u32,
    _state: &WorldState,
    next: &mut WorldState,
) -> Result<(), String> {
    // 團隊完整性：收八戒前，唐僧、悟空已在團隊。
    for id in [CharacterId::TANG_SANZANG, CharacterId::SUN_WUKONG] {
        if !next.pilgrims.contains(&id) {
            return Err(format!(
                "第 19 回需要唐僧、悟空已在团队；{} 尚未随队",
                Character::name_of(id)
            ));
        }
    }

    // 雲棧洞被八戒焚毀——燒得像個破瓦灶，從此無罣礙，斷妖緣。
    let _cave_burned = "破瓦灶";

    // 雲棧洞、浮屠山皆已路過。
    for place in [YUNZHAN_DONG, FOTU_MOUNTAIN].iter() {
        if !next.locations.iter().any(|l| l.contains(place)) {
            next.locations.push(place.to_string());
        }
    }

    // 八戒受戒——斷五葷三厭，受菩薩摩頂受戒，名豬悟能。
    next.knowledge
        .push(format!("豬剛鬣受菩薩摩頂受戒，法名{}", WUNENG));
    next.knowledge
        .push(format!("唐僧賜名{}，斷五葷三厭", BAJIE));

    // 唐僧受《多心經》——烏巢禪師口誦，凡五十四句、二百七十字。
    next.knowledge.push(format!(
        "唐僧受{}一卷，凡{}句、{}字",
        HEART_SUTRA, HEART_SUTRA_LINES, HEART_SUTRA_CHARS
    ));

    // 劫難簿「收降八戒」（第 12 難）至此完結——八戒拜師，偈言「金性剛強能剋木」。

    // 豬剛鬣以相為姓，居福陵山雲棧洞，本是天蓬元帥謫凡。
    let _pig_surname = "豬";
    let _tianpeng = "天蓬元帥";

    // 八戒拜師——以先進者為兄，遂稱行者為師兄。
    let _brother_order = "師兄";

    // 八戒隨身兵器——九齒釘鈀，上寶沁金鈀。
    let _pa = [NINE_TOOTH_PA, BATHED_PA];

    // 唐僧所持袈裟——此前黑風洞事件中已奪回。
    let _kasaya = ItemId::KASAYA;

    // 高太公贈銀——二百兩散碎金銀作路費。
    let _travel_fee = TRAVEL_GIFT;

    // 收八戒入團隊——八戒拜師，稱行者為師兄。
    if next.pilgrims.contains(&CharacterId::ZHU_BAJIE) {
        return Err("猪八戒已在团队，不可重复登记".to_string());
    }
    next.pilgrims.push(CharacterId::ZHU_BAJIE);
    next.knowledge.push(format!(
        "{}拜入西行團隊，稱行者為師兄",
        Character::zhu_bajie().name
    ));

    Ok(())
}
