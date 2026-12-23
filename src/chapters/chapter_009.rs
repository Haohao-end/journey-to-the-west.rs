//! 第九回：陳光蕊赴任逢災　江流僧復讎報本
//!
//! 唐太宗貞觀三年，魏徵丞相奏開選場，取賢士。海州弘農縣人陳萼，
//! 字光蕊，中狀元，遊街時恰遇丞相殷開山女溫嬌拋繡毬卜婿，中其烏
//! 紗帽，遂入相府成婚。次日唐王授光蕊江州州主，夫妻同赴任。
//!
//! 行至洪江渡口，稍子劉洪、李彪害其性命，奪其衣冠官憑，冒名赴
//! 任。陳光蕊沉水底，幸有洪江龍王——昔年曾受光蕊放生金鯉之恩，
//! 遣夜叉喚其魂魄救活，以定顏珠護其軀，權留水府做都領。
//!
//! 殷小姐至江州，感南極星君之囑，產下一子，即玄奘。劉洪將欲害
//! 嬰，小姐乘隙抱出衙門，咬破手指寫血書，繫於胸前，將嬰兒放於
//! 木板上推入江中。嬰兒順流至金山寺腳下，寺中法明長老救起，取
//! 乳名江流，養育削髮，法名玄奘。
//!
//! 玄奘長至十八歲，讀血書知父母姓名冤仇，往江州私衙尋母。殷小
//! 姐驗血書、汗衫、小指為憑，母子相認。玄奘復往洪州見祖母張氏，
//! 以舌尖舔其雙目，雙目復明。遂至長安丞相府，呈書殷開山。丞相
//! 入朝啟奏，唐王發御林軍六萬，殷丞相督兵滅劉洪、李彪，凌遲梟
//! 首，祭光蕊于洪江渡口。
//!
//! 洪江龍王遣鱉元帥迎光蕊還魂，賜如意珠、走盤珠、絞綃、明珠玉
//! 帶。光蕊還魂重生，一家團聚。唐王升光蕊為學士。玄奘復歸金山
//! 寺報法明長老之恩。
use crate::world::WorldState;

/// 陳光蕊——江州州主，玄奘之父，遭劉洪所害，死而復生。
const CHEN_GUANGRUI: &str = "陳光蕊";

/// 溫嬌——殷小姐，玄奘之母。
const WENJIAO: &str = "溫嬌";

/// 玄奘——法明長老所撫養之江流，後取法名玄奘。
const XUANZANG: &str = "玄奘";

/// 江流——玄奘乳名。
const JIULIU: &str = "江流";

/// 劉洪——害死陳光蕊、強佔殷小姐之賊。
const LIUHONG: &str = "劉洪";

/// 李彪——劉洪同黨。
const LIBIAO: &str = "李彪";

/// 江州——陳光蕊赴任之地。
const JIANGZHOU: &str = "江州";

/// 金山寺——玄奘被法明長老救起撫養之處。
const JINSHAN_TEMPLE: &str = "金山寺";

/// 法明長老——金山寺長老，玄奘之師。
const FAMING_ABOT: &str = "法明長老";

/// 殷丞相——殷開山，溫嬌之父，玄奘之外祖父。
const YIN_PRIME_MINISTER: &str = "殷丞相";

/// 天牢——劉洪、李彪被押赴法場之處。
const IMMERSE_PRISON: &str = "天牢";

/// 紅魚——陳光蕊曾放生之金鯉，即洪江龍王。
const RED_FISH: &str = "紅魚";

/// 魚龍——洪江龍王，昔年受恩于陳光蕊。
const FISH_DRAGON: &str = "魚龍";

/// 如意珠——洪江龍王賜還魂之恩。
const RU_YI_PEARL: &str = "如意珠";

/// 九淵——玄奘尋母之路。
const JIU_YUAN: &str = "九淵";

