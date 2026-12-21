//! 第七五回：心猿鑽透陰陽體　魔王還歸大道真
//!
//! 行者變小鑽風混入獅駝洞，見三魔高坐，中間青毛獅子，左手黃牙
//! 老象，右手雲程萬里鵬。三魔信以為真，卻被小鵬認出笑臉露餡，
//! 將行者四馬攢蹄綑住。三魔喚起陰陽二氣寶瓶，三十六人按天罡數
//! 抬出，揭蓋將行者吸入瓶中。行者忍著煙火蛇虺，拔菩薩救命毫毛，
//! 化為金剛鑽、竹弓、綿繩，鑽透瓶底而出。
//! 行者返身搗毀山門小妖，回見唐僧。三魔見行者來叫戰，老魔願打
//! 三刀放唐僧過路。行者銅頭鐵腦，任其砍斫，老魔一刀劈成兩半，
//! 行者打個滾變出兩個身子。老魔求打一拳，行者收身湊上，一棍打
//! 去。老魔張口便吞，卻把行者吞入腹中。

use crate::world::{TribulationId, WorldState};

pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState) {
    // 第七十五回：心猿鑽透陰陽體，魔王還歸大道真。
    assert_eq!(_chapter, 75);

    // 劫難簿：第六十二難，怪分三色。
    let _karma = TribulationId::of(62);
    let _ = _karma;

    // 獅駝洞三魔高坐，中間青毛獅子，左手黃牙老象，右手雲程萬里鵬。
    next.knowledge.push("青毛獅子".to_string());
    next.knowledge.push("黃牙老象".to_string());
    next.knowledge.push("雲程萬里鵬".to_string());

    // 行者變小鑽風入洞，三魔信之。小鵬眼尖，識破行者笑臉，
    // 行者被四馬攢蹄綑住，揭衣只見弼馬溫。
    next.knowledge.push("四馬攢蹄".to_string());

    // 三魔喚陰陽二氣寶瓶，三十六人抬出，揭蓋吸入行者。
    next.knowledge.push("陰陽二氣瓶".to_string());
    next.knowledge.push("寶瓶".to_string());
    next.knowledge.push("三十六小妖".to_string());

    // 行者入瓶，被束作小，索性變化蹲踞。半個時辰，瓶內鑽出
    // 四十條蛇，又有三條火龍盤繞。行者忍疼，拔菩薩救命毫毛。
    next.knowledge.push("救命毫毛".to_string());
    next.knowledge.push("金剛鑽".to_string());
    next.knowledge.push("竹弓綿繩".to_string());

    // 行者鑽透瓶底，陰陽之氣泄了，瓶遂涼。行者變蟭蟟蟲，
    // 釘在老魔頭上，老魔揭蓋，行者跳出。
    next.knowledge.push("蟭蟟蟲".to_string());

    // 行者回見唐僧，唐僧正祝禱六丁六甲。行者道我來了，唐僧
    // 攙住問道：這山中有甚吉凶。行者道：不曾賭鬥。唐僧道：
    // 這等保不得我過山了。行者道：寡不敵眾，教八戒、沙僧
    // 都去掃淨山路。
    next.knowledge.push("孤掌難鳴".to_string());

    // 八戒隨行者搗毀山門，三魔出來迎敵。老魔口稱：你打我三刀，
    // 放唐僧過路。行者道：你洞中有紙筆，立一合同。老魔舉刀
    // 劈頂就砍，行者銅頭鐵腦，頭皮兒紅也不紅。
    next.knowledge.push("銅頭鐵腦".to_string());
    next.knowledge.push("合同的約".to_string());

    // 老魔一刀砍去，把行者劈成兩半。行者打個滾變出兩個身子。
    // 老魔道：你切莫害我，砍一萬刀還你二萬個人。行者道：
    // 不許說謊，你砍我三刀，只砍了兩刀，教我打你一拳，打了
    // 半，就不姓孫。
    next.knowledge.push("分身法".to_string());

    // 行者收身湊上，一棍打去。老魔舉刀架住。行者自誇金箍棒
    // 世無雙，曾鬧天宮，打散蟠桃宴。老魔捨命舉刀，行者前迎，
    // 鬥經二十餘合。
    next.knowledge.push("如意金箍棒".to_string());

    // 八戒見戰，忍不住掄鈀架風跳去，望妖魔劈臉一築。妖魔張口
    // 便吞，八戒嚇得鑽入草中。老魔得意回洞，眾妖問起，老魔道：
    // 拿了一個，被我一口吞在腹中。
    next.knowledge.push("被吞入腹".to_string());
}
