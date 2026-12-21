//! 《西游记 · Rust 重制版》CLI 入口。
//!
//! 用法：
//!   cargo run -- --help
//!   cargo run -- --chapter 1
//!   cargo run -- --chapter 27
//!   cargo run -- --chapter 100
//!   cargo run -- --all
//!   cargo run -- --list
//!   cargo run -- --tribulations

use journey_to_the_west::world::Tribulation;
use journey_to_the_west::WorldState;

use std::fmt;

/// 一百回原文回目，来自公版 pg23962。
pub fn list_chapters() -> Vec<String> {
    const TITLES: [&str; 100] = [
        "靈根育孕源流出　心性修持大道生",
        "悟徹菩提真妙理　斷魔歸本合元神",
        "四海千山皆拱伏　九幽十類盡除名",
        "官封弼馬心何足　名注齊天意未寧",
        "亂蟠桃大聖偷丹　反天宮諸神捉怪",
        "觀音赴會問原因　小聖施威降大聖",
        "八卦爐中逃大聖　五行山下定心猿",
        "我佛造經傳極樂　觀音奉旨上長安",
        "陳光蕊赴任逢災　江流僧復讎報本",
        "老龍王拙計犯天條　魏丞相遺書託冥吏",
        "遊地府太宗還魂　進瓜果劉全續配",
        "唐王秉誠修大會　觀音顯聖化金襕",
        "陷虎穴金星解厄　雙叉嶺伯欽留僧",
        "心猿歸正　六賊無蹤",
        "蛇盤山諸神暗佑　鷹愁澗意馬收韁",
        "觀音院僧謀寶貝　黑風山怪竊袈裟",
        "孫行者大鬧黑風山　觀世音收伏熊羆怪",
        "觀音院唐僧脫難　高老莊大聖除魔",
        "雲棧洞悟空收八戒　浮屠山玄奘受心經",
        "黃風嶺唐僧有難　半山中八戒爭先",
        "護法設莊留大聖　須彌靈吉定風魔",
        "八戒大戰流沙河　木叉奉法收悟淨",
        "三藏不忘本　四聖試禪心",
        "萬壽山大仙留故友　五莊觀行者竊人參",
        "鎮元仙趕捉取經僧　孫行者大鬧五莊觀",
        "孫悟空三島求方　觀世音甘泉活樹",
        "屍魔三戲唐三藏　聖僧恨逐美猴王",
        "花果山群妖聚義　黑松林三藏逢魔",
        "脫難江流來國土　承恩八戒轉山林",
        "邪魔侵正法　意馬憶心猿",
        "豬八戒義激猴王　孫行者智降妖怪",
        "平頂山功曹傳信　蓮花洞木母逢災",
        "外道迷真性　元神助本心",
        "魔王巧算困心猿　大聖騰那騙寶貝",
        "外道施威欺正法　心猿獲寶伏邪魔",
        "心猿正處諸緣伏　劈破傍門見月明",
        "鬼王夜謁唐三藏　悟空神化引嬰兒",
        "嬰兒問母知邪正　金木參玄見假真",
        "一粒丹砂天上得　三年故主世間生",
        "嬰兒戲化禪心亂　猿馬刀歸木母空",
        "心猿遭火敗　木母被魔擒",
        "大聖慇懃拜南海　觀音慈善縛紅孩",
        "黑河妖孽擒僧去　西洋龍子捉鼉回",
        "法身元運逢車力　心正妖邪度脊關",
        "三清觀大聖留名　車迟国猴王显法",
        "外道弄强欺正法　心猿显圣灭诸邪",
        "圣僧夜阻通天水",
        "魔弄寒风飄大雪　僧思拜佛履層冰",
        "三藏有灾沉水宅　觀音救難現鱼籃",
        "情亂性從因愛慾　神昏心動遇魔头",
        "心猿空用千般計　水火無功難煉魔",
        "悟空大鬧金洞　如來暗示主人公",
        "禪主吞餐懷鬼孕　黃婆運水解邪胎",
        "法性西來逢女國　心猿定計脫煙花",
        "色邪淫戲唐三藏　性正修持不壞身",
        "神狂誅草寇　道迷放心猿",
        "真行者落伽山訴苦　假猴王水簾洞謄文",
        "二心攪亂大乾坤　一體難修真寂滅",
        "唐三藏路阻火焰山　孫行者一調芭蕉扇",
        "牛魔王罷戰赴華筵　孫行者二調芭蕉扇",
        "豬八戒助力敗魔王　孫行者三調芭蕉扇",
        "滌垢洗心惟掃塔　縛魔歸主乃修身",
        "二僧蕩怪鬧龍宮　群聖除邪獲寶貝",
        "荊棘嶺悟能努力　木仙庵三藏談詩",
        "妖邪假設小雷音　四眾皆遭大厄难",
        "諸神遭毒手　彌勒縛妖魔",
        "拯救駝羅禪性穩　脫離穢污道心清",
        "朱紫國唐僧論前世　孫行者施為三折肱",
        "心主夜間修藥物　君王筵上論妖邪",
        "妖魔寶放煙沙火　悟空計盜紫金鈴",
        "行者假名降怪　觀音現像伏妖王",
        "盤絲洞七情迷本　濯垢泉八戒忘形",
        "情因旧恨生灾毒　心主遭魔幸破光",
        "長庚傳報魔頭狠　行者施為变化能",
        "心猿鑽透陰陽體　魔王還歸大道真",
        "心神居舍魔歸性　木母同降怪體真",
        "群魔欺本性　一體拜真如",
        "比丘憐子遣陰神　金殿識魔談道德",
        "尋洞擒妖逢老壽　當朝正主救嬰兒",
        "女育陽求配偶　心猿護主識妖邪",
        "鎮海寺心猿知怪　黑松林三眾尋師",
        "姹女求陽　元神護道",
        "心猿識得丹頭　姹女還歸本性",
        "難滅伽持圓大覺　法王成正體天然",
        "心猿妒木母　魔主計吞禪",
        "木母助威征怪物　金公施法滅妖邪",
        "鳳仙郡冒天止雨　孫大圣勸善施霖",
        "禪到玉華施法會　心猿木母授門人",
        "黃獅精虛設釘鈀宴　金木土計鬧豹頭山",
        "師獅授受同歸一　盜道纏禪靜九灵",
        "金平府元夜觀燈　玄英洞唐僧供狀",
        "三僧大戰青龍山　四星挾捉犀牛怪",
        "給孤園問古談因　天竺國朝王遇偶",
        "四僧宴樂御花園　一怪空懷情慾喜",
        "假合真形擒玉兔　真陰歸正會靈元",
        "寇員外喜待高僧　唐長老不貪富貴",
        "金酬外護遭魔蟄　聖顯幽魂救本原",
        "猿熟馬馴方脫殼　功成行滿见真如",
        "九九數完魔滅盡　三三行滿道歸根",
        "徑回東土　五聖成真",
    ];
    TITLES
        .iter()
        .enumerate()
        .map(|(i, s)| format!("第{}回 {}", i + 1, s))
        .collect()
}