/// 播放第九回：陳光蕊赴任逢災，江流僧復讎報本。
pub fn run_chapter(_chapter: u32, state: &mut WorldState) {
    // 陳光蕊中狀元——唐王御筆親賜狀元，遊街三日。
    state.knowledge.push(CHEN_GUANGRUI.to_string());
    state
        .knowledge
        .push("陳萼字光蕊，海州弘農縣人，中狀元，唐王御筆親賜狀元，遊街三日".to_string());

    // 殷小姐拋繡毬——恰打光蕊烏紗帽，入相府成婚。
    state.knowledge.push(WENJIAO.to_string());
    state
        .knowledge
        .push("丞相殷開山女溫嬌拋繡毬卜婿，恰打光蕊烏紗帽，遂入相府成婚".to_string());

    // 光蕊授江州州主——夫妻同赴任。
    state.locations.push(JIANGZHOU.to_string());
    state
        .knowledge
        .push(format!("唐王授{}江州州主，夫妻同赴任", CHEN_GUANGRUI));

    // 洪江渡口遇害——劉洪、李彪謀財害命，奪衣冠官憑。
    state.knowledge.push(LIUHONG.to_string());
    state.knowledge.push(LIBIAO.to_string());
    state.knowledge.push(format!(
        "行至洪江渡口，稍子{}、{}害死{}，奪其衣冠官憑，冒名赴任",
        LIUHONG, LIBIAO, CHEN_GUANGRUI
    ));

    // 洪江龍王——昔年受光蕊放生金鯉之恩，救其魂魄還魂。
    state.knowledge.push(RED_FISH.to_string());
    state.knowledge.push(FISH_DRAGON.to_string());
    state.knowledge.push(format!(
        "洪江龍王昔年曾受{}放生金鯉之恩，遣夜叉喚其魂魄救活，以定顏珠護其軀，權留水府做都領",
        CHEN_GUANGRUI
    ));

    // 殷小姐產子——玄奘出世。
    state.knowledge.push(XUANZANG.to_string());
    state.knowledge.push(JIULIU.to_string());
    state
        .knowledge
        .push("殷小姐至江州，感南極星君之囑，產下一子，即玄奘，乳名江流".to_string());

    // 江流被棄——殷小姐咬破手指寫血書，將嬰放木板上推入江中。
    state
        .knowledge
        .push("殷小姐乘隙抱嬰出衙，咬破手指寫血書，繫嬰胸前，放木板上推入江中".to_string());

    // 玄奘為法明長老所救——金山寺中長大，削髮為僧。
    state.locations.push(JINSHAN_TEMPLE.to_string());
    state.knowledge.push(FAMING_ABOT.to_string());
    state.knowledge.push(format!(
        "嬰兒順流至{}腳下，{}長老救起，取乳名江流，養育削髮，法名玄奘",
        JINSHAN_TEMPLE, FAMING_ABOT
    ));

    // 玄奘尋母——十八歲讀血書知冤仇，往江州私衙尋母。
    state.knowledge.push(format!(
        "玄奘長至十八歲，讀血書知父母姓名冤仇，往江州私衙尋母，母子相認",
    ));

    // 玄奘至洪州見祖母張氏——舌尖舔目，雙目復明。
    state
        .knowledge
        .push("玄奘至洪州見祖母張氏，以舌尖舔其雙目，雙目復明".to_string());

    // 玄奘至長安呈書殷丞相——丞相入朝啟奏，唐王發兵滅賊。
    state.knowledge.push(YIN_PRIME_MINISTER.to_string());
    state.knowledge.push(format!(
        "玄奘至長安丞相府，呈書{}，丞相入朝啟奏，唐王發御林軍六萬，滅{}、{}，凌遲梟首",
        YIN_PRIME_MINISTER, LIUHONG, LIBIAO
    ));

    // 光蕊還魂重生——龍王賜如意珠、走盤珠、絞綃、明珠玉帶。
    state.knowledge.push(RU_YI_PEARL.to_string());
    state.knowledge.push(format!(
        "洪江龍王遣鱉元帥迎{}還魂，賜如意珠、走盤珠、絞綃、明珠玉帶；一家團聚，唐王升{}為學士",
        CHEN_GUANGRUI, CHEN_GUANGRUI
    ));

    // 玄奘報恩——復歸金山寺。
    state
        .knowledge
        .push(format!("玄奘復歸{}，報{}之恩", JINSHAN_TEMPLE, FAMING_ABOT));
}
