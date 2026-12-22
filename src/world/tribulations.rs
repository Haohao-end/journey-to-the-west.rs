//! 劫难建模。对应原著第八十九难簿（第九十九回揭谛呈簿）。

use std::fmt;

/// 劫难 ID，对应原著第八十九难簿。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TribulationId(u32);

impl TribulationId {
    /// 劫难簿登记上限——81 难满则证果，多於 81 者视为非法。
    pub const MAX: u32 = 81;

    pub fn of(n: u32) -> Self {
        TribulationId(n)
    }

    /// 校验劫难编号是否合法（1..=81）。
    pub fn is_valid(n: u32) -> bool {
        (1..=TribulationId::MAX).contains(&n)
    }

    pub fn as_u32(&self) -> u32 {
        self.0
    }
}

impl fmt::Display for TribulationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 劫难记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tribulation {
    pub id: TribulationId,
    pub chapter: u32,
    pub title: &'static str,
    pub brief: &'static str,
}

impl Tribulation {
    /// 原著第八十九难簿所载八十一难（第九十九回揭谛呈簿）。
    pub fn canonical_list() -> Vec<Tribulation> {
        use TribulationId as T;
        vec![
            Tribulation {
                id: T::of(1),
                chapter: 12,
                title: "金蝉遭贬",
                brief: "金蝉子因轻慢佛法，被贬下凡为唐僧，历劫修持。",
            },
            Tribulation {
                id: T::of(2),
                chapter: 12,
                title: "出胎几杀",
                brief: "陈光蕊家变，殷氏携子漂流，唐僧险些被害。",
            },
            Tribulation {
                id: T::of(3),
                chapter: 12,
                title: "满月抛江",
                brief: "满月之时，江流儿被放入江中漂流。",
            },
            Tribulation {
                id: T::of(4),
                chapter: 12,
                title: "寻亲报冤",
                brief: "江流儿长大，寻亲报仇，陈光蕊沉冤得雪。",
            },
            Tribulation {
                id: T::of(5),
                chapter: 13,
                title: "出城逢虎",
                brief: "唐僧出长安城，路逢猛虎，幸龙王化身相救。",
            },
            Tribulation {
                id: T::of(6),
                chapter: 13,
                title: "折从落坑",
                brief: "双叉岭上，唐僧被虎熊二精所擒。",
            },
            Tribulation {
                id: T::of(7),
                chapter: 13,
                title: "双叉岭上",
                brief: "双叉岭遇妖，太白金星现身相救。",
            },
            Tribulation {
                id: T::of(8),
                chapter: 14,
                title: "两界山頭",
                brief: "五行山下收孙悟空，两界山分界。",
            },
            Tribulation {
                id: T::of(9),
                chapter: 14,
                title: "陡澗換馬",
                brief: "鹰愁涧白龙马吞食唐僧坐骑，后化为白马。",
            },
            Tribulation {
                id: T::of(10),
                chapter: 15,
                title: "夜被火燒",
                brief: "蛇盘山老鹰愁，唐僧夜宿破庙遭火。",
            },
            Tribulation {
                id: T::of(11),
                chapter: 16,
                title: "失卻袈裟",
                brief: "观音院大火，锦襕袈裟被黑熊精所夺。",
            },
            Tribulation {
                id: T::of(12),
                chapter: 18,
                title: "收降八戒",
                brief: "福陵山收猪八戒，高老庄除妖。",
            },
            Tribulation {
                id: T::of(13),
                chapter: 20,
                title: "黃風怪阻",
                brief: "黄风岭黄风怪阻路，三昧真火。",
            },
            Tribulation {
                id: T::of(14),
                chapter: 21,
                title: "請求靈吉",
                brief: "灵吉菩萨降伏黄风怪，授飞龙杖。",
            },
            Tribulation {
                id: T::of(15),
                chapter: 22,
                title: "流沙難渡",
                brief: "流沙河阻路，沙悟净待渡。",
            },
            Tribulation {
                id: T::of(16),
                chapter: 22,
                title: "收得沙僧",
                brief: "收沙悟净为徒，流沙可渡。",
            },
            Tribulation {
                id: T::of(17),
                chapter: 23,
                title: "四聖顯化",
                brief: "黎山老母等四圣试禅心，八戒受罚。",
            },
            Tribulation {
                id: T::of(18),
                chapter: 24,
                title: "五莊觀中",
                brief: "五庄观偷人参果，镇元大仙捉唐僧。",
            },
            Tribulation {
                id: T::of(19),
                chapter: 24,
                title: "難活人參",
                brief: "人参果树被毁，悟空求方救活果树。",
            },
            Tribulation {
                id: T::of(20),
                chapter: 27,
                title: "貶退心猿",
                brief: "白骨精三变，唐僧误逐悟空。",
            },
            Tribulation {
                id: T::of(21),
                chapter: 29,
                title: "黑松林失散",
                brief: "黄袍怪抓走唐僧，八戒去请悟空。",
            },
            Tribulation {
                id: T::of(22),
                chapter: 29,
                title: "寶象國捎書",
                brief: "百花羞公主捎书求救，唐僧至宝象国。",
            },
            Tribulation {
                id: T::of(23),
                chapter: 30,
                title: "金鑾殿變虎",
                brief: "唐僧在宝象国金殿被黄袍怪变成猛虎。",
            },
            Tribulation {
                id: T::of(24),
                chapter: 31,
                title: "平頂山逢魔",
                brief: "平顶山金角银角大王，设下重重法宝。",
            },
            Tribulation {
                id: T::of(25),
                chapter: 32,
                title: "蓮花洞高懸",
                brief: "莲花洞中唐僧被缚，悟空智取。",
            },
            Tribulation {
                id: T::of(26),
                chapter: 33,
                title: "烏雞國救主",
                brief: "乌鸡国国王托梦，悟空救活国王。",
            },
            Tribulation {
                id: T::of(27),
                chapter: 34,
                title: "被魔化身",
                brief: "红孩儿化身菩萨，骗取唐僧信任。",
            },
            Tribulation {
                id: T::of(28),
                chapter: 34,
                title: "號山逢怪",
                brief: "号山枯松涧火云洞，红孩儿为祸。",
            },
            Tribulation {
                id: T::of(29),
                chapter: 35,
                title: "風攝聖僧",
                brief: "红孩者三昧真火，悟空遭殃。",
            },
            Tribulation {
                id: T::of(30),
                chapter: 36,
                title: "心猿遭害",
                brief: "红孩儿假扮观音，诱擒悟空。",
            },
            Tribulation {
                id: T::of(31),
                chapter: 37,
                title: "請聖降妖",
                brief: "观音菩萨亲降红孩儿，收为善财童子。",
            },
            Tribulation {
                id: T::of(32),
                chapter: 38,
                title: "黑河沉沒",
                brief: "黑水河鼋龙掀船，通天河遇险。",
            },
            Tribulation {
                id: T::of(33),
                chapter: 39,
                title: "搬運車遲",
                brief: "车迟国三怪斗法，悟空搬斗。",
            },
            Tribulation {
                id: T::of(34),
                chapter: 40,
                title: "大賭輸贏",
                brief: "车迟国赌赛，悟空破阵。",
            },
            Tribulation {
                id: T::of(35),
                chapter: 40,
                title: "祛道興僧",
                brief: "车迟国除妖兴佛。",
            },
            Tribulation {
                id: T::of(36),
                chapter: 41,
                title: "路逢大水",
                brief: "通天河大水阻路。",
            },
            Tribulation {
                id: T::of(37),
                chapter: 41,
                title: "身落天河",
                brief: "悟空落水被鼋龙掀翻。",
            },
            Tribulation {
                id: T::of(38),
                chapter: 41,
                title: "魚籃現身",
                brief: "观音鱼篮现身，收走鼋龙。",
            },
            Tribulation {
                id: T::of(39),
                chapter: 42,
                title: "山遇怪",
                brief: "蛇矛岭遇青牛怪。",
            },
            Tribulation {
                id: T::of(40),
                chapter: 43,
                title: "普天神難伏",
                brief: "太上老君收青牛，悟空求助诸神。",
            },
            Tribulation {
                id: T::of(41),
                chapter: 44,
                title: "問佛根源",
                brief: "黄眉怪仿建小雷音，唐僧师徒被困。",
            },
            Tribulation {
                id: T::of(42),
                chapter: 45,
                title: "吃水遭毒",
                brief: "寇员外家遭劫，唐僧被诬为盗贼。",
            },
            Tribulation {
                id: T::of(43),
                chapter: 46,
                title: "西梁國留婚",
                brief: "女儿国国王留婚唐僧，唐僧不肯。",
            },
            Tribulation {
                id: T::of(44),
                chapter: 46,
                title: "琵琶洞受苦",
                brief: "蝎子精掳走唐僧，孙悟空遭毒刺。",
            },
            Tribulation {
                id: T::of(45),
                chapter: 48,
                title: "再貶心猿",
                brief: "孙悟空被逐出师门，后归队。",
            },
            Tribulation {
                id: T::of(46),
                chapter: 50,
                title: "難辨獼猴",
                brief: "六耳猕猴假扮悟空，真假难辨。",
            },
            Tribulation {
                id: T::of(47),
                chapter: 59,
                title: "路阻火焰山",
                brief: "火焰山阻隔，无法通过。",
            },
            Tribulation {
                id: T::of(48),
                chapter: 60,
                title: "求取芭蕉扇",
                brief: "三调芭蕉扇，智取铁扇公主。",
            },
            Tribulation {
                id: T::of(49),
                chapter: 62,
                title: "收縛魔王",
                brief: "牛魔王被众神降伏，送入西天。",
            },
            Tribulation {
                id: T::of(50),
                chapter: 63,
                title: "賽城掃塔",
                brief: "祭赛国扫塔辨宝，降伏九头虫。",
            },
            Tribulation {
                id: T::of(51),
                chapter: 64,
                title: "取寶救僧",
                brief: "荆棘岭取宝救唐僧。",
            },
            Tribulation {
                id: T::of(52),
                chapter: 64,
                title: "棘林吟詠",
                brief: "荆棘岭树精与唐僧论诗。",
            },
            Tribulation {
                id: T::of(53),
                chapter: 65,
                title: "小雷音遇難",
                brief: "小雷音寺黄眉怪设局。",
            },
            Tribulation {
                id: T::of(54),
                chapter: 65,
                title: "諸天神遭困",
                brief: "黄眉用后天袋装众神，唐僧师徒受困。",
            },
            Tribulation {
                id: T::of(55),
                chapter: 66,
                title: "稀柿衕穢阻",
                brief: "稀柿衕秽气阻塞，八戒显大神通开路。",
            },
            Tribulation {
                id: T::of(56),
                chapter: 67,
                title: "朱紫國行醫",
                brief: "朱紫国悟空行医，治国王之相思病。",
            },
            Tribulation {
                id: T::of(57),
                chapter: 68,
                title: "拯救疲癃",
                brief: "悟空以无根水救治众人。",
            },
            Tribulation {
                id: T::of(58),
                chapter: 69,
                title: "降妖取后",
                brief: "收服赛太岁，救出金圣宫娘娘。",
            },
            Tribulation {
                id: T::of(59),
                chapter: 70,
                title: "七情迷沒",
                brief: "比丘国后，七情六欲迷心。",
            },
            Tribulation {
                id: T::of(60),
                chapter: 71,
                title: "多目遭傷",
                brief: "蜈蚣精金光寺夺宝，悟空受伤。",
            },
            Tribulation {
                id: T::of(61),
                chapter: 72,
                title: "路阻獅駝",
                brief: "狮驼岭三魔阻隔。",
            },
            Tribulation {
                id: T::of(62),
                chapter: 72,
                title: "怪分三色",
                brief: "狮驼岭青狮白象大鹏，三魔逞凶。",
            },
            Tribulation {
                id: T::of(63),
                chapter: 73,
                title: "城裏遇災",
                brief: "狮驼城中妖魔为祸，百姓遭殃。",
            },
            Tribulation {
                id: T::of(64),
                chapter: 72,
                title: "請佛收魔",
                brief: "如来佛祖收青狮、白象、大鹏。",
            },
            Tribulation {
                id: T::of(65),
                chapter: 74,
                title: "比丘救子",
                brief: "比丘国丈用儿童做药引，悟空救孩童。",
            },
            Tribulation {
                id: T::of(66),
                chapter: 75,
                title: "辨認真邪",
                brief: "无目国国丈献邪术，唐僧师徒辨真。",
            },
            Tribulation {
                id: T::of(67),
                chapter: 76,
                title: "松林救怪",
                brief: "松林中小雷音寺，悟空救怪。",
            },
            Tribulation {
                id: T::of(68),
                chapter: 77,
                title: "僧房臥病",
                brief: "唐僧夜宿僧房，被妖道掳走。",
            },
            Tribulation {
                id: T::of(69),
                chapter: 78,
                title: "無底洞遭困",
                brief: "白老鼠精无底洞，唐僧被困。",
            },
            Tribulation {
                id: T::of(70),
                chapter: 79,
                title: "滅法國難行",
                brief: "灭法国王要杀一万个和尚，唐僧师徒受阻。",
            },
            Tribulation {
                id: T::of(71),
                chapter: 80,
                title: "隱霧山遇魔",
                brief: "隐雾山豹子精用分身的雾气戏弄唐僧。",
            },
            Tribulation {
                id: T::of(72),
                chapter: 81,
                title: "鳳仙郡求雨",
                brief: "凤仙郡三年不雨，求悟空降雨。",
            },
            Tribulation {
                id: T::of(73),
                chapter: 82,
                title: "失落兵器",
                brief: "金箍棒被金翅大鹏雕所夺。",
            },
            Tribulation {
                id: T::of(74),
                chapter: 82,
                title: "會慶釘鈀",
                brief: "猪八戒宝莲灯下展示钉钯。",
            },
            Tribulation {
                id: T::of(75),
                chapter: 83,
                title: "竹節山遭難",
                brief: "九灵元圣下凡，太乙救苦天尊收之。",
            },
            Tribulation {
                id: T::of(76),
                chapter: 84,
                title: "玄英洞受苦",
                brief: "犀牛精玄英洞，偷唐僧毛发。",
            },
            Tribulation {
                id: T::of(77),
                chapter: 84,
                title: "趕捉犀牛",
                brief: "四天王赶捉犀牛精，悟空降妖。",
            },
            Tribulation {
                id: T::of(78),
                chapter: 85,
                title: "天竺招婚",
                brief: "天竺国假公主抛绣球招婚唐僧。",
            },
            Tribulation {
                id: T::of(79),
                chapter: 86,
                title: "銅臺府監禁",
                brief: "铜台府地灵县，唐僧师徒被囚。",
            },
            Tribulation {
                id: T::of(80),
                chapter: 87,
                title: "凌雲渡脫胎",
                brief: "凌云渡脱去凡胎，悟空背唐僧过天河。",
            },
            Tribulation {
                id: T::of(81),
                chapter: 99,
                title: "白黿淬水",
                brief: "通天河白黿受问寿数，未答而怒沉师徒。",
            },
        ]
    }
}
