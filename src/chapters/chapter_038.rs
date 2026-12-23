//! 第三八回：嬰兒問母知邪正　金木參玄見假真
//!
//! 烏雞國王太子夜半潛入後宰門，親問正宮娘娘：三年前夫妻宮闈
//! 之事，與後三年恩愛有無冷暖。娘娘淚下，道出三年之前溫又暖、
//! 三年之後冷如冰之隱情；太子取出國王遺表白玉珪，娘娘认得是
//! 國王當年執掌之寶，淚如雨下，知父王已遇害，命太子速請唐僧
//! 降妖。次日，行者使山神、土地招聚走獸飛禽，捻就筋，置於四十
//! 里路上，令軍士擒獲，太子持以為賀，遂與行者定計。夜半，
//! 行者與八戒潛入王城，掘開御花園八角琉璃井，捞出國王屍首。
//! 八戒背屍歸寺，唐僧見之，慘然傷悼。行者言陽世即能醫活，
//! 唐僧念緊箍咒，行者苦求，許以陽世醫之。
//! 本章對應劫難：第三十二難「黑河沉沒」、第三十三難「搬運車遲」。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 寶林寺——唐僧夜宿之處。
const BAOLIN_TEMPLE: &str = "寶林寺";

/// 烏雞國王——被全真謀害，投八角琉璃井三載。
const WUJI_GUOWANG: &str = "烏雞國王";

/// 鬼王——烏雞國王鬼魂，夜遊神所引。
const GHOST_KING: &str = "鬼王";

/// 夜遊神——引鬼王入寺之天神。
const YEYOU_SHEN: &str = "夜遊神";

/// 全真——鍾南山道人，呼風喚雨、點石成金，篡奪王位。
const QUANZHEN: &str = "全真";

/// 八角琉璃井——烏雞國御花園井，國王被推落之處。
const BAJIAO_LIULI_WELL: &str = "八角琉璃井";

/// 井龍王——水晶宮井中之主，以定顏珠定住國王屍首。
const WELL_DRAGON_KING: &str = "井龍王";

/// 定顏珠——井龍王所持，使屍首不壞。
const DINGYAN_PEARL: &str = "定顏珠";

/// 白玉珪——國王執玉圭，留與太子作記。
const WHITE_JADE_GUI: &str = "白玉珪";

/// 紅金漆匣——唐僧盛白玉珪之匣，內藏行者所變小和尚。
const RED_GOLD_LACQUER_BOX: &str = "紅金漆匣";

/// 太子——烏雞國儲君。
const PRINCE: &str = "太子";

/// 立帝貨——行者所變寶貝之名，知過去未來。
const LI_DI_HUO: &str = "立帝貨";

/// 正宮娘娘——國王正妻，太子的母親。
const EMPRESS: &str = "正宮娘娘";

/// 九轉還魂丹——太上老君煉就，可救三年之死者。
const NINE_TURN_SOUL_PILL: &str = "九轉還魂丹";

/// 播放第三八回：嬰兒問母知邪正，金木參玄見假真。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 太子問母——太子夜半潛入宮中，親問正宮娘娘三年之事。
    state
        .knowledge
        .push("太子夜半潛入宮中，親問正宮娘娘三年之事".to_string());

    // 娘娘淚下——道出三年之前溫又暖、三年之後冷如冰。
    state
        .knowledge
        .push("正宮娘娘淚下，道出三年冷暖之隱情".to_string());

    // 白玉珪認真——太子取出國王遺表白玉珪，娘娘認得，淚如雨下。
    state
        .knowledge
        .push("太子取出白玉珪，娘娘認得是國王當年所執，知父王遇害".to_string());

    // 行者使法聚獸——山神、土地招聚走獸飛禽，捻就筋，置於四十里路。
    state
        .knowledge
        .push("行者使山神、土地招聚走獸飛禽，捻就筋置於四十里路".to_string());

    // 太子持以為賀——太子持獸筋歸，與行者定計，夜半潛入王城。
    state
        .knowledge
        .push("太子持筋歸，行者與八戒夜半潛入王城".to_string());

    // 掘井撈屍——御花園八角琉璃井，捞出國王屍首，八戒背歸寺。
    state
        .knowledge
        .push("行者、八戒掘開八角琉璃井，捞出國王屍首，八戒背歸寺".to_string());

    // 唐僧慘悼——唐僧見國王屍首，慘然傷悼，哭出眼淚。
    state
        .knowledge
        .push("唐僧見國王屍首，慘然傷悼，淚如雨下".to_string());

    // 行者許醫——行者言陽世即能醫活，唐僧念緊箍咒，行者苦求許諾。
    state
        .knowledge
        .push("行者許以陽世醫活國王，唐僧念緊箍咒，行者苦求".to_string());

    // 寶林寺路過。
    if !state.locations.iter().any(|l| l.contains(BAOLIN_TEMPLE)) {
        state.locations.push(BAOLIN_TEMPLE.to_string());
    }

    // 劫難簿：黑河沉沒（第 32 難）、搬運車遲（第 33 難）。

    let _monkey = CharacterId::SUN_WUKONG;
    let _pig = CharacterId::ZHU_BAJIE;
    let _sha = CharacterId::SHA_WUJING;
    let _tang = CharacterId::TANG_SANZANG;
    state.tribulations.push(TribulationId::of(32));
}
