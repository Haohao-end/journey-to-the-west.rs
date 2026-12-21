//! 第二六回：孫悟空三島求方　觀世音甘泉活樹
//!
//! 鎮元大仙縛唐僧師徒，行者應承醫活大樹，三日期限：三日內求得活樹
//! 之方，大仙以兄弟子相敬；逾期，唐僧念緊箍兒咒。行者縱筋斗雲遍遊
//! 蓬萊、方丈、瀛洲三島十洲，訪三星、東方朔、九老，皆無活樹之方。
//!
//! 最後躬身普陀，拜觀音菩薩。菩薩示甘露水善治仙樹靈苗：當日太上老
//! 君賭勝，拔菩薩楊柳枝入丹爐炙焦，菩薩插瓶中，一晝夜復得青枝綠葉。
//! 行者信受，菩薩親至五莊觀，以甘露滴手心符字，教以玉器舀甘泉，扶
//! 樹澆灌，霎時根皮相合，葉長芽生，枝青果出——三十三枚人參果，較前
//! 多一。
//!
//! 鎮元大仙大喜，與行者結為兄弟，設人參果會謝勞。師徒四人喜歡，天
//! 晚歇宿。
//!
//! 本章對應劫難簿「難活人參」（第 19 難）至此完結。

use crate::world::{Character, TribulationId, WorldState};

/// 三島——蓬萊、方丈、瀛洲，海上仙山。
const THREE_ISLANDS: &str = "三島";

/// 蓬萊——仙人所居，三星對弈之地。
const PENG_LAI: &str = "蓬萊";

/// 方丈——太元宮府，東方朔所居。
const FANG_ZHANG: &str = "方丈";

/// 瀛洲——九老聚宴之地。
const YING_ZHOU: &str = "瀛洲";

/// 東方朔——方丈仙山神仙，東方帝君座下。
const DONG_FANG_SHUO: &str = "東方朔";

/// 九老——瀛洲九位老仙。
const NINE_ELDERS: &str = "九老";

/// 甘露水——觀音淨瓶底甘露，善治仙樹靈苗。
const SWEET_SPRING: &str = "甘露水";

/// 楊柳枝——觀音菩薩所用，蘸甘露畫符，救活參天靈根。
const WILLOW_BRANCH: &str = "楊柳枝";

/// 活樹之法——甘露滴手心符字，玉器舀泉，扶樹澆灌。
const TREE_CURE: &str = "活樹之法";

/// 播放第二六回：孫悟空三島求方，觀世音甘泉活樹。
pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 行者三島求方——遍遊蓬萊、方丈、瀛洲，訪三星、東方朔、九老，
    // 皆云仙木靈根無方可活。
    next.knowledge.push(format!(
        "{}縱筋斗雲遍遊{}蓬萊、方丈、瀛洲三島，訪三星、{}、{}，皆云\
        仙木靈根無方可活",
        Character::sun_wukong().name,
        THREE_ISLANDS,
        DONG_FANG_SHUO,
        NINE_ELDERS
    ));

    // 行者苦求——三日之限已迫，唐僧怒念緊箍兒咒，行者志心朝禮普陀。
    next.knowledge.push(format!(
        "{}苦求三日之限，唐僧怒念{}，行者志心朝禮普陀拜菩薩",
        Character::sun_wukong().name,
        "緊箍兒咒"
    ));

    // 菩薩甘露——淨瓶底甘露水善治仙樹靈苗；昔太上老君賭勝，拔菩薩
    // 楊柳枝入爐炙焦，菩薩插瓶中一晝夜復得青枝綠葉。
    next.knowledge.push(format!(
        "{}示「{}」善治仙樹靈苗，昔太上老君賭勝，拔{}入丹爐炙焦，菩薩\
        插瓶中一晝夜復得青枝綠葉",
        "觀音菩薩", SWEET_SPRING, WILLOW_BRANCH
    ));

    // 甘泉活樹——菩薩親臨五莊觀，以甘露滴手心符字，教玉器舀泉，扶
    // 樹澆灌，霎時根皮相合，葉長芽生，枝青果出，增至二十三枚。
    next.knowledge.push(format!(
        "{}親至五莊觀，以{}蘸{}畫符滴行者手心，教玉器舀泉扶樹澆灌，\
        霎時根皮相合，葉長芽生，枝青果出，增至二十三枚",
        "觀音菩薩", SWEET_SPRING, WILLOW_BRANCH
    ));

    // 鎮元大仙結拜——大仙大喜，與行者結為兄弟，設人參果會謝勞；師徒
    // 四人喜歡歇宿。
    next.knowledge.push(format!(
        "{}大喜，與{}結為兄弟，設人參果會謝勞；師徒四人喜歡，天晚歇宿",
        "鎮元大仙",
        Character::sun_wukong().name
    ));

    // 劫難簿「難活人參」（第 19 難）——至此完結：靈根重活，師徒再行。
    let _karma19 = TribulationId::of(19);

    let _monkey = Character::sun_wukong();
    let _pig = Character::zhu_bajie();
    let _sha = Character::sha_wujing();
}
