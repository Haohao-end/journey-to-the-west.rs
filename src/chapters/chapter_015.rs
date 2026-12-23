//! 第十五回：蛇盤山諸神暗佑　鷹愁澗意馬收韁
//!
//! 唐僧、行者西行，至蛇盤山鷹愁澗，遙聞水聲。忽間，一條白龍
//! 推波掀浪，躍出崖山，一口吞了唐僧的白馬。行者驚走，白馬盡失。
//! 行者登高一望，不見馬蹤，急得唐僧淚下。行者揚言尋龍索馬，
//! 駕雲四顧，終無濟事，又回視唐僧，再遭斥責。
//!
//! 正焦灼之際，空中諸神現身——觀音菩薩差來的六丁六甲、
//! 五方揭諦、四值功曹、護教伽藍，各各輪值護法。金頭揭諦自任晝夜
//! 不離左右。行者遂與惡龍大戰，那龍翻江攪海，力軟筋麻，潜逃不出。
//! 行者又請山神土地得知此龍乃觀音菩薩所遣，前來等候取經人，
//! 只因饑餓吞了白馬。
//!
//! 金頭揭諦自往南海請菩薩親臨。菩薩現出救苦原身，乘祥光而至，
//! 喚行者上前。行者不依，菩薩道出這孽龍原系西海敖閏之子，
//! 因縱火燒了殿上明珠，忤逆犯天條，菩薩親奏玉帝討下，
//! 教他與唐僧做個腳力。行者不肯善罷，菩薩遂摘龍項下明珠，
//! 以甘露拂體，喝聲「變」，龍即變回原來的馬匹毛片。
//!
//! 行者揪著龍馬頂鬃，攜回唐僧。菩薩又教行者將楊柳枝摘三片，
//! 吹口仙氣，化做三根救命毫毛，授以隨機應變之法。行者遂領
//! 白馬回，菩薩乘祥光回南海。唐僧在鷹愁澗畔望南禮拜。
//!
//! 白馬無鞍轡，幸有里社祠廟祝——實乃落伽山山神土地奉菩薩之命，
//! 送鞍轡、挽手兒至此。唐僧連拜不盡，山神隱形而去，
//! 只留半空言語：「聖僧，多簡慢你。」唐僧滾鞍下馬，望空禮拜。
//!
//! 至次日，白馬得鞍轡，师徒再出發，一路向西。
use crate::world::{CharacterId, WorldState};

use crate::TribulationId;

/// 蛇盤山——鷹愁澗所在，白龍馬化形之地。
const SNAKE_MOUNTAIN: &str = "蛇盤山";

/// 鷹愁澗——白龍吞馬之處，唐僧失馬之厄。
const EAGLE_SORROW_STREAM: &str = "鷹愁澗";

/// 白龍馬——西海敖閏之子，觀音菩薩所遣，等候取經人。
const WHITE_DRAGON: &str = "白龍馬";

/// 觀音菩薩——現救苦原身，使白龍化馬，授行者救命毫毛。
const GUANYIN_BODHISATTVA: &str = "觀音菩薩";

/// 金頭揭諦——五方揭諦之一，晝夜護持唐僧。
const JIN_TOU_JIE_DI: &str = "金頭揭諦";

/// 三根救命毫毛——觀音菩薩所授，隨機應變之寶。
const LIFE_SAVING_HAIRS: &str = "三根救命毫毛";

/// 鞍轡挽手——落伽山山神土地奉菩薩之命所贈。
const HORSE_TACK: &str = "鞍轡挽手";

/// 播放第十五回：白龍馬化形，收白馬，得救毫毛。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 蛇盤山、鷹愁澗——師徒至此，白龍吞馬。
    for place in [SNAKE_MOUNTAIN, EAGLE_SORROW_STREAM].iter() {
        if !state.locations.iter().any(|l| l.contains(place)) {
            state.locations.push(place.to_string());
        }
    }

    // 白龍吞馬——唐僧失馬，心灰意冷。
    state.knowledge.push("白龍在鷹愁澗吞食唐僧白馬".to_string());

    // 五方揭諦晝夜護持——眾神暗佑。
    state.knowledge.push("揭諦護持唐僧，眾神暗佑".to_string());

    // 觀音菩薩現救苦原身，遣揭諦往請。
    state
        .knowledge
        .push("菩薩現救苦原身，乘祥光至鷹愁澗".to_string());

    // 白龍馬乃西海敖閏之子，奉菩薩之命等候取經人。
    state
        .knowledge
        .push("白龍馬乃西海敖閏之子，奉菩薩之命等候取經人".to_string());

    // 白龍馬化形——唐僧重新得馬，鞍轡齊全。
    state
        .knowledge
        .push("白龍化白馬，得菩薩甘露拂體，鞍轡齊全".to_string());

    // 三根救命毫毛——行者隨身法寶。
    state
        .knowledge
        .push("行者受三根救命毫毛，可隨機應變".to_string());

    // 落伽山山神送鞍轡挽手，山神土地護持。
    state
        .knowledge
        .push("山神土地奉菩薩之命贈鞍轡挽手".to_string());

    // 唐僧望南禮拜——感菩薩之恩。
    state.knowledge.push("唐僧望南禮拜，感菩薩恩".to_string());

    // 劫難簿：陡澗換馬（第 9 難）——鷹愁澗白龍吞馬。

    let _dragon = CharacterId::WHITE_DRAGON;
    let _tang = CharacterId::TANG_SANZANG;
    let _monkey = CharacterId::SUN_WUKONG;
    state.tribulations.push(TribulationId::of(10));
}
