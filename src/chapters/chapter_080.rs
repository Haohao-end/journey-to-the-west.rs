//! 第八〇回：女育阳求配偶　心猿护主识妖邪
//!
//! 唐僧师徒四众离比丘国，晓行夜住，又过春尽。行入高山峻岭，翻过一
//! 岭，忽见一片黑松大林，浓阴匝地，日月无光。唐僧心怯，行者持棒开
//! 路，直入松林。
//!
//! 行上半日，唐僧下马歇息，命行者去化斋。行者驾筋斗半空，忽见林南
//! 黑气上腾——正是妖邪作祟。原来那黑松林里一女子被强人绑在树上，
//! 上半截用葛藤缚住，下半截埋入土中，已绝饮食五日。那女子本非人类，
//! 乃修行多年的女怪，要等唐僧童身元阳，好与成亲，以图长生。
//!
//! 唐僧闻言，慈悲心起，教八戒解开绳索救她。行者自半空翻将回来，
//! 一把揪住八戒耳朵，道出那女子是妖精，专骗出家人。唐僧不依，反斥
//! 行者多事。行者道："师父救她性命，我倒落了不是。任你去救，只是
//! 莫要怨我。"唐僧道："猴头莫多话，等我和八戒救她去。"
//!
//! 那女子得自由，竟扭捏作态，要同往西行。八戒不肯驮，唐僧只好与她
//! 同路缓行，八戒牵马，沙僧挑担。行不到二三十里，天色向晚，见一座
//! 殿宇，原来是镇海禅林寺。唐僧入寺借宿，寺中却无僧人，廊房荒废，
//! 钟鼓倾颓。正在惊疑，忽有侍奉香火的道人自里面出来，方才知寺前
//! 是贼寇安歇，后寺方是真修之所。
//!
//! 唐僧叩问路程，寺中喇嘛僧出言冒犯，伸手捻脚摸鼻，唐僧羞惭。喇嘛
//! 得知唐僧是取经僧，慌忙引众小喇嘛出迎，设斋管待。唐僧正欲安歇，
//! 那喇嘛忽又出言无状。唐僧道："徒弟们，明日早早上路，莫在此
//! 惹祸。"于是师徒同宿。正是：
//! 黑松林里逢妖女，险被元阳丧道心。
use crate::world::sun_wukong;
use crate::world::{Character, WorldState};
use crate::TribulationId;

/// 黑松林——女怪所居，唐僧险遭厄难之处。
const HEI_SONG_LIN: &str = "黑松林";

/// 镇海禅林寺——师徒投宿之所。
const ZHENHAI_TEMPLE: &str = "鎮海禪林寺";

/// 喇嘛僧——寺中出言无状者。
const LAMA_MONK: &str = "喇嘛僧";

/// 播放第八〇回：女育阳求配偶，心猿护主识妖邪。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    assert_eq!(_chapter, 80);

    // 过黑松林——唐僧心怯，行者劈路而入。
    if !next.locations.iter().any(|l| l.contains(HEI_SONG_LIN)) {
        next.locations.push(HEI_SONG_LIN.to_string());
    }
    next.knowledge.push(format!(
        "唐僧师徒过{}，浓阴匝地，日月无光；唐僧心怯，行者持棒开路",
        HEI_SONG_LIN
    ));

    // 女怪求救——被强人绑于树上，上半截葛藤缚住，下半截埋土，
    // 绝食五日。唐僧慈悲，教八戒解缚。
    next.knowledge.push(format!(
        "{}中女怪求救：{}绑树，绝食五日；唐僧慈悲，教八戒解缚",
        HEI_SONG_LIN, "女怪"
    ));

    // 行者识破——翻觔斗回来揪住八戒，道破那女子是妖精，专骗出
    // 家人，骗食人肉。唐僧反斥行者多事。
    next.knowledge.push(format!(
        "行者翻觔斗回来，揪住八戒，道破{}是{}，专骗出家人",
        "女怪", "妖精"
    ));

    // 女怪随队——八戒不肯驮，唐僧与她同路缓行，八戒牵马。
    next.knowledge.push(format!(
        "女怪扭捏作态要随西行；八戒不肯驮，唐僧与{}同路缓行，\
        八戒牵马，沙僧挑担",
        "女怪"
    ));

    // 至镇海禅林寺——寺前荒废是贼寇安歇，后寺方是真修之所，
    // 寺中喇嘛僧出言无状，伸手捻脚摸鼻。
    if !next.locations.iter().any(|l| l.contains(ZHENHAI_TEMPLE)) {
        next.locations.push(ZHENHAI_TEMPLE.to_string());
    }
    next.knowledge.push(format!(
        "至{}，寺前廊房荒废，钟鼓倾颓，是贼寇安歇；后寺方是真修\
        之所，寺中{}出言无状",
        ZHENHAI_TEMPLE, LAMA_MONK
    ));

    // 唐僧安歇——次日早早上路，莫惹祸端。
    next.knowledge.push(format!(
        "唐僧教徒弟们明日早早上路，莫在{}惹祸",
        ZHENHAI_TEMPLE
    ));

    let _monkey = sun_wukong();
    let _pig = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
    let _tang = Character::tang_sanzang();
    next.tribulations.push(TribulationId::of(71));
}
