//! 第五六回：神狂誅草寇　道迷放心猿
//!
//! 師徒行過端午佳節，前遇高山，路遭強人攔截，長老被綑樹上。行者變
//! 作小和尚，以「德者本也、財者末也」之說騙取包袱，反遭藤杖痛打；掣出
//! 繡花針變作金箍棒，打殺二賊首，餘黨四散。歸來告曰「打出腦子」，長老
//! 令掘墳葬之，並焚香禱祝，教行者勿訟；行者反唇相譏：「玉帝認得我，天王
//! 隨得我」，三界五司無一不相知。
//!
//! 夜宿楊家莊，莊主七旬有四，獨子五日前結黨為盜。三更賊徒至門，莊
//! 主之子指認「冤家在我家裏也」，密告師徒夜遁。賊徒天明追及，行者再逞
//! 神通，盡殺其眾，斬其渠魁之首獻於長老。長老驚駭，念緊箍咒十數遍，
//! 逐行者而去。
use crate::world::sun_wukong;
use crate::world::{Character, WorldState};

/// 草寇——路劫僧侶的強人，二首領青臉獠牙、暴睛圜眼。
const CAOKOU: &str = "草寇";

/// 繡花針——行者藏針，幌一幌變作碗粗之棍。
const XIUHUAZHEN: &str = "繡花針";

/// 禱祝——長老祭冢祝文：冤有頭，債有主，切莫告我取經僧人。
const ZHUBU: &str = "禱祝";

/// 楊家莊——夜借宿處，莊主獨子恰為草寇一夥。
const YANGJIAZHUANG: &str = "楊家莊";

/// 唐僧令掘墓葬賊——「打出豆腐來了」之白骨。
const TANG_GRAVE_BURY: &str = "唐僧令掘墓葬賊";

/// 行者反唇——祭司祝文，斥三界五司皆相熟，無所懼也。
const WUKONG_DEFIANT: &str = "行者反唇譏諷三寶";

/// 楊老逆子——草寇渠魁，被行者斬首獻於唐僧。
const YANG_REBEL: &str = "楊老逆子";

/// 唐僧逐行者——緊箍咒十數遍，言「我不要你跟了，你回去罷」。
const TANG_REJECTS_WUKONG: &str = "唐僧念緊箍咒逐行者";

/// 播放第五六回：草寇攔路，行者打殺二首，楊莊復仇，师徒生嫌。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 草寇——端午佳節，高山下三十餘眾攔路，要「盤纏留下」；長老被綑高樹。
    if !state.locations.iter().any(|l| l.contains(CAOKOU)) {
        state.locations.push(CAOKOU.to_string());
    }
    state
        .knowledge
        .push("草寇攔路打劫，唐僧被綑樹上".to_string());

    // 行者騙財——小和尚假裝包袱裏有馬蹄金二十錠、粉面銀二三十錠，
    // 賊首信「德者本也，財者末也」，放長老者去，獨留行者。
    state
        .knowledge
        .push("行者以小和尚假相騙取草寇信任".to_string());
    state
        .knowledge
        .push("行者被草寇以藤杖打頭目七八下".to_string());

    // 金箍棒顯威——繡花針變碗粗之棍，插地不可動；再變七八丈長，
    // 一棒打死一賊，再棒打死二賊，餘眾四散奔逃。
    state
        .knowledge
        .push(format!("{}變作{}打死草寇二首", "行者", XIUHUAZHEN));
    state.knowledge.push("行者以金箍棒打殺草寇二首".to_string());

    // 葬骨——八戒掘坑三尺，下見石腳石根，以嘴拱成墳堆；
    // 長老焚香禱祝，教冤魂莫告取經僧人。
    state.knowledge.push(format!("{}令掘墓葬賊", "唐僧"));
    state.knowledge.push(format!("{}祝文祈冤魂勿告", "禱祝"));

    // 行者反唇——斥祭司祝文虛偽：「玉帝認得我，天王隨得我；
    // 二十八宿懼我，九曜星官怕我……五路猖神曾與我當後生」。
    state.knowledge.push(format!("{}", WUKONG_DEFIANT));

    // 楊家莊——莊主七旬有四，獨子五日前結黨為盜，正宿於此。
    if !state.locations.iter().any(|l| l.contains(YANGJIAZHUANG)) {
        state.locations.push(YANGJIAZHUANG.to_string());
    }
    state
        .knowledge
        .push(format!("{}莊主之子為{}", "楊家莊", YANG_REBEL));
    state
        .knowledge
        .push("老莊主夜半密報，放師徒遁出後門".to_string());

    // 復仇——賊徒天明追及，行者再逞神通，星落雲散，盡殺其眾，
    // 奪刀斬楊老逆子之首，提至唐僧馬前。
    state
        .knowledge
        .push("行者斬楊老逆子之首獻於唐僧".to_string());

    // 唐僧逐行者——驚駭墜馬，念緊箍咒十數遍，言「我不要你跟了，你回去罷」。
    state
        .knowledge
        .push(format!("{}念緊箍咒逐{}", "唐僧", "行者"));

    // 劫難簿：再貶心猿。

    let _wukong = sun_wukong();
    let _bajie = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
}