/// 劫难列表（佛门八十一难）。
pub fn tribulations() -> Vec<(&'static str, &'static str)> {
    Tribulation::canonical_list()
        .iter()
        .map(|t| (t.title, t.brief))
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub enum CliError {
    UnknownChapter(u32),
    MissingArgument(String),
    InvalidArgument(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::UnknownChapter(c) => write!(f, "第 {} 回尚未实现", c),
            CliError::MissingArgument(a) => write!(f, "缺少参数：{}", a),
            CliError::InvalidArgument(a) => write!(f, "无效参数：{}", a),
        }
    }
}

impl std::error::Error for CliError {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => print_help(),
        Some("help") | Some("--help") | Some("-h") => print_help(),
        Some("version") | Some("--version") => {
            println!("jtww v0.1.0 — Journey to the West, rewritten in Rust")
        }
        Some("list") | Some("--list") => {
            for (i, ch) in list_chapters().iter().enumerate() {
                println!("[{:03}] {}", i + 1, ch);
            }
        }
        Some("tribulations") | Some("--tribulations") => {
            println!("佛门八十一难，揭諦呈簿：");
            for (i, (title, brief)) in tribulations().iter().enumerate() {
                println!("[{:02}] {}：{}", i + 1, title, brief);
            }
        }
        Some("chapter") | Some("--chapter") => {
            let Some(n) = args.get(1) else {
                return Err(Box::new(CliError::MissingArgument(
                    "chapter 回数".to_string(),
                )));
            };
            let chapter = n.parse::<u32>().map_err(|_| {
                CliError::InvalidArgument(format!("回数必须为 1..=100，收到 \"{}\"", n))
            })?;
            if !(1..=100).contains(&chapter) {
                return Err(Box::new(CliError::InvalidArgument(format!(
                    "回数必须为 1..=100，收到 {}",
                    chapter
                ))));
            }
            let mut state = WorldState::default();
            let initial = state.clone();
            match WorldState::run_chapter(chapter, &initial, &mut state) {
                Ok(()) => println!("第 {:03} 回运行结果：世界状态已更新", chapter),
                Err(e) => {
                    eprintln!("第 {} 回运行失败：{}", chapter, e);
                    return Err(Box::new(CliError::UnknownChapter(chapter)));
                }
            }
        }
        Some("all") | Some("--all") => {
            println!("从第 1 回到第 100 回，连续运行……");
            let mut state = WorldState::default();
            for chapter in 1..=100 {
                let initial = state.clone();
                match WorldState::run_chapter(chapter, &initial, &mut state) {
                    Ok(()) => {}
                    Err(e) => {
                        eprintln!("第 {} 回运行失败：{}", chapter, e);
                        return Err(Box::new(CliError::UnknownChapter(chapter)));
                    }
                }
            }
            println!("全书终。唐僧四眾歷盡八十一難，至西天取得真經。");
        }
        Some(other) => {
            eprintln!("未知命令：{}", other);
            print_help();
            std::process::exit(2);
        }
    }
    Ok(())
}

fn print_help() {
    println!("西游记 · Rust 重制版（Journey to the West, rewritten in Rust）");
    println!();
    println!("用法：");
    println!("  cargo run -- --chapter 1      播放第 1 回");
    println!("  cargo run -- --chapter 100    播放第 100 回");
    println!("  cargo run -- --all            连续播放全部 100 回");
    println!("  cargo run -- --list           列出全部章节");
    println!("  cargo run -- --tribulations   列出佛门八十一难");
    println!("  cargo run -- --help           显示帮助");
    println!();
    println!("注：世界状态在章节间连续传递。独立运行某一回时，");
    println!("必须已通过此前必要依赖（如第 1 回必须先播放第 12 回等）。");
}
