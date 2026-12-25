use crate::models::{
    ExamPassage, ExamQuestion, ExamTestPayload, ExamWordBank, WordWithSrs,
};
use chrono::Utc;
use rusqlite::{params, Connection, Row};
use std::collections::HashSet;

const LEVEL_ORDER: &[&str] = &["1", "2", "3", "4", "5", "6", "7-9"];

fn mask_pinyin_term(sentence_py: &str, term_py: &str) -> String {
    let trimmed = term_py.trim();
    if trimmed.is_empty() {
        return sentence_py.to_string();
    }
    if sentence_py.contains(trimmed) {
        return sentence_py.replacen(trimmed, "______", 1);
    }
    let no_space = trimmed.replace(' ', "");
    let lower_sent = sentence_py.to_lowercase();
    let candidates = [trimmed.to_lowercase(), no_space.to_lowercase()];
    for cand in &candidates {
        if !cand.is_empty() {
            if let Some(pos) = lower_sent.find(cand.as_str()) {
                // Map byte offset safely if lengths match char-for-char in lowercase
                if let (Some(before), Some(after)) =
                    (sentence_py.get(..pos), sentence_py.get(pos + cand.len()..))
                {
                    return format!("{before}______{after}");
                }
            }
        }
    }
    format!("______ ({sentence_py})")
}

fn shuffle_slice<T>(items: &mut [T], seed_salt: u64) {
    let mut state = (Utc::now().timestamp_nanos_opt().unwrap_or(1234567) as u64)
        ^ seed_salt
        ^ 0x9e3779b97f4a7c15;
    for i in (1..items.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let j = (state as usize) % (i + 1);
        items.swap(i, j);
    }
}

fn map_word_row(row: &Row<'_>) -> rusqlite::Result<WordWithSrs> {
    Ok(WordWithSrs {
        id: row.get(0)?,
        hsk_level: row.get(1)?,
        hanzi: row.get(2)?,
        pinyin: row.get(3)?,
        pinyin_plain: row.get(4)?,
        pinyin_tone_num: row.get(5)?,
        han_viet: row.get(6)?,
        part_of_speech: row.get(7)?,
        meaning_vi: row.get(8)?,
        measure_word: row.get(9)?,
        usage_note: row.get(10)?,
        example_zh: row.get(11)?,
        example_pinyin: row.get(12)?,
        example_vi: row.get(13)?,
        audio_word: row.get(14)?,
        audio_example: row.get(15)?,
        status: row.get(16)?,
        reps: row.get(17)?,
        lapses: row.get(18)?,
        read_due: row.get(19)?,
        accepted_answers: Vec::new(),
    })
}

fn fetch_word_pool(conn: &Connection, hsk_level: &str, limit: i64) -> Result<Vec<WordWithSrs>, String> {
    let mut pool = Vec::new();
    let sql = "
        SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
               w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
               w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
               COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
        FROM words w
        LEFT JOIN srs_progress s ON w.id = s.word_id
        WHERE w.hsk_level = ?1
        ORDER BY CASE WHEN COALESCE(s.reps, 0) > 0 THEN 0 ELSE 1 END,
                 COALESCE(s.lapses, 0) DESC,
                 RANDOM()
        LIMIT ?2
    ";
    let mut stmt = conn.prepare(sql).map_err(|e| format!("Prepare pool error: {e}"))?;
    let rows = stmt
        .query_map(params![hsk_level, limit], map_word_row)
        .map_err(|e| format!("Query pool error: {e}"))?;
    for r in rows {
        if let Ok(w) = r {
            pool.push(w);
        }
    }

    if pool.len() < 20 {
        if let Some(pos) = LEVEL_ORDER.iter().position(|&l| l == hsk_level) {
            for &prev_lvl in LEVEL_ORDER[..pos].iter().rev() {
                if pool.len() >= 25 {
                    break;
                }
                let mut prev_stmt = conn
                    .prepare(sql)
                    .map_err(|e| format!("Prepare fallback pool error: {e}"))?;
                let prev_rows = prev_stmt
                    .query_map(params![prev_lvl, 20i64], map_word_row)
                    .map_err(|e| format!("Query fallback pool error: {e}"))?;
                for r in prev_rows {
                    if let Ok(w) = r {
                        if !pool.iter().any(|x| x.hanzi == w.hanzi) {
                            pool.push(w);
                        }
                    }
                }
            }
        }
    }

    let mut studied: Vec<WordWithSrs> = Vec::new();
    let mut unstudied: Vec<WordWithSrs> = Vec::new();
    for w in pool {
        if w.reps > 0 || w.status != "new" {
            studied.push(w);
        } else {
            unstudied.push(w);
        }
    }
    let seed = Utc::now().timestamp_nanos_opt().unwrap_or(42) as u64;
    shuffle_slice(&mut studied, seed ^ 17);
    shuffle_slice(&mut unstudied, seed ^ 99);
    studied.extend(unstudied);
    Ok(studied)
}

pub fn hsk_level_rank(lvl: &str) -> i32 {
    match lvl.trim() {
        "1" => 1,
        "2" => 2,
        "3" => 3,
        "4" => 4,
        "5" => 5,
        "6" => 6,
        "7-9" | "7" | "8" | "9" => 7,
        _ => 9,
    }
}

pub fn is_valid_target_word(w: &WordWithSrs) -> bool {
    let hz = w.hanzi.trim();
    if hz.is_empty() || w.meaning_vi.trim().is_empty() {
        return false;
    }
    const BANNED_SINGLE: &[&str] = &[
        "国", "下", "上", "来", "去", "的", "了", "吗", "呢", "吧", "啊", "呀", "着", "过",
        "和", "跟", "对", "在", "从", "把", "被", "给", "让", "比", "向", "往", "到", "为",
        "地", "得", "这", "那", "哪", "谁", "几", "多", "少", "很", "太", "真", "都", "也",
        "还", "就", "才", "再", "又", "不", "没", "有", "是", "个", "本", "些", "点", "块",
        "元", "角", "分", "号", "年", "月", "日", "天", "时", "岁", "人", "们", "我", "你",
        "他", "她", "它", "中", "大", "小",
    ];
    if hz.chars().count() == 1 {
        if BANNED_SINGLE.contains(&hz) {
            return false;
        }
        let pos = w.part_of_speech.to_lowercase();
        if pos.contains("trợ từ")
            || pos.contains("đại từ")
            || pos.contains("giới từ")
            || pos.contains("liên từ")
            || pos.contains("số từ")
            || pos.contains("lượng từ")
            || pos.contains("thán từ")
        {
            return false;
        }
    }
    true
}

pub fn is_valid_example_sentence(zh: &str) -> bool {
    let trimmed = zh.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.contains("____")
        || trimmed.contains("___")
        || trimmed.contains('{')
        || trimmed.contains('}')
        || trimmed.contains('[')
        || trimmed.contains(']')
        || trimmed.contains("XXX")
    {
        return false;
    }
    if !(trimmed.ends_with('。')
        || trimmed.ends_with('！')
        || trimmed.ends_with('？')
        || trimmed.ends_with('!')
        || trimmed.ends_with('?'))
    {
        return false;
    }
    let cjk_count = trimmed
        .chars()
        .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c))
        .count();
    if cjk_count < 4 {
        return false;
    }
    let body = trimmed.trim_end_matches(|c| matches!(c, '。' | '！' | '？' | '!' | '?' | '.' | ' '));
    let dangling_numerals = [
        "一", "二", "两", "三", "四", "五", "六", "七", "八", "九", "十", "几", "多少", "半",
    ];
    if dangling_numerals.iter().any(|n| body.ends_with(n)) {
        return false;
    }
    let dangling_connectors = [
        "把", "被", "给", "在", "从", "对", "为", "为了", "因为", "所以", "但是", "如果", "虽然",
        "很", "非常", "越来越", "地", "得",
    ];
    if dangling_connectors.iter().any(|c| body.ends_with(c)) {
        return false;
    }
    true
}

fn pick_real_example(w: &WordWithSrs, lvl: &str) -> Option<(String, String)> {
    if hsk_level_rank(&w.hsk_level) > hsk_level_rank(lvl) {
        return None;
    }
    let ex = w.example_zh.trim();
    let ex_py = w.example_pinyin.trim();
    let ex_vi = w.example_vi.trim();
    if ex.is_empty()
        || ex_py.is_empty()
        || ex_vi.is_empty()
        || !ex.contains(&w.hanzi)
        || !is_valid_example_sentence(ex)
    {
        return None;
    }
    let ex_cjk_len = ex
        .chars()
        .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c))
        .count();
    let max_cjk_for_lvl = match lvl {
        "1" => 18,
        "2" => 24,
        _ => 70,
    };
    if ex_cjk_len < 4 || ex_cjk_len > max_cjk_for_lvl {
        return None;
    }
    Some((ex.to_string(), ex_py.to_string()))
}

fn curated_natural_sentences(lvl: &str) -> Vec<(String, String)> {
    match lvl {
        "1" => vec![
            ("我每天早上七点起床。".into(), "Wǒ měitiān zǎoshang qī diǎn qǐchuáng.".into()),
            ("他今天去学校学习汉语。".into(), "Tā jīntiān qù xuéxiào xuéxí Hànyǔ.".into()),
            ("我喜欢和朋友一起喝茶。".into(), "Wǒ xǐhuan hé péngyou yìqǐ hē chá.".into()),
            ("妈妈昨天买了很多苹果。".into(), "Māma zuótiān mǎi le hěn duō píngguǒ.".into()),
            ("老师今天教我们写汉字。".into(), "Lǎoshī jīntiān jiāo wǒmen xiě Hànzì.".into()),
            ("我家有四口人，我很高兴。".into(), "Wǒ jiā yǒu sì kǒu rén, wǒ hěn gāoxìng.".into()),
            ("今天天气很冷，我想喝热茶。".into(), "Jīntiān tiānqì hěn lěng, wǒ xiǎng hē rè chá.".into()),
            ("他会说汉语，也会写汉字。".into(), "Tā huì shuō Hànyǔ, yě huì xiě Hànzì.".into()),
            ("下午两点我们去书店买书。".into(), "Xiàwǔ liǎng diǎn wǒmen qù shūdiàn mǎi shū.".into()),
            ("桌子上放着两本汉语书。".into(), "Zhuōzi shàng fàng zhe liǎng běn Hànyǔ shū.".into()),
            ("我昨天在商店买了一个杯子。".into(), "Wǒ zuótiān zài shāngdiàn mǎi le yí gè bēizi.".into()),
            ("朋友明天下午来我家看电影。".into(), "Péngyou míngtiān xiàwǔ lái wǒ jiā kàn diànyǐng.".into()),
            ("爸爸每天早上八点去医院工作。".into(), "Bàba měitiān zǎoshang bā diǎn qù yīyuàn gōngzuò.".into()),
            ("妹妹今年六岁，她很喜欢小猫。".into(), "Mèimei jīnnián liù suì, tā hěn xǐhuan xiǎo māo.".into()),
            ("请问，火车站在哪儿？".into(), "Qǐngwèn, huǒchēzhàn zài nǎr?".into()),
            ("我今天中午在饭馆吃米饭。".into(), "Wǒ jīntiān zhōngwǔ zài fànguǎn chī mǐfàn.".into()),
            ("这个电脑是我的，那个是他的。".into(), "Zhège diànnǎo shì wǒ de, nàge shì tā de.".into()),
            ("今天星期五，明天我不去学校。".into(), "Jīntiān xīngqīwǔ, míngtiān wǒ bú qù xuéxiào.".into()),
            ("我认识他的哥哥，他是好老师。".into(), "Wǒ rènshi tā de gēge, tā shì hǎo lǎoshī.".into()),
            ("谢谢你今天下午帮我买水果。".into(), "Xièxie nǐ jīntiān xiàwǔ bāng wǒ mǎi shuǐguǒ.".into()),
            ("桌子上有一个很大的红苹果。".into(), "Zhuōzi shàng yǒu yí gè hěn dà de hóng píngguǒ.".into()),
            ("我现在想喝水，不想喝咖啡。".into(), "Wǒ xiànzài xiǎng hē shuǐ, bù xiǎng hē kāfēi.".into()),
            ("星期天我和同学去公园玩儿。".into(), "Xīngqītiān wǒ hé tóngxué qù gōngyuán wánr.".into()),
            ("我妈做的菜很好吃，我吃了很多。".into(), "Wǒ mā zuò de cài hěn hǎochī, wǒ chī le hěn duō.".into()),
            ("他不在家，他去商店买东西了。".into(), "Tā bú zài jiā, tā qù shāngdiàn mǎi dōngxi le.".into()),
            ("请问，这个杯子多少钱？".into(), "Qǐngwèn, zhège bēizi duōshao qián?".into()),
            ("今天晚上九点我想看电视。".into(), "Jīntiān wǎnshang jiǔ diǎn wǒ xiǎng kàn diànshì.".into()),
            ("我的小狗很可爱，它喜欢睡觉。".into(), "Wǒ de xiǎo gǒu hěn kě'ài, tā xǐhuan shuìjiào.".into()),
            ("现在十点半了，我们回家吧。".into(), "Xiànzài shí diǎn bàn le, wǒmen huí jiā ba.".into()),
            ("你叫什么名字？你是哪国人？".into(), "Nǐ jiào shénme míngzi? Nǐ shì nǎ guó rén?".into()),
            ("我有很多中国朋友，我爱北京。".into(), "Wǒ yǒu hěn duō Zhōngguó péngyou, wǒ ài Běijīng.".into()),
            ("昨天天气很热，今天有点儿冷。".into(), "Zuótiān tiānqì hěn rè, jīntiān yǒudiǎnr lěng.".into()),
            ("姐姐喜欢看书，弟弟喜欢踢球。".into(), "Jiějie xǐhuan kànshū, dìdi xǐhuan tī qiú.".into()),
            ("他坐出租车去飞机场了。".into(), "Tā zuò chūzūchē qù fēijīchǎng le.".into()),
            ("明天上午十点我们有汉语课。".into(), "Míngtiān shàngwǔ shí diǎn wǒmen yǒu Hànyǔ kè.".into()),
            ("我不认识那个穿红衣服的人。".into(), "Wǒ bú rènshi nàge chuān hóng yīfu de rén.".into()),
        ],
        "2" => vec![
            ("因为今天下雨，所以我没去商店。".into(), "Yīnwèi jīntiān xiàyǔ, suǒyǐ wǒ méi qù shāngdiàn.".into()),
            ("他比我高一点儿，也比我瘦。".into(), "Tā bǐ wǒ gāo yìdiǎnr, yě bǐ wǒ shòu.".into()),
            ("我已经吃过早饭了，现在去上班。".into(), "Wǒ yǐjīng chī guo zǎofàn le, xiànzài qù shàngbān.".into()),
            ("虽然工作很忙，但是他每天都运动。".into(), "Suīrán gōngzuò hěn máng, dànshì tā měitiān dōu yùndòng.".into()),
            ("我准备明天早上坐火车去北京。".into(), "Wǒ zhǔnbèi míngtiān zǎoshang zuò huǒchē qù Běijīng.".into()),
            ("这家饭馆的菜非常好吃，也不贵。".into(), "Zhè jiā fànguǎn de cài fēicháng hǎochī, yě bú guì.".into()),
            ("他正在房间里认真地看书呢。".into(), "Tā zhèngzài fángjiān lǐ rènzhēn de kànshū ne.".into()),
            ("我每天晚上都听半个小时音乐。".into(), "Wǒ měitiān wǎnshang dōu tīng bàn gè xiǎoshí yīnyuè.".into()),
            ("妹妹最喜欢穿那件红色的衣服。".into(), "Mèimei zuì xǐhuan chuān nà jiàn hóngsè de yīfu.".into()),
            ("学校离我家很近，走路只要十分钟。".into(), "Xuéxiào lí wǒ jiā hěn jìn, zǒulù zhǐ yào shí fēnzhōng.".into()),
            ("你以前去过上海旅游吗？".into(), "Nǐ yǐqián qù guo Shànghǎi lǚyóu ma?".into()),
            ("她汉语说得比以前好多了。".into(), "Tā Hànyǔ shuō de bǐ yǐqián hǎo duō le.".into()),
            ("别忘了明天早上带雨伞出门。".into(), "Bié wàng le míngtiān zǎoshang dài yǔsǎn chūmén.".into()),
            ("老师让同学们再读一遍课文。".into(), "Lǎoshī ràng tóngxuémen zài dú yí biàn kèwén.".into()),
            ("昨天我买了一块非常漂亮的手表。".into(), "Zuótiān wǒ mǎi le yí kuài fēicháng piàoliang de shǒubiǎo.".into()),
            ("周末我们一起去公园打篮球吧。".into(), "Zhōumò wǒmen yìqǐ qù gōngyuán dǎ lánqiú ba.".into()),
            ("这件衣服有点儿贵，能不能便宜一点儿？".into(), "Zhè jiàn yīfu yǒudiǎnr guì, néng bu néng piányi yìdiǎnr?".into()),
            ("哥哥每天早上七点半坐公共汽车上班。".into(), "Gēge měitiān zǎoshang qī diǎn bàn zuò gōnggòng qìchē shàngbān.".into()),
            ("他生病了，今天去医院看医生。".into(), "Tā shēngbìng le, jīntiān qù yīyuàn kàn yīshēng.".into()),
            ("快要考试了，大家都在认真准备。".into(), "Kuài yào kǎoshì le, dàjiā dōu zài rènzhēn zhǔnbèi.".into()),
            ("我觉得骑自行车去学校很方便。".into(), "Wǒ juéde qí zìxíngchē qù xuéxiào hěn fāngbiàn.".into()),
            ("房间里太热了，请把窗户打开吧。".into(), "Fángjiān lǐ tài rè le, qǐng bǎ chuānghu dǎkāi ba.".into()),
            ("从我家到地铁站走路只要五分钟。".into(), "Cóng wǒ jiā dào dìtiězhàn zǒulù zhǐ yào wǔ fēnzhōng.".into()),
            ("姐姐给我介绍了一个新朋友。".into(), "Jiějie gěi wǒ jièshào le yí gè xīn péngyou.".into()),
            ("每天喝一杯牛奶对身体很好。".into(), "Měitiān hē yì bēi niúnǎi duì shēntǐ hěn hǎo.".into()),
            ("这道题太难了，我做了半天也没做完。".into(), "Zhè dào tí tài nán le, wǒ zuò le bàntiān yě méi zuòwán.".into()),
            ("昨天晚上十一点我才睡着。".into(), "Zuótiān wǎnshang shíyī diǎn wǒ cái shuìzháo.".into()),
            ("图书馆里很安静，大家都在看书。".into(), "Túshūguǎn lǐ hěn ānjìng, dàjiā dōu zài kànshū.".into()),
            ("我想给你打个电话，问问明天的安排。".into(), "Wǒ xiǎng gěi nǐ dǎ gè diànhuà, wènwen míngtiān de ānpái.".into()),
            ("爸爸送给我一台新电脑作为生日礼物。".into(), "Bàba sòng gěi wǒ yì tái xīn diànnǎo zuòwéi shēngrì lǐwù.".into()),
            ("外面下着大雨，你等雨停了再走吧。".into(), "Wàimiàn xià zhe dàyǔ, nǐ děng yǔ tíng le zài zǒu ba.".into()),
            ("今天的作业不多，我一个小时就写完了。".into(), "Jīntiān de zuòyè bù duō, wǒ yí gè xiǎoshí jiù xiěwán le.".into()),
            ("你喜欢喝热茶还是喝冰咖啡？".into(), "Nǐ xǐhuan hē rè chá háishi hē bīng kāfēi?".into()),
            ("她笑起来真好看，大家都很喜欢她。".into(), "Tā xiào qǐlái zhēn hǎokàn, dàjiā dōu hěn xǐhuan tā.".into()),
            ("每个星期天我都会陪妈妈去超市买菜。".into(), "Měi gè xīngqītiān wǒ dōu huì péi māma qù chāoshì mǎi cài.".into()),
            ("他刚下飞机，现在正在回家的路上。".into(), "Tā gāng xià fēijī, xiànzài zhèngzài huí jiā de lùshang.".into()),
        ],
        _ => vec![
            ("随着练习增多，他的汉语越来越流利了。".into(), "Suízhe liànxí zēngduō, tā de Hànyǔ yuèláiyuè liúlì le.".into()),
            ("她不但工作认真，而且乐于助人。".into(), "Tā búdàn gōngzuò rènzhēn, érqiě lèyú zhùrén.".into()),
            ("为了提高听力，他每天坚持听新闻。".into(), "Wèile tígāo tīnglì, tā měitiān jiānchí tīng xīnwén.".into()),
            ("这个问题终于被大家顺利解决了。".into(), "Zhège wèntí zhōngyú bèi dàjiā shùnlì jiějué le.".into()),
            ("不管天气怎么样，我们都要按时出发。".into(), "Bùguǎn tiānqì zěnmeyàng, wǒmen dōu yào ànshí chūfā.".into()),
            ("她把桌上的文件整理得非常清楚。".into(), "Tā bǎ zhuō shàng de wénjiàn zhěnglǐ de fēicháng qīngchu.".into()),
            ("我对中国传统茶文化非常感兴趣。".into(), "Wǒ duì Zhōngguó chuántǒng chá wénhuà fēicháng gǎn xìngqù.".into()),
            ("除了学习专业课，他还参加了很多社团。".into(), "Chúle xuéxí zhuānyèkè, tā hái cānjiā le hěn duō shètuán.".into()),
            ("只要坚持复习，成绩一定会慢慢提高。".into(), "Zhǐyào jiānchí fùxí, chéngjì yídìng huì mànmàn tígāo.".into()),
            ("今天的风景漂亮极了，大家都拍了照片。".into(), "Jīntiān de fēngjǐng piàoliang jíle, dàjiā dōu pāi le zhàopiàn.".into()),
            ("他之所以成功，是因为从来不轻易放弃。".into(), "Tā zhīsuǒyǐ chénggōng, shì yīnwèi cónglái bù qīngyì fàngqì.".into()),
            ("保护环境是我们每个人都应该重视的事。".into(), "Bǎohù huánjìng shì wǒmen měi gè rén dōu yīnggāi zhòngshì de shì.".into()),
            ("无论遇到什么困难，他都能保持冷静。".into(), "Wúlùn yùdào shénme kùnnan, tā dōu néng bǎochí lěngjìng.".into()),
            ("这次比赛锻炼了大家的团队合作能力。".into(), "Zhè cì bǐsài duànliàn le dàjiā de tuánduì hézuò nénglì.".into()),
            ("他一边听录音，一边认真做笔记。".into(), "Tā yìbiān tīng lùyīn, yìbiān rènzhēn zuò bǐjì.".into()),
            ("经过反复修改，这篇报告终于定稿了。".into(), "Jīngguò fǎnfù xiūgǎi, zhè piān bàogào zhōngyú dìnggǎo le.".into()),
            ("既然已经决定了，就应该全力以赴去做。".into(), "Jìrán yǐjīng juédìng le, jiù yīnggāi quánlìyǐfù qù zuò.".into()),
            ("老师耐心解答了同学们提出的每一个问题。".into(), "Lǎoshī nàixīn jiědá le tóngxuémen tíchū de měi yí gè wèntí.".into()),
            ("图书馆安静的环境非常适合专心阅读。".into(), "Túshūguǎn ānjìng de huánjìng fēicháng shìhé zhuānxīn yuèdú.".into()),
            ("他在工作之余还学习了摄影和绘画。".into(), "Tā zài gōngzuò zhīyú hái xuéxí le shèyǐng hé huìhuà.".into()),
            ("只有多与当地人交流，口语才能迅速进步。".into(), "Zhǐyǒu duō yǔ dāngdì rén jiāoliú, kǒuyǔ cái néng xùnsù jìnbù.".into()),
            ("这场突如其来的大雨打乱了我们的计划。".into(), "Zhè chǎng tūrúqílái de dàyǔ dǎluàn le wǒmen de jìhuà.".into()),
            ("提前做好充分准备，才能从容应对挑战。".into(), "Tíqián zuòhǎo chōngfèn zhǔnbèi, cái néng cóngróng yìngduì tiǎozhàn.".into()),
            ("现代科技的发展极大地便利了人们的出行。".into(), "Xiàndài kējì de fāzhǎn jídà de biànlì le rénmen de chūxíng.".into()),
            ("他虽然经验不多，但学习能力非常强。".into(), "Tā suīrán jīngyàn bù duō, dàn xuéxí nénglì fēicháng qiáng.".into()),
            ("沟通的关键在于先认真倾听对方的想法。".into(), "Gōutōng de guānjiàn zàiyú xiān rènzhēn qīngtīng duìfāng de xiǎngfǎ.".into()),
            ("这座城市的公共交通系统非常发达。".into(), "Zhè zuò chéngshì de gōnggòng jiāotōng xìtǒng fēicháng fādá.".into()),
            ("与其抱怨环境，不如主动改变自己的态度。".into(), "Yǔqí bàoyuàn huánjìng, bùrú zhǔdòng gǎibiàn zìjǐ de tàidù.".into()),
            ("经过几个月的努力，他的成绩有了明显提升。".into(), "Jīngguò jǐ gè yuè de nǔlì, tā de chéngjì yǒu le míngxiǎn tíshēng.".into()),
            ("养成每天阅读的好习惯让人受益终身。".into(), "Yǎngchéng měitiān yuèdú de hǎo xíguàn ràng rén shòuyì zhōngshēn.".into()),
            ("这次调查结果反映了消费者的真实需求。".into(), "Zhè cì diàochá jiéguǒ fǎnyìng le xiāofèizhě de zhēnshí xūqiú.".into()),
            ("他把这次失败看作一次宝贵的成长机会。".into(), "Tā bǎ zhè cì shībài kànzuò yí cì bǎoguì de chéngzhǎng jīhuì.".into()),
            ("在陌生的环境中独立生活锻炼了她的意志。".into(), "Zài mòshēng de huánjìng zhōng dúlì shēnghuó duànliàn le tā de yìzhì.".into()),
            ("合理安排作息时间有助于保持充沛精力。".into(), "Hélǐ ānpái zuòxī shíjiān yǒuzhùyú bǎochí chōngpèi jīnglì.".into()),
            ("大家一致认为这个方案既实用又经济。".into(), "Dàjiā yízhì rènwéi zhège fāng'àn jì shíyòng yòu jīngjì.".into()),
            ("随着年龄增长，他看问题变得更加客观了。".into(), "Suízhe niánlíng zēngzhǎng, tā kàn wèntí biànde gèngjiā kèguān le.".into()),
        ],
    }
}

fn ensure_sentence_with_pinyin(
    w: &WordWithSrs,
    lvl: &str,
    idx: usize,
    _subject_zh: &str,
    _subject_py: &str,
) -> (String, String) {
    if let Some(real) = pick_real_example(w, lvl) {
        return real;
    }
    let curated = curated_natural_sentences(lvl);
    curated[idx % curated.len()].clone()
}

struct CuratedReadingPassage {
    title: &'static str,
    sentences: [(&'static str, &'static str); 5],
}

fn curated_reading_passages(lvl: &str) -> Vec<CuratedReadingPassage> {
    match lvl {
        "1" => vec![
            CuratedReadingPassage {
                title: "阅读1：小李的一天 (HSK 1)",
                sentences: [
                    ("小李每天早上七点起床。", "Xiǎo Lǐ měitiān zǎoshang qī diǎn qǐchuáng."),
                    ("上午八点，他去学校学习汉语。", "Shàngwǔ bā diǎn, tā qù xuéxiào xuéxí Hànyǔ."),
                    ("中午十二点，他在学校吃午饭。", "Zhōngwǔ shí'èr diǎn, tā zài xuéxiào chī wǔfàn."),
                    ("下午三点，他和朋友一起喝茶。", "Xiàwǔ sān diǎn, tā hé péngyou yìqǐ hē chá."),
                    ("晚上他在家里看书，很高兴。", "Wǎnshang tā zài jiālǐ kànshū, hěn gāoxìng."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读2：去商店买东西 (HSK 1)",
                sentences: [
                    ("今天天气很热，妈妈想去商店。", "Jīntiān tiānqì hěn rè, māma xiǎng qù shāngdiàn."),
                    ("她买了三个大苹果和两个杯子。", "Tā mǎi le sān gè dà píngguǒ hé liǎng gè bēizi."),
                    ("我也买了一本汉语书。", "Wǒ yě mǎi le yì běn Hànyǔ shū."),
                    ("下午四点，我们一起回家。", "Xiàwǔ sì diǎn, wǒmen yìqǐ huí jiā."),
                    ("爸爸很喜欢我买的书。", "Bàba hěn xǐhuan wǒ mǎi de shū."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读3：医院看医生 (HSK 1)",
                sentences: [
                    ("王先生昨天下午去医院了。", "Wáng xiānsheng zuótiān xiàwǔ qù yīyuàn le."),
                    ("医生说今天四点回来。", "Yīshēng shuō jīntiān sì diǎn huílái."),
                    ("现在三点半，医生不在这里。", "Xiànzài sān diǎn bàn, yīshēng bú zài zhèlǐ."),
                    ("王先生在椅子上坐着喝水。", "Wáng xiānsheng zài yǐzi shàng zuò zhe hē shuǐ."),
                    ("明天上午他还要来医院。", "Míngtiān shàngwǔ tā hái yào lái yīyuàn."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读4：我的小猫 (HSK 1)",
                sentences: [
                    ("我家有一只很可爱的小猫。", "Wǒ jiā yǒu yì zhī hěn kě'ài de xiǎo māo."),
                    ("它今年两岁，非常喜欢睡觉。", "Tā jīnnián liǎng suì, fēicháng xǐhuan shuìjiào."),
                    ("每天早上它都喝一点儿牛奶。", "Měitiān zǎoshang tā dōu hē yìdiǎnr niúnǎi."),
                    ("妹妹很喜欢和它一起玩儿。", "Mèimei hěn xǐhuan hé tā yìqǐ wánr."),
                    ("下午小猫常常坐在桌子下面。", "Xiàwǔ xiǎo māo chángcháng zuò zài zhuōzi xiàmiàn."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读5：周末看电影 (HSK 1)",
                sentences: [
                    ("明天是星期天，我不去学校。", "Míngtiān shì xīngqītiān, wǒ bú qù xuéxiào."),
                    ("上午十点，我的中国朋友来我家。", "Shàngwǔ shí diǎn, wǒ de Zhōngguó péngyou lái wǒ jiā."),
                    ("中午我们在饭馆吃米饭和鱼。", "Zhōngwǔ wǒmen zài fànguǎn chī mǐfàn hé yú."),
                    ("下午两点，我们坐出租车去看电影。", "Xiàwǔ liǎng diǎn, wǒmen zuò chūzūchē qù kàn diànyǐng."),
                    ("那个电影很有意思，我们都很高兴。", "Nàge diànyǐng hěn yǒu yìsi, wǒmen dōu hěn gāoxìng."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读6：介绍我的家 (HSK 1)",
                sentences: [
                    ("我家有四口人：爸爸、妈妈、哥哥和我。", "Wǒ jiā yǒu sì kǒu rén: bàba, māma, gēge hé wǒ."),
                    ("爸爸是医生，每天早上八点去工作。", "Bàba shì yīshēng, měitiān zǎoshang bā diǎn qù gōngzuò."),
                    ("妈妈是汉语老师，她很喜欢读书。", "Māma shì Hànyǔ lǎoshī, tā hěn xǐhuan dúshū."),
                    ("哥哥今年二十岁，他在大学学习。", "Gēge jīnnián èrshí suì, tā zài dàxué xuéxí."),
                    ("今天晚上八点，我们一起看电视。", "Jīntiān wǎnshang bā diǎn, wǒmen yìqǐ kàn diànshì."),
                ],
            },
        ],
        "2" => vec![
            CuratedReadingPassage {
                title: "阅读1：周末计划 (HSK 2)",
                sentences: [
                    ("因为明天是星期六，所以我准备去北京旅游。", "Yīnwèi míngtiān shì xīngqīliù, suǒyǐ wǒ zhǔnbèi qù Běijīng lǚyóu."),
                    ("我打算坐高铁去，只要三个小时。", "Wǒ dǎsuàn zuò gāotiě qù, zhǐ yào sān gè xiǎoshí."),
                    ("虽然天气预报说会下雨，但是我还是很开心。", "Suīrán tiānqì yùbào shuō huì xiàyǔ, dànshì wǒ háishi hěn kāixīn."),
                    ("我已经买好了车票，也准备了衣服。", "Wǒ yǐjīng mǎihǎo le chēpiào, yě zhǔnbèi le yīfu."),
                    ("到了北京以后，我想先去吃烤鸭。", "Dào le Běijīng yǐhòu, wǒ xiǎng xiān qù chī kǎoyā."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读2：学习汉语 (HSK 2)",
                sentences: [
                    ("小王去年开始学习汉语。", "Xiǎo Wáng qùnián kāishǐ xuéxí Hànyǔ."),
                    ("他每天早上都读半个小时课文。", "Tā měitiān zǎoshang dōu dú bàn gè xiǎoshí kèwén."),
                    ("现在他的汉语说得比以前流利多了。", "Xiànzài tā de Hànyǔ shuō de bǐ yǐqián liúlì duō le."),
                    ("老师经常表扬他很认真。", "Lǎoshī jīngcháng biǎoyáng tā hěn rènzhēn."),
                    ("明年他打算去中国大学留学。", "Míngniān tā dǎsuàn qù Zhōngguó dàxué liúxué."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读3：在咖啡馆 (HSK 2)",
                sentences: [
                    ("今天是星期三，明天是妹妹的生日。", "Jīntiān shì xīngqīsān, míngtiān shì mèimei de shēngrì."),
                    ("我和哥哥在咖啡馆买生日礼物。", "Wǒ hé gēge zài kāfēiguǎn mǎi shēngrì lǐwù."),
                    ("我的咖啡已经喝完了，想再喝一杯。", "Wǒ de kāfēi yǐjīng hē wán le, xiǎng zài hē yì bēi."),
                    ("哥哥送给妹妹一块漂亮的手表。", "Gēge sòng gěi mèimei yí kuài piàoliang de shǒubiǎo."),
                    ("这件礼物不贵，妹妹一定会很喜欢。", "Zhè jiàn lǐwù bú guì, mèimei yídìng huì hěn xǐhuan."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读4：每天骑车去学校 (HSK 2)",
                sentences: [
                    ("学校离我家很近，走路只要十分钟。", "Xuéxiào lí wǒ jiā hěn jìn, zǒulù zhǐ yào shí fēnzhōng."),
                    ("不过我每天早上还是骑自行车去上课。", "Búguò wǒ měitiān zǎoshang háishi qí zìxíngchē qù shàngkè."),
                    ("今天早上外面下着大雨，所以我坐地铁去了。", "Jīntiān zǎoshang wàimiàn xià zhe dàyǔ, suǒyǐ wǒ zuò dìtiě qù le."),
                    ("我带了雨伞，衣服一点儿也没湿。", "Wǒ dài le yǔsǎn, yīfu yìdiǎnr yě méi shī."),
                    ("下课以后，雨已经停了，太阳出来了。", "Xiàkè yǐhòu, yǔ yǐjīng tíng le, tàiyáng chūlái le."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读5：考试准备 (HSK 2)",
                sentences: [
                    ("下个星期一有汉语考试，一共十道题。", "Xià gè xīngqīyī yǒu Hànyǔ kǎoshì, yígòng shí dào tí."),
                    ("昨天我做练习的时候，做错了两道题。", "Zuótiān wǒ zuò liànxí de shíhou, zuò cuò le liǎng dào tí."),
                    ("今天晚上我又复习了一遍生词。", "Jīntiān wǎnshang wǒ yòu fùxí le yí biàn shēngcí."),
                    ("这道题太难了，哥哥帮我讲得很清楚。", "Zhè dào tí tài nán le, gēge bāng wǒ jiǎng de hěn qīngchu."),
                    ("我觉得只要认真准备，考试就不会太难。", "Wǒ juéde zhǐyào rènzhēn zhǔnbèi, kǎoshì jiù bú huì tài nán."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读6：运动与健康 (HSK 2)",
                sentences: [
                    ("爷爷今年六十五岁了，身体非常好。", "Yéye jīnnián liùshíwǔ suì le, shēntǐ fēicháng hǎo."),
                    ("他每天早上六点起床去公园散步。", "Tā měitiān zǎoshang liù diǎn qǐchuáng qù gōngyuán sànbù."),
                    ("下午他常常和老朋友打篮球或者喝茶。", "Xiàwǔ tā chángcháng hé lǎo péngyou dǎ lánqiú huòzhě hē chá."),
                    ("爷爷每天都喝一杯牛奶，吃很多水果。", "Yéye měitiān dōu hē yì bēi niúnǎi, chī hěn duō shuǐguǒ."),
                    ("他比以前更健康，也比以前更爱笑了。", "Tā bǐ yǐqián gèng jiànkāng, yě bǐ yǐqián gèng ài xiào le."),
                ],
            },
        ],
        "3" | "4" => vec![
            CuratedReadingPassage {
                title: "阅读1：保持健康的好习惯",
                sentences: [
                    ("现在越来越多的人开始重视身体健康。", "Xiànzài yuèláiyuè duō de rén kāishǐ zhòngshì shēntǐ jiànkāng."),
                    ("小张虽然每天工作很忙，但是仍然坚持跑步。", "Xiǎo Zhāng suīrán měitiān gōngzuò hěn máng, dànshì réngrán jiānchí pǎobù."),
                    ("除了运动以外，他还注意每天早睡早起。", "Chúle yùndòng yǐwài, tā hái zhùyì měitiān zǎoshuì zǎoqǐ."),
                    ("三个月下来，他不仅瘦了一些，精力也更好了。", "Sān gè yuè xiàlái, tā bùjǐn shòu le yìxiē, jīnglì yě gèng hǎo le."),
                    ("他认为好习惯是提高工作效率的关键。", "Tā rènwéi hǎo xíguàn shì tígāo gōngzuò xiàolǜ de guānjiàn."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读2：高效学习的方法",
                sentences: [
                    ("在学习外语的过程中，方法往往比时间更重要。", "Zài xuéxí wàiyǔ de guòchéng zhōng, fāngfǎ wǎngwǎng bǐ shíjiān gèng zhòngyào."),
                    ("与其死记硬背生词，不如把词语放进句子里练习。", "Yǔqí sǐjì yìngbèi shēngcí, bùrú bǎ cíyǔ fàngjìn jùzi lǐ liànxí."),
                    ("遇到不懂的语法时，应该及时向老师请教。", "Yùdào bù dǒng de yǔfǎ shí, yīnggāi jíshí xiàng lǎoshī qǐngjiào."),
                    ("只要坚持每天复习，知识就能记得更牢固。", "Zhǐyào jiānchí měitiān fùxí, zhīshi jiù néng jì de gèng láogù."),
                    ("随着时间推移，你会发现自己进步很大。", "Suízhe shíjiān tuīyí, nǐ huì fāxiàn zìjǐ jìnbù hěn dà."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读3：饭后散步的好处",
                sentences: [
                    ("很多人觉得运动太累，其实走路也是很好的运动。", "Hěn duō rén juéde yùndòng tài lèi, qíshí zǒulù yě shì hěn hǎo de yùndòng."),
                    ("饭后散步不仅能帮助消化，还能让人放松心情。", "Fànhòu sànbù bùjǐn néng bāngzhù xiāohuà, hái néng ràng rén fàngsōng xīnqíng."),
                    ("不过走路时也要注意方法，不能走得太快。", "Búguò zǒulù shí yě yào zhùyì fāngfǎ, bù néng zǒu de tài kuài."),
                    ("如果走得太远或者太急，可能会对膝盖不好。", "Rúguǒ zǒu de tài yuǎn huòzhě tài jí, kěnéng huì duì xīgài bù hǎo."),
                    ("所以找到适合自己的速度和节奏最重要。", "Suǒyǐ zhǎodào shìhé zìjǐ de sùdù hé jiézòu zuì zhòngyào."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读4：身边的幸福",
                sentences: [
                    ("很多时候，我们总是在追求那些得不到的东西。", "Hěn duō shíhou, wǒmen zǒngshì zài zhuīqiú nàxiē débudào de dōngxi."),
                    ("因为太看重结果，人们常常忽略身边的快乐。", "Yīnwèi tài kànzhòng jiéguǒ, rénmen chángcháng hūlüè shēnbiān de kuàilè."),
                    ("其实幸福并不是金钱多少，而是一种内心感受。", "Qíshí xìngfú bìng bú shì jīnqián duōshao, ér shì yì zhǒng nèixīn gǎnshòu."),
                    ("只要用心去体会，就会发现生活处处充满阳光。", "Zhǐyào yòngxīn qù tǐhuì, jiù huì fāxiàn shēnghuó chùchù chōngmǎn yángguāng."),
                    ("学会珍惜眼前拥有的一切，人生才会更轻松。", "Xuéhuì zhēnxī yǎnqián yōngyǒu de yíqiè, rénshēng cái huì gèng qīngsōng."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读5：网购与实体店",
                sentences: [
                    ("随着网络的发展，越来越多人习惯在网上买东西。", "Suízhe wǎngluò de fāzhǎn, yuèláiyuè duō rén xíguàn zài wǎngshàng mǎi dōngxi."),
                    ("网购不仅选择非常丰富，而且价格往往更便宜。", "Wǎnggòu bùjǐn xuǎnzé fēicháng fēngfù, érqiě jiàgé wǎngwǎng gèng piányi."),
                    ("不过买衣服或者鞋子时，网购没法提前试穿。", "Búguò mǎi yīfu huòzhě xiézi shí, wǎnggòu méifǎ tíqián shìchuān."),
                    ("因此去商场逛街依然受到很多年轻人的欢迎。", "Yīncǐ qù shāngchǎng guàngjiē yīrán shòudào hěn duō niánqīngrén de huānyíng."),
                    ("把两种购物方式结合起来，生活变得更方便了。", "Bǎ liǎng zhǒng gòuwù fāngshì jiéhé qǐlái, shēnghuó biànde gèng fāngbiàn le."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读6：垃圾分类与环保",
                sentences: [
                    ("保护环境已经成为每个城市都非常关心的问题。", "Bǎohù huánjìng yǐjīng chéngwéi měi gè chéngshì dōu fēicháng guānxīn de wèntí."),
                    ("很多社区开始要求居民把生活垃圾分类投放。", "Hěn duō shèqū kāishǐ yāoqiú jūmín bǎ shēnghuó lājī fēnlèi tóufàng."),
                    ("刚开始大家觉得有点儿麻烦，不太习惯这样做。", "Gāng kāishǐ dàjiā juéde yǒudiǎnr máfan, bú tài xíguàn zhèyàng zuò."),
                    ("但是经过一段时间的宣传，居民越来越支持了。", "Dànshì jīngguò yí duàn shíjiān de xuānchuán, jūmín yuèláiyuè zhīchí le."),
                    ("大家明白只有共同努力，城市环境才会越来越好。", "Dàjiā míngbai zhǐyǒu gòngtóng nǔlì, chéngshì huánjìng cái huì yuèláiyuè hǎo."),
                ],
            },
        ],
        _ => vec![
            CuratedReadingPassage {
                title: "阅读1：数字时代与老年群体",
                sentences: [
                    ("数字技术的普及极大地提高了现代生活的效率。", "Shùzì jìshù de pǔjí jídà de tígāo le xiàndài shēnghuó de xiàolǜ."),
                    ("然而，对于不少老年人来说，智能手机操作依然困难。", "Rán'ér, duìyú bùshǎo lǎoniánrén láishuō, zhìnéng shǒujī cāozuò yīrán kùnnan."),
                    ("部分公共场所如果完全取消人工服务，会给他们带来不便。", "Bùfen gōnggòng chǎngsuǒ rúguǒ wánquán qǔxiāo réngōng fúwù, huì gěi tāmen dàilái búbiàn."),
                    ("因此，在推进科技创新的同时，保留传统渠道十分必要。", "Yīncǐ, zài tuījìn kējì chuàngxīn de tóngshí, bǎoliú chuántǒng qúdào shífēn bìyào."),
                    ("科技发展的最终目的，应当是让不同年龄的人都能受益。", "Kējì fāzhǎn de zuìzhōng mùdì, yīngdāng shì ràng bùtóng niánlíng de rén dōu néng shòuyì."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读2：碎片阅读与深度思考",
                sentences: [
                    ("如今很多人习惯利用碎片时间浏览短视频和新闻。", "Rújīn hěn duō rén xíguàn lìyòng suìpiàn shíjiān liúlǎn duǎn shìpín hé xīnwén."),
                    ("这种获取信息的方式虽然快速，却容易让人缺乏耐心。", "Zhè zhǒng huòqǔ xìnxī de fāngshì suīrán kuàisù, què róngyì ràng rén quēfá nàixīn."),
                    ("长期沉迷于浅层信息，往往会削弱独立思考的能力。", "Chángqī chénmí yú qiǎncéng xìnxī, wǎngwǎng huì xuēruò dúlì sīkǎo de nénglì."),
                    ("相比之下，完整地读完一本好书更能沉淀思想。", "Xiāngbǐ zhīxià, wánzhěng de dúwán yì běn hǎo shū gèng néng chéndiàn sīxiǎng."),
                    ("合理分配娱乐与深度阅读的时间，才能真正拓宽视野。", "Hélǐ fēnpèi yúlè yǔ shēndù yuèdú de shíjiān, cái néng zhēnzhèng tuòkuān shìyě."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读3：传统文化的创新表达",
                sentences: [
                    ("近年来，越来越多传统手工艺重新走进年轻人的视野。", "Jìnnián lái, yuèláiyuè duō chuántǒng shǒugōngyì chóngxīn zǒujìn niánqīngrén de shìyě."),
                    ("许多博物馆通过文创产品，把历史元素融入日常生活。", "Xǔduō bówùguǎn tōngguò wénchuàng chǎnpǐn, bǎ lìshǐ yuánsù róngrù rìcháng shēnghuó."),
                    ("不过，商业开发如果只追求短期利润，就会失去文化灵魂。", "Búguò, shāngyè kāifā rúguǒ zhǐ zhuīqiú duǎnqī lìrùn, jiù huì shīqù wénhuà línghún."),
                    ("真正的传承既要尊重历史本真，也要贴近当代审美。", "Zhēnzhèng de chuánchéng jì yào zūnzhòng lìshǐ běnzhēn, yě yào tiējìn dāngdài shěnměi."),
                    ("唯有守正创新，传统艺术才能焕发出持久的生命力。", "Wéiyǒu shǒuzhèng chuàngxīn, chuántǒng yìshù cái néng huànfā chū chíjiǔ de shēngmìnglì."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读4：城市公共空间的价值",
                sentences: [
                    ("衡量一座城市是否宜居，不能只看高楼大厦的数量。", "Héngliáng yí zuò chéngshì shìfǒu yíjū, bù néng zhǐ kàn gāolóu dàshà de shùliàng."),
                    ("公园、图书馆和步行街等公共空间同样至关重要。", "Gōngyuán, túshūguǎn hé bùxíngjiē děng gōnggòng kōngjiān tóngyàng zhìguān zhòngyào."),
                    ("这些场所为市民提供了交流、休息和参与文化活动的机会。", "Zhèxiē chǎngsuǒ wèi shìmín tígōng le jiāoliú, xiūxi hé cānyù wénhuà huódòng de jīhuì."),
                    ("规划城市时，应当优先考虑社会效益与人文关怀。", "Guīhuà chéngshì shí, yīngdāng yōuxiān kǎolǜ shèhuì xiàoyì yǔ rénwén guānhuái."),
                    ("充满温度的公共环境，能显著增强居民的归属感。", "Chōngmǎn wēndù de gōnggòng huánjìng, néng xiǎnzhù zēngqiáng jūmín de guīshǔgǎn."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读5：面对挫折的心理韧性",
                sentences: [
                    ("在职业发展过程中，没有人能够保证自己一帆风顺。", "Zài zhíyè fāzhǎn guòchéng zhōng, méiyǒu rén nénggòu bǎozhèng zìjǐ yìfān fēngshùn."),
                    ("面对失败时，一味抱怨外界环境往往无济于事。", "Miànduì shībài shí, yíwèi bàoyuàn wàijiè huánjìng wǎngwǎng wújìyúshì."),
                    ("懂得复盘总结经验的人，能更快找到问题的根源。", "Dǒngde fùpán zǒngjié jīngyàn de rén, néng gèng kuài zhǎodào wèntí de gēnyuán."),
                    ("适度的挫折反而有助于磨炼一个人的抗压能力。", "Shìdù de cuòzhé fǎn'ér yǒuzhùyú móliàn yí gè rén de kàngyā nénglì."),
                    ("保持理性与乐观的心态，才能在长期竞争中走得更远。", "Bǎochí lǐxìng yǔ lèguān de xīntài, cái néng zài chángqī jìngzhēng zhōng zǒu de gèng yuǎn."),
                ],
            },
            CuratedReadingPassage {
                title: "阅读6：绿色发展与生态平衡",
                sentences: [
                    ("过去一些地区为了追求经济增长，忽略了生态保护。", "Guòqù yìxiē dìqū wèile zhuīqiú jīngjì zēngzhǎng, hūlüè le shēngtài bǎohù."),
                    ("事实证明，破坏环境最终会付出更加沉重的代价。", "Shìshí zhèngmíng, pòhuài huánjìng zuìzhōng huì fùchū gèngjiā chénzhòng de dàijià."),
                    ("近年来，清洁能源与低碳技术得到了越来越多的重视。", "Jìnnián lái, qīngjié néngyuán yǔ dītàn jìshù dédào le yuèláiyuè duō de zhòngshì."),
                    ("推动绿色转型不仅能改善空气质量，也能创造新的产业机遇。", "Tuīdòng lǜsè zhuǎnxíng bùjǐn néng gǎishàn kōngqì zhìliàng, yě néng chuàngzào xīn de chǎnyè jīyù."),
                    ("实现人与自然和谐共生，是社会可持续发展的必由之路。", "Shíxiàn rén yǔ zìrán héxié gòngshēng, shì shèhuì kě chíxù fāzhǎn de bìyóu zhī lù."),
                ],
            },
        ],
    }
}

struct TfMutationResult {
    prompt_zh: String,
    prompt_pinyin: String,
    is_true: bool,
    explanation_vi: String,
    error_highlight: String,
    corrected_zh: String,
    corrected_pinyin: String,
    grammar_tip: String,
}

fn mutate_sentence_tf(
    sentence: &str,
    sentence_py: &str,
    _lvl: &str,
    make_false: bool,
    _idx: usize,
) -> TfMutationResult {
    let tip = "Mẹo Đọc hiểu Đúng/Sai: gạch chân từ chỉ thời gian, số lượng, phủ định (不/没) và đối chiếu trực tiếp với câu gốc trong đoạn văn.".to_string();
    if !make_false {
        return TfMutationResult {
            prompt_zh: sentence.to_string(),
            prompt_pinyin: sentence_py.to_string(),
            is_true: true,
            explanation_vi: format!(
                "Đúng với câu gốc trong đoạn văn: 「{sentence}」 (thông tin trùng khớp hoàn toàn)."
            ),
            error_highlight: String::new(),
            corrected_zh: sentence.to_string(),
            corrected_pinyin: sentence_py.to_string(),
            grammar_tip: tip,
        };
    }
    let rules: &[(&str, &str, &str, &str, &str)] = &[
        ("高铁", "飞机", "gāotiě", "fēijī", "Đoạn văn nhắc đến 高铁 (tàu cao tốc), không phải 飞机."),
        ("飞机", "高铁", "fēijī", "gāotiě", "Đoạn văn nhắc đến 飞机 (máy bay), không phải 高铁."),
        ("三个小时", "五个小时", "sān gè xiǎoshí", "wǔ gè xiǎoshí", "Thời gian trong đoạn văn là 三个小时, không phải 五个小时."),
        ("半个小时", "两个小时", "bàn gè xiǎoshí", "liǎng gè xiǎoshí", "Đoạn văn nêu 半个小时 (nửa tiếng), không phải 两个小时."),
        ("三个", "五个", "sān gè", "wǔ gè", "Số lượng trong đoạn văn là 三个, không phải 五个."),
        ("两个", "四个", "liǎng gè", "sì gè", "Số lượng trong đoạn văn là 两个, không phải 四个."),
        ("七点", "九点", "qī diǎn", "jiǔ diǎn", "Giờ trong đoạn văn là 七点 (7 giờ), không phải 九点 (9 giờ)."),
        ("八点", "十点", "bā diǎn", "shí diǎn", "Giờ trong đoạn văn là 八点 (8 giờ), không phải 十点 (10 giờ)."),
        ("十二点", "十一点", "shí'èr diǎn", "shíyī diǎn", "Giờ trong đoạn văn là 十二点 (12 giờ), không phải 十一点."),
        ("三点", "五点", "sān diǎn", "wǔ diǎn", "Giờ trong đoạn văn là 三点 (3 giờ), không phải 五点."),
        ("四点", "六点", "sì diǎn", "liù diǎn", "Giờ trong đoạn văn là 四点 (4 giờ), không phải 六点."),
        ("很容易", "很难", "hěn róngyì", "hěn nán", "Đoạn văn nêu 很容易, không phải 很难."),
        ("很难", "很容易", "hěn nán", "hěn róngyì", "Đoạn văn nêu 很难, không phải 很容易."),
        ("很热", "很冷", "hěn rè", "hěn lěng", "Đoạn văn nêu 很热 (rất nóng), không phải 很冷 (rất lạnh)."),
        ("很冷", "很热", "hěn lěng", "hěn rè", "Đoạn văn nêu 很冷 (rất lạnh), không phải 很热 (rất nóng)."),
        ("很喜欢", "不喜欢", "hěn xǐhuan", "bù xǐhuan", "Đoạn văn nêu 很喜欢, câu hỏi phủ định 不喜欢."),
        ("不喜欢", "很喜欢", "bù xǐhuan", "hěn xǐhuan", "Đoạn văn nêu 不喜欢, câu hỏi đổi thành 很喜欢."),
        ("学会了", "还没学会", "xuéhuì le", "hái méi xuéhuì", "Đoạn văn nêu 学会了, câu hỏi đổi thành 还没学会."),
        ("很感兴趣", "不感兴趣", "hěn gǎn xìngqù", "bù gǎn xìngqù", "Đoạn văn nêu 很感兴趣, câu hỏi phủ định 不感兴趣."),
        ("很高兴", "不高兴", "hěn gāoxìng", "bù gāoxìng", "Đoạn văn nêu 很高兴, câu hỏi đổi thành 不高兴."),
        ("很开心", "不开心", "hěn kāixīn", "bù kāixīn", "Đoạn văn nêu 很开心, câu hỏi đổi thành 不开心."),
        ("每天", "不常", "měitiān", "bù cháng", "Đoạn văn nêu 每天 (mỗi ngày), câu hỏi đổi thành 不常 (không thường)."),
        ("非常", "不太", "fēicháng", "bú tài", "Đoạn văn nêu 非常 (rất), câu hỏi đổi thành 不太."),
        ("昨天", "明天", "zuótiān", "míngtiān", "Đoạn văn nêu 昨天 (hôm qua), câu hỏi đổi thành 明天 (ngày mai)."),
        ("不想", "很想", "bù xiǎng", "hěn xiǎng", "Đoạn văn nêu 不想, câu hỏi đổi thành 很想."),
        ("想去", "不想去", "xiǎng qù", "bù xiǎng qù", "Đoạn văn nêu 想去, câu hỏi phủ định 不想去."),
        ("很", "不太", "hěn", "bú tài", "Đoạn văn dùng 很 (rất), câu hỏi đổi thành 不太."),
        ("坚持", "放弃", "jiānchí", "fàngqì", "Đoạn văn nêu 坚持 (kiên trì), câu hỏi đổi thành 放弃 (từ bỏ)."),
        ("更重要", "不重要", "gèng zhòngyào", "bú zhòngyào", "Đoạn văn nêu 更重要 (quan trọng hơn), câu hỏi đổi thành 不重要."),
        ("很大", "很小", "hěn dà", "hěn xiǎo", "Đoạn văn nêu 很大 (rất lớn), câu hỏi đổi thành 很小 (rất nhỏ)."),
    ];

    for &(from, to, py_from, py_to, note) in rules {
        if sentence.contains(from) {
            return TfMutationResult {
                prompt_zh: sentence.replacen(from, to, 1),
                prompt_pinyin: sentence_py.replacen(py_from, py_to, 1),
                is_true: false,
                explanation_vi: format!(
                    "Câu gốc trong đoạn văn là 「{sentence}」. Câu hỏi đã đổi 「{from}」 thành 「{to}」. {note}"
                ),
                error_highlight: to.to_string(),
                corrected_zh: sentence.to_string(),
                corrected_pinyin: sentence_py.to_string(),
                grammar_tip: tip,
            };
        }
    }

    TfMutationResult {
        prompt_zh: sentence.to_string(),
        prompt_pinyin: sentence_py.to_string(),
        is_true: true,
        explanation_vi: format!(
            "Đúng với câu gốc trong đoạn văn: 「{sentence}」 (thông tin trùng khớp hoàn toàn)."
        ),
        error_highlight: String::new(),
        corrected_zh: sentence.to_string(),
        corrected_pinyin: sentence_py.to_string(),
        grammar_tip: tip,
    }
}

#[derive(Clone)]
struct MutatedGrammar {
    wrong_sentence: String,
    wrong_pinyin: String,
    error_highlight: String,
    corrected_zh: String,
    corrected_pinyin: String,
    translation_vi: String,
    explanation: String,
    grammar_tip: String,
}

fn build_grammar_error_pool(lvl: &str, seed_salt: u64) -> Vec<MutatedGrammar> {
    // (wrong, wrong_py, error_highlight, corrected_zh, corrected_py, translation_vi, explanation, grammar_tip)
    type GrammarTpl = (&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str);

    let hsk1_templates: &[GrammarTpl] = &[
        (
            "今天天气很非常热。",
            "Jīntiān tiānqì hěn fēicháng rè.",
            "很非常",
            "今天天气非常热。",
            "Jīntiān tiānqì fēicháng rè.",
            "Hôm nay thời tiết vô cùng nóng.",
            "Không dùng hai phó từ chỉ mức độ '很' và '非常' đứng liền nhau trước cùng một tính từ.",
            "Chỉ chọn 1 phó từ mức độ: 很热 hoặc 非常热.",
        ),
        (
            "我们在学校学习汉语在昨天。",
            "Wǒmen zài xuéxiào xuéxí Hànyǔ zài zuótiān.",
            "在昨天",
            "我们昨天在学校学习汉语。",
            "Wǒmen zuótiān zài xuéxiào xuéxí Hànyǔ.",
            "Hôm qua chúng tôi học tiếng Trung ở trường.",
            "Trạng ngữ chỉ thời gian ('昨天') không đứng cuối câu và không đi kèm '在', phải đặt trước động từ (sau hoặc trước chủ ngữ).",
            "Trật tự chuẩn: Chủ ngữ + Thời gian + 在 + Địa điểm + Động từ.",
        ),
        (
            "请问现在几了点？",
            "Qǐngwèn xiànzài jǐ le diǎn?",
            "几了点",
            "请问现在几点了？",
            "Qǐngwèn xiànzài jǐ diǎn le?",
            "Xin hỏi bây giờ mấy giờ rồi?",
            "Trợ từ ngữ khí '了' đặt ở cuối câu hỏi giờ, không chèn vào giữa '几' và '点'.",
            "Công thức hỏi giờ: 现在几点了？",
        ),
        (
            "我昨天买了一书。",
            "Wǒ zuótiān mǎi le yì shū.",
            "一书",
            "我昨天买了一本书。",
            "Wǒ zuótiān mǎi le yì běn shū.",
            "Hôm qua tôi đã mua một quyển sách.",
            "Trong tiếng Trung, giữa số từ ('一') và danh từ ('书') bắt buộc phải có lượng từ phù hợp ('本').",
            "Công thức: Số từ + Lượng từ + Danh từ (一本书).",
        ),
        (
            "他喜欢很看书。",
            "Tā xǐhuan hěn kànshū.",
            "喜欢很",
            "他很喜欢看书。",
            "Tā hěn xǐhuan kànshū.",
            "Anh ấy rất thích đọc sách.",
            "Phó từ mức độ '很' luôn đứng TRƯỚC động từ tâm lý ('喜欢'), không đứng sau.",
            "Công thức: 很 + Động từ tâm lý (很喜欢, 很想).",
        ),
        (
            "我没去昨天北京。",
            "Wǒ méi qù zuótiān Běijīng.",
            "昨天",
            "我昨天没去北京。",
            "Wǒ zuótiān méi qù Běijīng.",
            "Hôm qua tôi không đi Bắc Kinh.",
            "Từ chỉ thời gian ('昨天') phải đặt trước cụm động từ phủ định ('没去'), không tách giữa động từ và tân ngữ.",
            "Công thức: Chủ ngữ + Thời gian + 没 + Động từ + Tân ngữ.",
        ),
        (
            "她是老师我的。",
            "Tā shì lǎoshī wǒ de.",
            "老师我的",
            "她是我的老师。",
            "Tā shì wǒ de lǎoshī.",
            "Cô ấy là giáo viên của tôi.",
            "Định ngữ sở hữu ('我的') bắt buộc đứng TRƯỚC danh từ trung tâm ('老师'), ngược với thứ tự tiếng Việt.",
            "Công thức sở hữu: Người/Vật + 的 + Danh từ (我的老师).",
        ),
        (
            "你喝茶吗还是咖啡？",
            "Nǐ hē chá ma háishi kāfēi?",
            "吗",
            "你喝茶还是喝咖啡？",
            "Nǐ hē chá háishi hē kāfēi?",
            "Bạn uống trà hay uống cà phê?",
            "Câu hỏi lựa chọn đã dùng '还是' (hay là) thì KHÔNG được thêm trợ từ '吗' vào câu.",
            "A 还是 B？ tuyệt đối không đi cùng 吗.",
        ),
        (
            "我家有五人。",
            "Wǒ jiā yǒu wǔ rén.",
            "五人",
            "我家有五口人。",
            "Wǒ jiā yǒu wǔ kǒu rén.",
            "Nhà tôi có năm người.",
            "Sau số từ ('五') khi đếm người trong gia đình cần có lượng từ '口' (hoặc '个').",
            "Nói số thành viên gia đình: Số từ + 口人 (五口人).",
        ),
        (
            "他不有汉语书。",
            "Tā bù yǒu Hànyǔ shū.",
            "不有",
            "他没有汉语书。",
            "Tā méiyǒu Hànyǔ shū.",
            "Anh ấy không có sách tiếng Trung.",
            "Động từ '有' (có) luôn phủ định bằng '没' thành '没有', tuyệt đối không dùng '不有'.",
            "Phủ định của 有 luôn là 没有 (không bao giờ là 不有).",
        ),
        (
            "明天我去不学校。",
            "Míngtiān wǒ qù bù xuéxiào.",
            "去不",
            "明天我不去学校。",
            "Míngtiān wǒ bú qù xuéxiào.",
            "Ngày mai tôi không đi học.",
            "Phó từ phủ định '不' phải đứng TRƯỚC động từ ('不去'), không đứng sau động từ.",
            "Công thức phủ định: 不 + Động từ (不去).",
        ),
        (
            "这是谁书？",
            "Zhè shì shéi shū?",
            "谁书",
            "这是谁的书？",
            "Zhè shì shéi de shū?",
            "Đây là sách của ai?",
            "Khi hỏi sở hữu 'của ai', cần thêm trợ từ kết cấu '的' giữa '谁' và danh từ ('谁的书').",
            "Công thức: 谁的 + Danh từ (谁的书).",
        ),
    ];

    let hsk2_templates: &[GrammarTpl] = &[
        (
            "他比我很高一点儿。",
            "Tā bǐ wǒ hěn gāo yìdiǎnr.",
            "很高",
            "他比我高一点儿。",
            "Tā bǐ wǒ gāo yìdiǎnr.",
            "Anh ấy cao hơn tôi một chút.",
            "Trong câu so sánh 'A 比 B + Tính từ', không được đặt '很', '非常' trước tính từ.",
            "Công thức so sánh: A 比 B + Tính từ (+ 一点儿 / 得多).",
        ),
        (
            "你喝茶或者喝咖啡吗？",
            "Nǐ hē chá huòzhě hē kāfēi ma?",
            "或者",
            "你喝茶还是喝咖啡？",
            "Nǐ hē chá háishi hē kāfēi?",
            "Bạn uống trà hay uống cà phê?",
            "'或者' chỉ dùng trong câu trần thuật (mang nghĩa 'hoặc là'). Trong câu hỏi lựa chọn phải dùng '还是' và bỏ '吗'.",
            "Câu hỏi dùng 还是; câu kể dùng 或者.",
        ),
        (
            "我吃过已经早饭了。",
            "Wǒ chī guo yǐjīng zǎofàn le.",
            "吃过已经",
            "我已经吃过早饭了。",
            "Wǒ yǐjīng chī guo zǎofàn le.",
            "Tôi đã ăn sáng rồi.",
            "Phó từ '已经' (đã) bắt buộc đứng TRƯỚC động từ ('已经吃过'), không chen giữa động từ và tân ngữ.",
            "Công thức: Chủ ngữ + 已经 + Động từ + 了/过.",
        ),
        (
            "虽然今天很冷，但是所以他去了。",
            "Suīrán jīntiān hěn lěng, dànshì suǒyǐ tā qù le.",
            "但是所以",
            "虽然今天很冷，但是他去了。",
            "Suīrán jīntiān hěn lěng, dànshì tā qù le.",
            "Tuy hôm nay rất lạnh, nhưng anh ấy vẫn đi.",
            "Cặp liên từ nhượng bộ là '虽然……但是……'. Không ghép cả '但是' (nhưng) và '所以' (cho nên) vào cùng một vế.",
            "Nhớ cặp: 虽然……但是…… (tuy… nhưng…) và 因为……所以…… (vì… nên…).",
        ),
        (
            "因为下雨，但是我没去商店。",
            "Yīnwèi xiàyǔ, dànshì wǒ méi qù shāngdiàn.",
            "但是",
            "因为下雨，所以我没去商店。",
            "Yīnwèi xiàyǔ, suǒyǐ wǒ méi qù shāngdiàn.",
            "Vì trời mưa nên tôi không đi cửa hàng.",
            "Vế đầu dùng '因为' (vì) thì vế sau phải dùng '所以' (nên) để chỉ nhân quả, không dùng '但是' (nhưng).",
            "Cặp nhân quả cố định: 因为……所以…….",
        ),
        (
            "他正在看电视着呢。",
            "Tā zhèngzài kàn diànshì zhe ne.",
            "看电视着",
            "他正在看着电视呢。",
            "Tā zhèngzài kàn zhe diànshì ne.",
            "Anh ấy đang xem ti vi đấy.",
            "Trợ từ động thái '着' phải gắn ngay sau ĐỘNG TỪ ('看着'), không đặt sau tân ngữ ('电视').",
            "Công thức: 正在 + Động từ + 着 + Tân ngữ + 呢.",
        ),
        (
            "我从学校到家很近。",
            "Wǒ cóng xuéxiào dào jiā hěn jìn.",
            "从学校到家",
            "学校离我家很近。",
            "Xuéxiào lí wǒ jiā hěn jìn.",
            "Trường học cách nhà tôi rất gần.",
            "Khi diễn tả khoảng cách gần/xa giữa hai địa điểm, tiếng Trung dùng giới từ '离' (cách), không dùng '从……到……'.",
            "Công thức khoảng cách: A 离 B + 很近 / 很远.",
        ),
        (
            "他跑得很快非常。",
            "Tā pǎo de hěn kuài fēicháng.",
            "很快非常",
            "他跑得非常快。",
            "Tā pǎo de fēicháng kuài.",
            "Anh ấy chạy rất nhanh.",
            "Phó từ mức độ ('非常') phải đứng trước tính từ ('快') và không dùng chồng chéo với '很'.",
            "Bổ ngữ trạng thái: Động từ + 得 + 很/非常 + Tính từ.",
        ),
        (
            "你去过北京了没？",
            "Nǐ qù guo Běijīng le méi?",
            "了没",
            "你去过北京没有？",
            "Nǐ qù guo Běijīng méiyǒu?",
            "Bạn đã từng đi Bắc Kinh chưa?",
            "Khi hỏi kinh nghiệm bằng '过', cuối câu dùng '没有？' (hoặc '吗？'), không dùng '了没' cùng lúc với '过'.",
            "Hỏi kinh nghiệm: Động từ + 过 + Tân ngữ + 没有？",
        ),
        (
            "我比他高得多一点儿。",
            "Wǒ bǐ tā gāo de duō yìdiǎnr.",
            "得多一点儿",
            "我比他高一点儿。",
            "Wǒ bǐ tā gāo yìdiǎnr.",
            "Tôi cao hơn anh ấy một chút.",
            "'得多' (hơn nhiều) và '一点儿' (một chút) mâu thuẫn về mức độ, chỉ được chọn một trong hai.",
            "So sánh chênh ít dùng 一点儿; chênh nhiều dùng 得多.",
        ),
        (
            "每星期天我都工作。",
            "Měi xīngqītiān wǒ dōu gōngzuò.",
            "每星期天",
            "每个星期天我都工作。",
            "Měi gè xīngqītiān wǒ dōu gōngzuò.",
            "Chủ nhật nào tôi cũng làm việc.",
            "Danh từ chỉ thứ/tuần ('星期天') khi đi sau '每' cần có lượng từ '个' ('每个星期天').",
            "Công thức: 每个星期 / 每个星期天 + 都……",
        ),
        (
            "这是我最很喜欢的颜色。",
            "Zhè shì wǒ zuì hěn xǐhuan de yánsè.",
            "最很",
            "这是我最喜欢的颜色。",
            "Zhè shì wǒ zuì xǐhuan de yánsè.",
            "Đây là màu sắc tôi thích nhất.",
            "Không dùng hai phó từ mức độ '最' (nhất) và '很' (rất) liền nhau.",
            "Chỉ dùng 1 phó từ: 最喜欢 (thích nhất).",
        ),
    ];

    let mid_templates: &[GrammarTpl] = &[
        (
            "他越来越很忙了。",
            "Tā yuèláiyuè hěn máng le.",
            "越来越很",
            "他越来越忙了。",
            "Tā yuèláiyuè máng le.",
            "Anh ấy ngày càng bận rồi.",
            "Sau cấu trúc 越来越 (ngày càng...) bản thân nó đã mang nghĩa mức độ tăng dần, KHÔNG được thêm phó từ 很 hoặc 非常 đứng trước tính từ.",
            "Công thức đúng: 越来越 + Tính từ / Động từ tâm lý (không chèn 很).",
        ),
        (
            "这件衣服极了漂亮。",
            "Zhè jiàn yīfu jíle piàoliang.",
            "极了漂亮",
            "这件衣服漂亮极了。",
            "Zhè jiàn yīfu piàoliang jíle.",
            "Bộ quần áo này đẹp cực kỳ.",
            "极了 là bổ ngữ mức độ nên bắt buộc đứng SAU tính từ, không đứng trước.",
            "Công thức đúng: Tính từ + 极了 (VD: 甜极了, 漂亮极了).",
        ),
        (
            "他睡觉了八个小时。",
            "Tā shuìjiào le bā gè xiǎoshí.",
            "睡觉了八个小时",
            "他睡了八个小时觉。",
            "Tā shuì le bā gè xiǎoshí jiào.",
            "Anh ấy đã ngủ tám tiếng đồng hồ.",
            "'睡觉' là động từ ly hợp (睡 = động từ, 觉 = tân ngữ). Bổ ngữ thời lượng '八个小时' phải chèn vào GIỮA '睡' và '觉'.",
            "Động từ ly hợp + thời lượng: 睡了 + [thời lượng] + 觉.",
        ),
        (
            "我听懂不老师的话。",
            "Wǒ tīng dǒng bù lǎoshī de huà.",
            "听懂不",
            "我听不懂老师的话。",
            "Wǒ tīng bù dǒng lǎoshī de huà.",
            "Tôi nghe không hiểu lời thầy/cô giáo nói.",
            "Trong bổ ngữ khả năng phủ định, 不 phải đặt GIỮA động từ và kết quả (động từ + 不 + kết quả), không đặt ở cuối.",
            "Công thức đúng: 听不懂 / 看不清楚.",
        ),
        (
            "外面起下雨来了。",
            "Wàimiàn qǐ xiàyǔ lái le.",
            "起下雨来",
            "外面下起雨来了。",
            "Wàimiàn xià qǐ yǔ lái le.",
            "Bên ngoài bắt đầu đổ mưa rồi.",
            "Khi động từ ly hợp '下雨' kết hợp bổ ngữ xu hướng '起来', phải tách '下' và '雨' ra: '下起雨来了'.",
            "Công thức: 下起雨来了 (tách động từ ly hợp quanh 起).",
        ),
        (
            "他把去了学校。",
            "Tā bǎ qù le xuéxiào.",
            "把去了",
            "他去学校了。",
            "Tā qù xuéxiào le.",
            "Anh ấy đi đến trường rồi.",
            "Câu chữ '把' đòi hỏi sau '把' phải có TÂN NGỮ xác định bị tác động và động từ mang tính xử lý (không dùng '把' với '去' không tân ngữ).",
            "Công thức câu chữ 把: Chủ ngữ + 把 + Tân ngữ + Động từ + Thành phần khác.",
        ),
        (
            "为了我每天运动身体健康。",
            "Wèile wǒ měitiān yùndòng shēntǐ jiànkāng.",
            "为了我每天运动",
            "为了身体健康，我每天运动。",
            "Wèile shēntǐ jiànkāng, wǒ měitiān yùndòng.",
            "Để cơ thể khỏe mạnh, ngày nào tôi cũng tập thể dục.",
            "Giới từ '为了' (để/vì) phải đứng ngay trước mục đích ('身体健康'), rồi mới đến mệnh đề hành động ('我每天运动').",
            "Công thức: 为了 + [Mục đích], + [Hành động].",
        ),
        (
            "这个问题被解决了他。",
            "Zhège wèntí bèi jiějué le tā.",
            "被解决了他",
            "这个问题被他解决了。",
            "Zhège wèntí bèi tā jiějué le.",
            "Vấn đề này đã được anh ấy giải quyết rồi.",
            "Trong câu chữ '被', tác nhân thực hiện hành động ('他') phải đứng NGAY SAU '被' và trước động từ.",
            "Công thức câu bị động: Chủ ngữ + 被 + (Tác nhân) + Động từ + 了.",
        ),
        (
            "他不但会说汉语，但是会写汉字。",
            "Tā búdàn huì shuō Hànyǔ, dànshì huì xiě Hànzì.",
            "但是",
            "他不但会说汉语，而且会写汉字。",
            "Tā búdàn huì shuō Hànyǔ, érqiě huì xiě Hànzì.",
            "Anh ấy không những biết nói tiếng Trung mà còn biết viết chữ Hán.",
            "Cặp liên từ tăng tiến cố định là '不但……而且……' (không những… mà còn…), không nối bằng '但是' (nhưng).",
            "Nhớ cặp tăng tiến: 不但……而且……",
        ),
        (
            "我一边听音乐，一边着写作业。",
            "Wǒ yìbiān tīng yīnyuè, yìbiān zhe xiě zuòyè.",
            "一边着",
            "我一边听音乐，一边写作业。",
            "Wǒ yìbiān tīng yīnyuè, yìbiān xiě zuòyè.",
            "Tôi vừa nghe nhạc vừa làm bài tập.",
            "Cấu trúc '一边……一边……' đã biểu thị hai hành động song song, không thêm '着' ngay sau '一边'.",
            "Công thức: 一边 + Động từ 1, 一边 + Động từ 2.",
        ),
        (
            "我对中国历史很兴趣。",
            "Wǒ duì Zhōngguó lìshǐ hěn xìngqù.",
            "很兴趣",
            "我对中国历史很感兴趣。",
            "Wǒ duì Zhōngguó lìshǐ hěn gǎn xìngqù.",
            "Tôi rất có hứng thú với lịch sử Trung Quốc.",
            "'兴趣' là danh từ, muốn dùng sau '很' để làm vị ngữ cần động từ '感' tạo thành cụm '感兴趣' (hoặc '有兴趣').",
            "Cụm cố định: 对……很感兴趣 / 对……有兴趣.",
        ),
        (
            "除了小王，大家都来了吗了？",
            "Chúle Xiǎo Wáng, dàjiā dōu lái le ma le?",
            "吗了",
            "除了小王，大家都来了吗？",
            "Chúle Xiǎo Wáng, dàjiā dōu lái le ma?",
            "Ngoài Tiểu Vương ra, mọi người đều đến cả rồi chứ?",
            "Trợ từ nghi vấn '吗' luôn đứng ở vị trí cuối cùng của câu hỏi, không thêm '了' phía sau '吗'.",
            "Thứ tự trợ từ cuối câu: ……了 + 吗？",
        ),
    ];

    let adv_templates: &[GrammarTpl] = &[
        (
            "他之所以成功，因为从来不放弃。",
            "Tā zhīsuǒyǐ chénggōng, yīnwèi cónglái bù fàngqì.",
            "因为",
            "他之所以成功，是因为从来不放弃。",
            "Tā zhīsuǒyǐ chénggōng, shì yīnwèi cónglái bù fàngqì.",
            "Sở dĩ anh ấy thành công là vì chưa bao giờ bỏ cuộc.",
            "Cấu trúc giải thích nguyên nhân trang trọng '之所以……是因为……' bắt buộc có '是' trước '因为' ở vế sau.",
            "Nhớ cặp chuẩn: 之所以 + [Kết quả], 是因为 + [Nguyên nhân].",
        ),
        (
            "与其在家等消息，不如不亲自去问。",
            "Yǔqí zài jiā děng xiāoxi, bùrú bù qīnzì qù wèn.",
            "不如不",
            "与其在家等消息，不如亲自去问。",
            "Yǔqí zài jiā děng xiāoxi, bùrú qīnzì qù wèn.",
            "Thà tự mình đi hỏi còn hơn ngồi nhà chờ tin.",
            "Trong '与其 A，不如 B' (thà chọn B còn hơn A), vế sau '不如' là phương án được khuyên chọn nên không phủ định ngược nghĩa.",
            "Công thức: 与其 + [Kém hơn], 不如 + [Tốt hơn].",
        ),
        (
            "即便面临重重困难，她也不曾动摇过吗。",
            "Jíbiàn miànlín chóngchóng kùnnan, tā yě bùcéng dòngyáo guo ma.",
            "吗",
            "即便面临重重困难，她也不曾动摇过。",
            "Jíbiàn miànlín chóngchóng kùnnan, tā yě bùcéng dòngyáo guo.",
            "Dù đối mặt với muôn vàn khó khăn, cô ấy cũng chưa từng dao động.",
            "'即便……也……' (cho dù… cũng…) là câu trần thuật khẳng định ý chí, không đặt trợ từ nghi vấn '吗' ở cuối câu.",
            "即便……也…… dùng trong câu trần thuật, không thêm 吗.",
        ),
        (
            "科技进步固然带来了便利，所以使人过度依赖。",
            "Kējì jìnbù gùrán dàilái le biànlì, suǒyǐ shǐ rén guòdù yīlài.",
            "所以",
            "科技进步固然带来了便利，但也使人过度依赖。",
            "Kējì jìnbù gùrán dàilái le biànlì, dàn yě shǐ rén guòdù yīlài.",
            "Tiến bộ công nghệ tuy mang lại tiện lợi, nhưng cũng khiến con người phụ thuộc quá mức.",
            "'固然' (tuy rằng/dĩ nhiên) dùng để thừa nhận vế trước rồi chuyển ngoặt ở vế sau bằng '但是 / 但也', không dùng '所以'.",
            "Cặp chuyển ngoặt cao cấp: 固然……但也 / 但是……",
        ),
        (
            "随着经济的发展，使人们的生活越来越好。",
            "Suízhe jīngjì de fāzhǎn, shǐ rénmen de shēnghuó yuèláiyuè hǎo.",
            "随着…使…",
            "随着经济的发展，人们的生活越来越好。",
            "Suízhe jīngjì de fāzhǎn, rénmen de shēnghuó yuèláiyuè hǎo.",
            "Cùng với sự phát triển kinh tế, đời sống của mọi người ngày càng tốt hơn.",
            "Dùng đồng thời '随着……' ở vế đầu và '使……' ở vế sau làm cả câu bị khuyết chủ ngữ chính.",
            "Tránh lỗi mất chủ ngữ: đã có 随着…… thì bỏ 使 ở vế sau.",
        ),
        (
            "保护环境是我们刻不容缓的很重要。",
            "Bǎohù huánjìng shì wǒmen kèbùrónghuǎn de hěn zhòngyào.",
            "的很重要",
            "保护环境刻不容缓。",
            "Bǎohù huánjìng kèbùrónghuǎn.",
            "Bảo vệ môi trường là việc cấp bách không thể chậm trễ.",
            "Thành ngữ '刻不容缓' (cấp bách không thể trì hoãn) đã mang nghĩa vị ngữ hoàn chỉnh, không nối thêm '的很重要'.",
            "Thành ngữ vị ngữ (刻不容缓) đứng trực tiếp sau chủ ngữ.",
        ),
        (
            "这种现象引起了社会各界的广泛被关注。",
            "Zhè zhǒng xiànxiàng yǐnqǐ le shèhuì gèjiè de guǎngfàn bèi guānzhù.",
            "广泛被关注",
            "这种现象引起了社会各界的广泛关注。",
            "Zhè zhǒng xiànxiàng yǐnqǐ le shèhuì gèjiè de guǎngfàn guānzhù.",
            "Hiện tượng này đã thu hút sự quan tâm rộng rãi của các giới trong xã hội.",
            "Cụm '引起……关注' (thu hút sự quan tâm) đã là cấu trúc chủ động chuẩn, không chèn thêm '被' trước '关注'.",
            "Cụm cố định: 引起 + [Đối tượng] + 的广泛关注.",
        ),
        (
            "我看清楚不黑板上的字。",
            "Wǒ kàn qīngchu bù hēibǎn shàng de zì.",
            "看清楚不",
            "我看不清楚黑板上的字。",
            "Wǒ kàn bù qīngchu hēibǎn shàng de zì.",
            "Tôi nhìn không rõ chữ trên bảng đen.",
            "Trong bổ ngữ khả năng phủ định, 不 phải đặt GIỮA động từ và kết quả (động từ + 不 + kết quả), không đặt ở cuối.",
            "Công thức đúng: 听不懂 / 看不清楚.",
        ),
        (
            "无论遇到什么困难，但是我们都要坚持。",
            "Wúlùn yùdào shénme kùnnan, dànshì wǒmen dōu yào jiānchí.",
            "但是",
            "无论遇到什么困难，我们都要坚持。",
            "Wúlùn yùdào shénme kùnnan, wǒmen dōu yào jiānchí.",
            "Bất luận gặp khó khăn gì, chúng ta đều phải kiên trì.",
            "Cấu trúc điều kiện '无论……' đi với '都 / 也……' ở vế sau, không chèn '但是'.",
            "Cặp cố định: 无论……都……",
        ),
        (
            "他宁可自己吃亏，也愿意占别人便宜。",
            "Tā nìngkě zìjǐ chīkuī, yě yuànyì zhàn biérén piányi.",
            "也愿意",
            "他宁可自己吃亏，也不占别人便宜。",
            "Tā nìngkě zìjǐ chīkuī, yě bú zhàn biérén piányi.",
            "Anh ấy thà chịu thiệt chứ không chịu lợi dụng người khác.",
            "'宁可……也不……' mang nghĩa 'thà chịu A chứ quyết không làm B'. Vế sau phải phủ định điều xấu.",
            "Công thức: 宁可 + [Chấp nhận], 也不 + [Từ chối].",
        ),
        (
            "难道你不知道这件事很重要的吗？",
            "Nándào nǐ bù zhīdào zhè jiàn shì hěn zhòngyào de ma?",
            "的吗",
            "难道你不知道这件事很重要吗？",
            "Nándào nǐ bù zhīdào zhè jiàn shì hěn zhòngyào ma?",
            "Chẳng lẽ bạn không biết chuyện này rất quan trọng sao?",
            "Câu hỏi phản vấn '难道……吗？' không dùng trợ từ '的' chen trước '吗' khi vị ngữ là tính từ.",
            "Công thức phản vấn: 难道 + [Mệnh đề] + 吗？",
        ),
        (
            "提前做好准备，免得发生不意外。",
            "Tíqián zuòhǎo zhǔnbèi, miǎnde fāshēng bù yìwài.",
            "发生不意外",
            "提前做好准备，免得发生意外。",
            "Tíqián zuòhǎo zhǔnbèi, miǎnde fāshēng yìwài.",
            "Chuẩn bị trước cho tốt, kẻo xảy ra sự cố ngoài ý muốn.",
            "Liên từ '免得' đã mang nghĩa 'để khỏi / kẻo', nên vế sau nêu thẳng điều cần tránh ('发生意外'), không thêm '不'.",
            "免得 + [Sự việc cần tránh] (không phủ định ngược).",
        ),
    ];

    let pool = match lvl {
        "1" => hsk1_templates,
        "2" => hsk2_templates,
        "3" | "4" => mid_templates,
        _ => adv_templates,
    };
    let mut out: Vec<MutatedGrammar> = pool
        .iter()
        .map(
            |(wrong, py, highlight, corr_zh, corr_py, trans_vi, exp, tip)| MutatedGrammar {
                wrong_sentence: (*wrong).to_string(),
                wrong_pinyin: (*py).to_string(),
                error_highlight: (*highlight).to_string(),
                corrected_zh: (*corr_zh).to_string(),
                corrected_pinyin: (*corr_py).to_string(),
                translation_vi: (*trans_vi).to_string(),
                explanation: (*exp).to_string(),
                grammar_tip: (*tip).to_string(),
            },
        )
        .collect();
    shuffle_slice(&mut out, seed_salt);
    out
}

fn split_sentence_into_4_segments(sentence: &str) -> Vec<String> {
    let clean = sentence.trim().trim_end_matches(['。', '！', '？', '.', '!', '?']);
    let chars: Vec<char> = clean.chars().collect();
    if chars.len() < 4 {
        return vec![
            clean.to_string(),
            "今天".to_string(),
            "我们".to_string(),
            "了".to_string(),
        ];
    }
    let n = chars.len();
    let c1 = (n / 4).max(1);
    let c2 = (n / 2).max(c1 + 1);
    let c3 = ((n * 3) / 4).max(c2 + 1).min(n - 1);
    vec![
        chars[..c1].iter().collect(),
        chars[c1..c2].iter().collect(),
        chars[c2..c3].iter().collect(),
        chars[c3..].iter().collect(),
    ]
}

fn pick_scene_for_word(hanzi: &str) -> Option<&'static str> {
    if hanzi.contains('车') || hanzi.contains('铁') || hanzi.contains('站') || hanzi.contains('坐') {
        Some("train")
    } else if hanzi.contains('灯') || hanzi.contains('走') || hanzi.contains('路') {
        Some("traffic_light")
    } else if hanzi.contains('衣') || hanzi.contains('裙') || hanzi.contains('试') || hanzi.contains('穿') || hanzi.contains('鞋') || hanzi.contains('裤') {
        Some("clothes")
    } else if hanzi.contains('病') || hanzi.contains('医') || hanzi.contains('烧') || hanzi.contains('药') {
        Some("sick")
    } else if hanzi.contains('雨') || hanzi.contains('雪') || hanzi.contains('阴') || hanzi.contains('冷') {
        Some("rain")
    } else if hanzi.contains('学') || hanzi.contains('书') || hanzi.contains('字') || hanzi.contains('笔') || hanzi.contains('课') || hanzi.contains('读') {
        Some("study")
    } else if hanzi.contains('会') || hanzi.contains('工') || hanzi.contains('司') || hanzi.contains('办') {
        Some("meeting")
    } else if hanzi.contains('瓜') || hanzi.contains('果') || hanzi.contains('菜') || hanzi.contains('饭') || hanzi.contains('茶') || hanzi.contains('吃') {
        Some("watermelon")
    } else if hanzi.contains('桌') || hanzi.contains('椅') || hanzi.contains('床') || hanzi.contains('房') {
        Some("desk")
    } else if hanzi.contains('球') || hanzi.contains('跑') || hanzi.contains('游') || hanzi.contains('打') {
        Some("badminton")
    } else {
        None
    }
}

struct CuratedOpenQa {
    prompt_zh: &'static str,
    prompt_py: &'static str,
    prompt_vi: &'static str,
    req_kws: &'static [&'static str],
    sample_zh: &'static str,
    sample_py: &'static str,
}

fn curated_open_qa(lvl: &str) -> Vec<CuratedOpenQa> {
    match lvl {
        "1" => vec![
            CuratedOpenQa {
                prompt_zh: "你每天几点起床？",
                prompt_py: "Nǐ měitiān jǐ diǎn qǐchuáng?",
                prompt_vi: "Mỗi ngày bạn thức dậy lúc mấy giờ?",
                req_kws: &["点|半|起床"],
                sample_zh: "我每天早上七点起床。",
                sample_py: "Wǒ měitiān zǎoshang qī diǎn qǐchuáng.",
            },
            CuratedOpenQa {
                prompt_zh: "周末你喜欢做什么？",
                prompt_py: "Zhōumò nǐ xǐhuan zuò shénme?",
                prompt_vi: "Cuối tuần bạn thích làm gì?",
                req_kws: &["喜欢|周末"],
                sample_zh: "周末我喜欢在家看书和听音乐。",
                sample_py: "Zhōumò wǒ xǐhuan zài jiā kànshū hé tīng yīnyuè.",
            },
            CuratedOpenQa {
                prompt_zh: "你家有几口人？",
                prompt_py: "Nǐ jiā yǒu jǐ kǒu rén?",
                prompt_vi: "Nhà bạn có mấy người?",
                req_kws: &["家", "有|没有"],
                sample_zh: "我家有四口人：爸爸、妈妈、姐姐和我。",
                sample_py: "Wǒ jiā yǒu sì kǒu rén: bàba, māma, jiějie hé wǒ.",
            },
            CuratedOpenQa {
                prompt_zh: "你最喜欢吃什么菜？",
                prompt_py: "Nǐ zuì xǐhuan chī shénme cài?",
                prompt_vi: "Bạn thích ăn món gì nhất?",
                req_kws: &["喜欢", "吃"],
                sample_zh: "我最喜欢吃中国菜和妈妈做的菜。",
                sample_py: "Wǒ zuì xǐhuan chī Zhōngguó cài hé māma zuò de cài.",
            },
            CuratedOpenQa {
                prompt_zh: "你平时怎么去上班或者上学？",
                prompt_py: "Nǐ píngshí zěnme qù shàngbān huòzhě shàngxué?",
                prompt_vi: "Ngày thường bạn đi làm hoặc đi học bằng gì?",
                req_kws: &["去|坐|骑|走"],
                sample_zh: "我平时坐公共汽车去学校。",
                sample_py: "Wǒ píngshí zuò gōnggòng qìchē qù xuéxiào.",
            },
            CuratedOpenQa {
                prompt_zh: "昨天天气怎么样？",
                prompt_py: "Zuótiān tiānqì zěnmeyàng?",
                prompt_vi: "Thời tiết hôm qua thế nào?",
                req_kws: &["天气|冷|热|好|下雨"],
                sample_zh: "昨天天气很暖和，不冷也不热。",
                sample_py: "Zuótiān tiānqì hěn nuǎnhuo, bù lěng yě bú rè.",
            },
            CuratedOpenQa {
                prompt_zh: "你喜欢喝茶还是喝咖啡？",
                prompt_py: "Nǐ xǐhuan hē chá háishi hē kāfēi?",
                prompt_vi: "Bạn thích uống trà hay uống cà phê?",
                req_kws: &["喝", "茶|咖啡"],
                sample_zh: "我喜欢喝热茶，不太喜欢喝咖啡。",
                sample_py: "Wǒ xǐhuan hē rè chá, bú tài xǐhuan hē kāfēi.",
            },
            CuratedOpenQa {
                prompt_zh: "你晚上一般几点睡觉？",
                prompt_py: "Nǐ wǎnshang yìbān jǐ diǎn shuìjiào?",
                prompt_vi: "Buổi tối bạn thường đi ngủ lúc mấy giờ?",
                req_kws: &["点|半|睡觉"],
                sample_zh: "我晚上十一点睡觉。",
                sample_py: "Wǒ wǎnshang shíyī diǎn shuìjiào.",
            },
            CuratedOpenQa {
                prompt_zh: "你的爱好是什么？",
                prompt_py: "Nǐ de àihào shì shénme?",
                prompt_vi: "Sở thích của bạn là gì?",
                req_kws: &["喜欢|爱好|看书|听音乐|运动"],
                sample_zh: "我喜欢看电影，也喜欢学汉语。",
                sample_py: "Wǒ xǐhuan kàn diànyǐng, yě xǐhuan xué Hànyǔ.",
            },
            CuratedOpenQa {
                prompt_zh: "你去过中国吗？想去哪儿旅游？",
                prompt_py: "Nǐ qù guo Zhōngguó ma? Xiǎng qù nǎr lǚyóu?",
                prompt_vi: "Bạn từng đi Trung Quốc chưa? Muốn đi đâu du lịch?",
                req_kws: &["去|想"],
                sample_zh: "我还没去过中国，我很想去北京旅游。",
                sample_py: "Wǒ hái méi qù guo Zhōngguó, wǒ hěn xiǎng qù Běijīng lǚyóu.",
            },
            CuratedOpenQa {
                prompt_zh: "你学汉语多长时间了？",
                prompt_py: "Nǐ xué Hànyǔ duō cháng shíjiān le?",
                prompt_vi: "Bạn học tiếng Trung bao lâu rồi?",
                req_kws: &["学", "汉语|中文"],
                sample_zh: "我学汉语已经三个月了。",
                sample_py: "Wǒ xué Hànyǔ yǐjīng sān gè yuè le.",
            },
            CuratedOpenQa {
                prompt_zh: "今天晚上你想做什么？",
                prompt_py: "Jīntiān wǎnshang nǐ xiǎng zuò shénme?",
                prompt_vi: "Tối nay bạn muốn làm gì?",
                req_kws: &["晚上|想"],
                sample_zh: "今天晚上我想在家复习生词。",
                sample_py: "Jīntiān wǎnshang wǒ xiǎng zài jiā fùxí shēngcí.",
            },
            CuratedOpenQa {
                prompt_zh: "你的好朋友叫什么名字？他/她多大了？",
                prompt_py: "Nǐ de hǎo péngyou jiào shénme míngzi? Tā duō dà le?",
                prompt_vi: "Bạn thân của bạn tên là gì? Bạn ấy bao nhiêu tuổi rồi?",
                req_kws: &["叫|名字|岁"],
                sample_zh: "我的好朋友叫小王，他今年二十二岁。",
                sample_py: "Wǒ de hǎo péngyou jiào Xiǎo Wáng, tā jīnnián èrshí'èr suì.",
            },
            CuratedOpenQa {
                prompt_zh: "你喜欢喝什么水果茶或者果汁？",
                prompt_py: "Nǐ xǐhuan hē shénme shuǐguǒchá huòzhě guǒzhī?",
                prompt_vi: "Bạn thích uống trà trái cây hay nước ép gì?",
                req_kws: &["喜欢|喝"],
                sample_zh: "我最喜欢喝苹果汁和热茶。",
                sample_py: "Wǒ zuì xǐhuan hē píngguǒzhī hé rè chá.",
            },
            CuratedOpenQa {
                prompt_zh: "上午十点你在做什么？",
                prompt_py: "Shàngwǔ shí diǎn nǐ zài zuò shénme?",
                prompt_vi: "Mười giờ sáng bạn đang làm gì?",
                req_kws: &["在|工作|学习|上课"],
                sample_zh: "上午十点我在学校上汉语课。",
                sample_py: "Shàngwǔ shí diǎn wǒ zài xuéxiào shàng Hànyǔ kè.",
            },
            CuratedOpenQa {
                prompt_zh: "你最喜欢一年中的哪个季节？为什么？",
                prompt_py: "Nǐ zuì xǐhuan yì nián zhōng de nǎge jìjié? Wèishénme?",
                prompt_vi: "Bạn thích mùa nào nhất trong năm? Vì sao?",
                req_kws: &["喜欢|冷|热|天气"],
                sample_zh: "我最喜欢秋天，因为天气不冷也不热。",
                sample_py: "Wǒ zuì xǐhuan qiūtiān, yīnwèi tiānqì bù lěng yě bú rè.",
            },
            CuratedOpenQa {
                prompt_zh: "在商店买东西时，你怎么问价钱？",
                prompt_py: "Zài shāngdiàn mǎi dōngxi shí, nǐ zěnme wèn jiàqian?",
                prompt_vi: "Khi mua đồ ở cửa hàng, bạn hỏi giá như thế nào?",
                req_kws: &["多少钱|块"],
                sample_zh: "请问，这个苹果多少钱一斤？",
                sample_py: "Qǐngwèn, zhège píngguǒ duōshao qián yì jīn?",
            },
            CuratedOpenQa {
                prompt_zh: "你家里谁做的菜最好吃？",
                prompt_py: "Nǐ jiālǐ shéi zuò de cài zuì hǎochī?",
                prompt_vi: "Ở nhà bạn, ai nấu ăn ngon nhất?",
                req_kws: &["做|菜|好吃"],
                sample_zh: "我妈妈做的菜最好吃，我每天都吃很多。",
                sample_py: "Wǒ māma zuò de cài zuì hǎochī, wǒ měitiān dōu chī hěn duō.",
            },
            CuratedOpenQa {
                prompt_zh: "明天是星期六，你几点吃早饭？",
                prompt_py: "Míngtiān shì xīngqīliù, nǐ jǐ diǎn chī zǎofàn?",
                prompt_vi: "Ngày mai là thứ Bảy, bạn ăn sáng lúc mấy giờ?",
                req_kws: &["点|半|早饭"],
                sample_zh: "明天星期六，我打算八点半吃早饭。",
                sample_py: "Míngtiān xīngqīliù, wǒ dǎsuàn bā diǎn bàn chī zǎofàn.",
            },
            CuratedOpenQa {
                prompt_zh: "你经常看什么电影或者电视节目？",
                prompt_py: "Nǐ jīngcháng kàn shénme diànyǐng huòzhě diànshì jiémù?",
                prompt_vi: "Bạn thường xem phim hoặc chương trình TV gì?",
                req_kws: &["看|电影|电视"],
                sample_zh: "我经常看中国电影，我觉得很有意思。",
                sample_py: "Wǒ jīngcháng kàn Zhōngguó diànyǐng, wǒ juéde hěn yǒu yìsi.",
            },
        ],
        "2" => vec![
            CuratedOpenQa {
                prompt_zh: "你喜欢在家里吃饭还是去饭馆吃饭？为什么？",
                prompt_py: "Nǐ xǐhuan zài jiālǐ chīfàn háishi qù fànguǎn chīfàn? Wèishénme?",
                prompt_vi: "Bạn thích ăn cơm ở nhà hay đi nhà hàng? Tại sao?",
                req_kws: &["因为|喜欢"],
                sample_zh: "我喜欢在家里吃饭，因为干净又便宜。",
                sample_py: "Wǒ xǐhuan zài jiālǐ chīfàn, yīnwèi gānjìng yòu piányi.",
            },
            CuratedOpenQa {
                prompt_zh: "周末你经常和朋友去哪里玩儿？",
                prompt_py: "Zhōumò nǐ jīngcháng hé péngyou qù nǎlǐ wánr?",
                prompt_vi: "Cuối tuần bạn thường đi chơi đâu với bạn bè?",
                req_kws: &["周末|朋友|去"],
                sample_zh: "周末我经常和朋友去公园散步或者看电影。",
                sample_py: "Zhōumò wǒ jīngcháng hé péngyou qù gōngyuán sànbù huòzhě kàn diànyǐng.",
            },
            CuratedOpenQa {
                prompt_zh: "你每天做运动吗？喜欢什么运动？",
                prompt_py: "Nǐ měitiān zuò yùndòng ma? Xǐhuan shénme yùndòng?",
                prompt_vi: "Mỗi ngày bạn có tập thể dục không? Thích môn thể thao nào?",
                req_kws: &["运动|打球|跑步|游泳"],
                sample_zh: "我每天下午都跑步，周末还喜欢打篮球。",
                sample_py: "Wǒ měitiān xiàwǔ dōu pǎobù, zhōumò hái xǐhuan dǎ lánqiú.",
            },
            CuratedOpenQa {
                prompt_zh: "如果明天不下雨，你打算去哪儿？",
                prompt_py: "Rúguǒ míngtiān bú xiàyǔ, nǐ dǎsuàn qù nǎr?",
                prompt_vi: "Nếu ngày mai trời không mưa, bạn định đi đâu?",
                req_kws: &["打算|去|如果"],
                sample_zh: "如果明天不下雨，我打算去书店买两本中文书。",
                sample_py: "Rúguǒ míngtiān bú xiàyǔ, wǒ dǎsuàn qù shūdiàn mǎi liǎng běn Zhōngwén shū.",
            },
            CuratedOpenQa {
                prompt_zh: "你觉得学汉语什么最难？",
                prompt_py: "Nǐ juéde xué Hànyǔ shénme zuì nán?",
                prompt_vi: "Bạn thấy học tiếng Trung phần nào khó nhất?",
                req_kws: &["觉得|难"],
                sample_zh: "我觉得写汉字最难，但是很有意思。",
                sample_py: "Wǒ juéde xiě Hànzì zuì nán, dànshì hěn yǒu yìsi.",
            },
            CuratedOpenQa {
                prompt_zh: "你最近忙不忙？每天几点下班或放学？",
                prompt_py: "Nǐ zuìjìn máng bu máng? Měitiān jǐ diǎn xiàbān huò fàngxué?",
                prompt_vi: "Dạo này bạn có bận không? Mấy giờ tan làm hoặc tan học?",
                req_kws: &["忙|点"],
                sample_zh: "我最近很忙，每天下午五点半才下班。",
                sample_py: "Wǒ zuìjìn hěn máng, měitiān xiàwǔ wǔ diǎn bàn cái xiàbān.",
            },
            CuratedOpenQa {
                prompt_zh: "你买东西的时候，最看重价格还是质量？",
                prompt_py: "Nǐ mǎi dōngxi de shíhou, zuì kànzhòng jiàgé háishi zhìliàng?",
                prompt_vi: "Khi mua đồ, bạn coi trọng giá cả hay chất lượng hơn?",
                req_kws: &["买|便宜|贵|好|质量|价格"],
                sample_zh: "我觉得质量最重要，但是不要太贵。",
                sample_py: "Wǒ juéde zhìliàng zuì zhòngyào, dànshì bú yào tài guì.",
            },
            CuratedOpenQa {
                prompt_zh: "你上次生病是什么时候？去医院了吗？",
                prompt_py: "Nǐ shàng cì shēngbìng shì shénme shíhou? Qù yīyuàn le ma?",
                prompt_vi: "Lần trước bạn bị ốm là khi nào? Có đi bệnh viện không?",
                req_kws: &["生病|医院|休息|吃药|没有"],
                sample_zh: "上个月我感冒了，在家休息了两天就好了。",
                sample_py: "Shàng gè yuè wǒ gǎnmào le, zài jiā xiūxi le liǎng tiān jiù hǎo le.",
            },
            CuratedOpenQa {
                prompt_zh: "你喜欢养小动物吗？比如小猫或小狗？",
                prompt_py: "Nǐ xǐhuan yǎng xiǎo dòngwù ma? Bǐrú xiǎo māo huò xiǎo gǒu?",
                prompt_vi: "Bạn có thích nuôi thú cưng như mèo hoặc chó không?",
                req_kws: &["喜欢|猫|狗|动物"],
                sample_zh: "我很喜欢小猫，因为它们非常可爱。",
                sample_py: "Wǒ hěn xǐhuan xiǎo māo, yīnwèi tāmen fēicháng kě'ài.",
            },
            CuratedOpenQa {
                prompt_zh: "从你家到公司或者学校远吗？要多长时间？",
                prompt_py: "Cóng nǐ jiā dào gōngsī huòzhě xuéxiào yuǎn ma? Yào duō cháng shíjiān?",
                prompt_vi: "Từ nhà bạn đến công ty hoặc trường có xa không? Mất bao lâu?",
                req_kws: &["近|远|分钟|小时"],
                sample_zh: "我家离学校很近，走路只要十分钟。",
                sample_py: "Wǒ jiā lí xuéxiào hěn jìn, zǒulù zhǐ yào shí fēnzhōng.",
            },
            CuratedOpenQa {
                prompt_zh: "你每天用手机做什么？",
                prompt_py: "Nǐ měitiān yòng shǒujī zuò shénme?",
                prompt_vi: "Mỗi ngày bạn dùng điện thoại để làm gì?",
                req_kws: &["手机|用"],
                sample_zh: "我每天用手机看新闻和学习汉语。",
                sample_py: "Wǒ měitiān yòng shǒujī kàn xīnwén hé xuéxí Hànyǔ.",
            },
            CuratedOpenQa {
                prompt_zh: "今年你的生日打算怎么过？",
                prompt_py: "Jīnnián nǐ de shēngrì dǎsuàn zěnme guò?",
                prompt_vi: "Sinh nhật năm nay bạn định tổ chức thế nào?",
                req_kws: &["生日|朋友|家人|打算"],
                sample_zh: "今年生日我打算请好朋友一起吃晚饭。",
                sample_py: "Jīnnián shēngrì wǒ dǎsuàn qǐng hǎo péngyou yìqǐ chī wǎnfàn.",
            },
            CuratedOpenQa {
                prompt_zh: "你学汉语的时候，一天背多少个生词？",
                prompt_py: "Nǐ xué Hànyǔ de shíhou, yì tiān bèi duōshao gè shēngcí?",
                prompt_vi: "Khi học tiếng Trung, một ngày bạn học thuộc bao nhiêu từ mới?",
                req_kws: &["生词|个|学习"],
                sample_zh: "我每天学习十五个新词，晚上还会再复习一遍。",
                sample_py: "Wǒ měitiān xuéxí shíwǔ gè xīncí, wǎnshang hái huì zài fùxí yí biàn.",
            },
            CuratedOpenQa {
                prompt_zh: "你喜欢坐火车旅游还是坐飞机旅游？为什么？",
                prompt_py: "Nǐ xǐhuan zuò huǒchē lǚyóu háishi zuò fēijī lǚyóu? Wèishénme?",
                prompt_vi: "Bạn thích đi du lịch bằng tàu hỏa hay máy bay hơn? Vì sao?",
                req_kws: &["因为|火车|飞机|快|便宜"],
                sample_zh: "我喜欢坐飞机，因为坐飞机比坐火车快多了。",
                sample_py: "Wǒ xǐhuan zuò fēijī, yīnwèi zuò fēijī bǐ zuò huǒchē kuài duō le.",
            },
            CuratedOpenQa {
                prompt_zh: "如果朋友来你的城市玩，你打算带他去哪里？",
                prompt_py: "Rúguǒ péngyou lái nǐ de chéngshì wán, nǐ dǎsuàn dài tā qù nǎlǐ?",
                prompt_vi: "Nếu bạn bè đến thành phố của bạn chơi, bạn định dẫn bạn ấy đi đâu?",
                req_kws: &["带|去|玩|吃"],
                sample_zh: "我会带他去老街散步，还请他吃当地最有名的菜。",
                sample_py: "Wǒ huì dài tā qù lǎojiē sànbù, hái qǐng tā chī dāngdì zuì yǒumíng de cài.",
            },
            CuratedOpenQa {
                prompt_zh: "你最喜欢穿什么颜色的衣服？",
                prompt_py: "Nǐ zuì xǐhuan chuān shénme yánsè de yīfu?",
                prompt_vi: "Bạn thích mặc quần áo màu gì nhất?",
                req_kws: &["穿|衣服|喜欢"],
                sample_zh: "我最喜欢穿白色的衣服，看起来很干净。",
                sample_py: "Wǒ zuì xǐhuan chuān báisè de yīfu, kàn qǐlái hěn gānjìng.",
            },
            CuratedOpenQa {
                prompt_zh: "工作或学习累了的时候，你喜欢做什么休息？",
                prompt_py: "Gōngzuò huò xuéxí lèi le de shíhou, nǐ xǐhuan zuò shénme xiūxi?",
                prompt_vi: "Khi học hoặc làm việc mệt rồi, bạn thích làm gì để nghỉ ngơi?",
                req_kws: &["休息|听|喝|睡觉"],
                sample_zh: "累了的时候，我喜欢喝一杯热茶，然后听一会儿音乐。",
                sample_py: "Lèi le de shíhou, wǒ xǐhuan hē yì bēi rè chá, ránhòu tīng yíhuìr yīnyuè.",
            },
            CuratedOpenQa {
                prompt_zh: "你每天早饭一般吃什么？喝什么？",
                prompt_py: "Nǐ měitiān zǎofàn yìbān chī shénme? Hē shénme?",
                prompt_vi: "Mỗi ngày bữa sáng bạn thường ăn gì và uống gì?",
                req_kws: &["早饭|吃|喝"],
                sample_zh: "我每天早饭吃两个鸡蛋，再喝一杯牛奶。",
                sample_py: "Wǒ měitiān zǎofàn chī liǎng gè jīdàn, zài hē yì bēi niúnǎi.",
            },
            CuratedOpenQa {
                prompt_zh: "你觉得住在大城市里有什么好处？",
                prompt_py: "Nǐ juéde zhù zài dà chéngshì lǐ yǒu shénme hǎochu?",
                prompt_vi: "Bạn thấy sống ở thành phố lớn có những điểm tốt nào?",
                req_kws: &["方便|地铁|工作|机会"],
                sample_zh: "住在大城市里交通很方便，工作机会也很多。",
                sample_py: "Zhù zài dà chéngshì lǐ jiāotōng hěn fāngbiàn, gōngzuò jīhuì yě hěn duō.",
            },
            CuratedOpenQa {
                prompt_zh: "你上次买的一本书是什么书？好看吗？",
                prompt_py: "Nǐ shàng cì mǎi de yì běn shū shì shénme shū? Hǎokàn ma?",
                prompt_vi: "Quyển sách bạn mua lần trước là sách gì? Có hay không?",
                req_kws: &["书|有意思|好看|喜欢"],
                sample_zh: "我上周买了一本中文小说，我觉得非常有意思。",
                sample_py: "Wǒ shàng zhōu mǎi le yì běn Zhōngwén xiǎoshuō, wǒ juéde fēicháng yǒu yìsi.",
            },
        ],
        "3" | "4" => vec![
            CuratedOpenQa {
                prompt_zh: "如果上课或上班快迟到了，你会怎么办？",
                prompt_py: "Rúguǒ shàngkè huò shàngbān kuài chídào le, nǐ huì zěnmebàn?",
                prompt_vi: "Nếu sắp muộn học hoặc muộn làm, bạn sẽ làm thế nào?",
                req_kws: &["如果|迟到|坐|打车|快"],
                sample_zh: "如果快迟到了，我会马上坐出租车去，并提前告诉老师。",
                sample_py: "Rúguǒ kuài chídào le, wǒ huì mǎshàng zuò chūzūchē qù, bìng tíqián gàosu lǎoshī.",
            },
            CuratedOpenQa {
                prompt_zh: "你喜欢在网上买衣服还是去商场买衣服？为什么？",
                prompt_py: "Nǐ xǐhuan zài wǎngshàng mǎi yīfu háishi qù shāngchǎng mǎi yīfu? Wèishénme?",
                prompt_vi: "Bạn thích mua quần áo trên mạng hay ra trung tâm thương mại? Tại sao?",
                req_kws: &["因为|网上|商场"],
                sample_zh: "我喜欢去商场买衣服，因为可以试穿，这样更合适。",
                sample_py: "Wǒ xǐhuan qù shāngchǎng mǎi yīfu, yīnwèi kěyǐ shìchuān, zhèyàng gèng héshì.",
            },
            CuratedOpenQa {
                prompt_zh: "为了身体健康，你有什么好的生活习惯？",
                prompt_py: "Wèile shēntǐ jiànkāng, nǐ yǒu shénme hǎo de shēnghuó xíguàn?",
                prompt_vi: "Để cơ thể khỏe mạnh, bạn có thói quen sinh hoạt tốt nào?",
                req_kws: &["健康|运动|习惯|每天"],
                sample_zh: "为了身体健康，我每天早睡早起，而且坚持锻炼身体。",
                sample_py: "Wèile shēntǐ jiànkāng, wǒ měitiān zǎoshuì zǎoqǐ, érqiě jiānchí duànliàn shēntǐ.",
            },
            CuratedOpenQa {
                prompt_zh: "学习汉语的过程中，你遇到过什么问题？怎么解决的？",
                prompt_py: "Xuéxí Hànyǔ de guòchéng zhōng, nǐ yùdào guo shénme wèntí? Zěnme jiějué de?",
                prompt_vi: "Trong quá trình học tiếng Trung, bạn từng gặp vấn đề gì và giải quyết ra sao?",
                req_kws: &["汉语|问题|练习|解决"],
                sample_zh: "我以前听力不好，后来每天坚持听录音，现在进步多了。",
                sample_py: "Wǒ yǐqián tīnglì bù hǎo, hòulái měitiān jiānchí tīng lùyīn, xiànzài jìnbù duō le.",
            },
            CuratedOpenQa {
                prompt_zh: "放假的时候，你更喜欢去大城市还是去安静的乡村旅游？",
                prompt_py: "Fàngjià de shíhou, nǐ gèng xǐhuan qù dà chéngshì háishi qù ānjìng de xiāngcūn lǚyóu?",
                prompt_vi: "Khi nghỉ lễ, bạn thích đi du lịch thành phố lớn hay vùng quê yên tĩnh hơn?",
                req_kws: &["喜欢|旅游|因为"],
                sample_zh: "我更喜欢去安静的地方旅游，因为可以放松心情。",
                sample_py: "Wǒ gèng xǐhuan qù ānjìng de dìfang lǚyóu, yīnwèi kěyǐ fàngsōng xīnqíng.",
            },
            CuratedOpenQa {
                prompt_zh: "如果朋友请你帮忙，但你正好很忙，你会怎么说？",
                prompt_py: "Rúguǒ péngyou qǐng nǐ bāngmáng, dàn nǐ zhènghǎo hěn máng, nǐ huì zěnme shuō?",
                prompt_vi: "Nếu bạn bè nhờ giúp đỡ nhưng bạn đang rất bận, bạn sẽ nói thế nào?",
                req_kws: &["抱歉|不好意思|忙|帮忙|等"],
                sample_zh: "我会说不好意思，我现在有点儿忙，等一会儿再帮你。",
                sample_py: "Wǒ huì shuō bùhǎoyìsi, wǒ xiànzài yǒudiǎnr máng, děng yíhuìr zài bāng nǐ.",
            },
            CuratedOpenQa {
                prompt_zh: "你觉得使用手机和电脑对学习有什么帮助？",
                prompt_py: "Nǐ juéde shǐyòng shǒujī hé diànnǎo duì xuéxí yǒu shénme bāngzhù?",
                prompt_vi: "Bạn thấy việc dùng điện thoại và máy tính giúp ích gì cho việc học?",
                req_kws: &["帮助|方便|学习|查"],
                sample_zh: "用电脑查资料非常方便，能大大提高学习效率。",
                sample_py: "Yòng diànnǎo chá zīliào fēicháng fāngbiàn, néng dàdà tígāo xuéxí xiàolǜ.",
            },
            CuratedOpenQa {
                prompt_zh: "为了保护环境，我们在日常生活中能做些什么？",
                prompt_py: "Wèile bǎohù huánjìng, wǒmen zài rìcháng shēnghuó zhōng néng zuò xiē shénme?",
                prompt_vi: "Để bảo vệ môi trường, trong đời sống hằng ngày chúng ta có thể làm gì?",
                req_kws: &["环境|减少|垃圾|水|电"],
                sample_zh: "我们可以少用塑料袋，多坐公共交通工具出行。",
                sample_py: "Wǒmen kěyǐ shǎo yòng sùliàodài, duō zuò gōnggòng jiāotōng gōngjù chūxíng.",
            },
            CuratedOpenQa {
                prompt_zh: "你认为好朋友之间最重要的是什么？",
                prompt_py: "Nǐ rènwéi hǎo péngyou zhījiān zuì zhòngyào de shì shénme?",
                prompt_vi: "Bạn cho rằng giữa những người bạn tốt, điều gì quan trọng nhất?",
                req_kws: &["朋友|重要|信任|理解|帮助"],
                sample_zh: "我认为好朋友之间最重要的是互相理解和支持。",
                sample_py: "Wǒ rènwéi hǎo péngyou zhījiān zuì zhòngyào de shì hùxiāng lǐjiě hé zhīchí.",
            },
            CuratedOpenQa {
                prompt_zh: "请介绍一下你最难忘的一次旅行经历。",
                prompt_py: "Qǐng jièshào yíxià nǐ zuì nánwàng de yí cì lǚxíng jīnglì.",
                prompt_vi: "Hãy giới thiệu về một chuyến đi đáng nhớ nhất của bạn.",
                req_kws: &["去|风景|开心|难忘|旅行"],
                sample_zh: "去年夏天我去了海边，那里的风景漂亮极了，让我非常难忘。",
                sample_py: "Qùnián xiàtiān wǒ qù le hǎibiān, nàlǐ de fēngjǐng piàoliang jíle, ràng wǒ fēicháng nánwàng.",
            },
            CuratedOpenQa {
                prompt_zh: "当遇到压力很大的时候，你通常会用什么方法放松？",
                prompt_py: "Dāng yùdào yālì hěn dà de shíhou, nǐ tōngcháng huì yòng shénme fāngfǎ fàngsōng?",
                prompt_vi: "Khi gặp áp lực lớn, bạn thường dùng cách nào để thư giãn?",
                req_kws: &["压力|放松|听音乐|散步|休息"],
                sample_zh: "压力大的时候，我通常会去公园散步或者听轻音乐。",
                sample_py: "Yālì dà de shíhou, wǒ tōngcháng huì qù gōngyuán sànbù huòzhě tīng qīngyīnyuè.",
            },
            CuratedOpenQa {
                prompt_zh: "你更喜欢独自学习还是和同学一起讨论？为什么？",
                prompt_py: "Nǐ gèng xǐhuan dúzì xuéxí háishi hé tóngxué yìqǐ tǎolùn? Wèishénme?",
                prompt_vi: "Bạn thích tự học một mình hay thảo luận cùng bạn học hơn? Tại sao?",
                req_kws: &["因为|学习|讨论|安静"],
                sample_zh: "我喜欢先独自预习，然后再和同学一起讨论难点。",
                sample_py: "Wǒ xǐhuan xiān dúzì yùxí, ránhòu zài hé tóngxué yìqǐ tǎolùn nándiǎn.",
            },
            CuratedOpenQa {
                prompt_zh: "如果明天突然下大雨，你会改变周末的安排吗？",
                prompt_py: "Rúguǒ míngtiān tūrán xià dàyǔ, nǐ huì gǎibiàn zhōumò de ānpái ma?",
                prompt_vi: "Nếu ngày mai đột nhiên mưa to, bạn có thay đổi kế hoạch cuối tuần không?",
                req_kws: &["如果|下雨|改变|在家"],
                sample_zh: "如果下大雨，我就改变计划，留在家里看书或者整理房间。",
                sample_py: "Rúguǒ xià dàyǔ, wǒ jiù gǎibiàn jìhuà, liú zài jiālǐ kànshū huòzhě zhěnglǐ fángjiān.",
            },
            CuratedOpenQa {
                prompt_zh: "在图书馆学习时，大家应该注意哪些礼貌？",
                prompt_py: "Zài túshūguǎn xuéxí shí, dàjiā yīnggāi zhùyì nǎxiē lǐmào?",
                prompt_vi: "Khi học ở thư viện, mọi người nên chú ý những phép lịch sự nào?",
                req_kws: &["安静|手机|声音|影响"],
                sample_zh: "在图书馆应该保持安静，把手机调成静音，以免影响别人。",
                sample_py: "Zài túshūguǎn yīnggāi bǎochí ānjìng, bǎ shǒujī tiáochéng jìngyīn, yǐmiǎn yǐngxiǎng biérén.",
            },
            CuratedOpenQa {
                prompt_zh: "你认为坚持记日记对提高写作水平有帮助吗？",
                prompt_py: "Nǐ rènwéi jiānchí jì rìjì duì tígāo xiězuò shuǐpíng yǒu bāngzhù ma?",
                prompt_vi: "Bạn có cho rằng kiên trì viết nhật ký giúp nâng cao trình độ viết không?",
                req_kws: &["帮助|写作|坚持|练习"],
                sample_zh: "我觉得很有帮助，因为每天写日记能锻炼用中文表达想法的能力。",
                sample_py: "Wǒ juéde hěn yǒu bāngzhù, yīnwèi měitiān xiě rìjì néng duànliàn yòng Zhōngwén biǎodá xiǎngfǎ de nénglì.",
            },
            CuratedOpenQa {
                prompt_zh: "如果你有一周的假期，你最想体验什么样的旅行？",
                prompt_py: "Rúguǒ nǐ yǒu yì zhōu de jiàqī, nǐ zuì xiǎng tǐyàn shénme yàng de lǚxíng?",
                prompt_vi: "Nếu có kỳ nghỉ một tuần, bạn muốn trải nghiệm kiểu du lịch nào nhất?",
                req_kws: &["体验|文化|风景|地方"],
                sample_zh: "我最想去历史悠久的城市，品尝美食并了解当地传统文化。",
                sample_py: "Wǒ zuì xiǎng qù lìshǐ yōujiǔ de chéngshì, pǐncháng měishí bìng liǎojiě dāngdì chuántǒng wénhuà.",
            },
            CuratedOpenQa {
                prompt_zh: "在工作中遇到自己不熟悉的新任务时，你会怎么做？",
                prompt_py: "Zài gōngzuò zhōng yùdào zìjǐ bù shúxī de xīn rènwu shí, nǐ huì zěnme zuò?",
                prompt_vi: "Trong công việc khi gặp nhiệm vụ mới chưa quen, bạn sẽ làm thế nào?",
                req_kws: &["学习|请教|查|认真"],
                sample_zh: "我会先自己查资料，如果有不明白的地方再主动向同事请教。",
                sample_py: "Wǒ huì xiān zìjǐ chá zīliào, rúguǒ yǒu bù míngbai de dìfang zài zhǔdòng xiàng tóngshì qǐngjiào.",
            },
            CuratedOpenQa {
                prompt_zh: "你平时是如何安排每天的学习和休息时间的？",
                prompt_py: "Nǐ píngshí shì rúhé ānpái měitiān de xuéxí hé xiūxi shíjiān de?",
                prompt_vi: "Ngày thường bạn sắp xếp thời gian học tập và nghỉ ngơi mỗi ngày ra sao?",
                req_kws: &["安排|时间|学习|休息"],
                sample_zh: "我白天专心学习，晚上十点后放下手机按时休息。",
                sample_py: "Wǒ báitiān zhuānxīn xuéxí, wǎnshang shí diǎn hòu fàngxià shǒujī ànshí xiūxi.",
            },
            CuratedOpenQa {
                prompt_zh: "为什么说多听、多说比只背单词更有效？",
                prompt_py: "Wèishénme shuō duō tīng, duō shuō bǐ zhǐ bèi dāncí gèng yǒuxiào?",
                prompt_vi: "Vì sao nói nghe nhiều, nói nhiều hiệu quả hơn chỉ học thuộc từ đơn?",
                req_kws: &["交流|语言|运用|语境"],
                sample_zh: "因为语言是用来交流的，只有在真实语境中使用才能真正掌握。",
                sample_py: "Yīnwèi yǔyán shì yònglái jiāoliú de, zhǐyǒu zài zhēnshí yǔjìng zhōng shǐyòng cái néng zhēnzhèng zhǎngwò.",
            },
            CuratedOpenQa {
                prompt_zh: "在你看来，一个人怎样才算养成良好的习惯？",
                prompt_py: "Zài nǐ kànlái, yí gè rén zěnyàng cái suàn yǎngchéng liánghǎo de xíguàn?",
                prompt_vi: "Theo bạn, một người thế nào mới được coi là đã hình thành thói quen tốt?",
                req_kws: &["坚持|每天|自然|习惯"],
                sample_zh: "当一件事不需要别人提醒，每天都能自觉坚持去做时，就成了好习惯。",
                sample_py: "Dāng yí jiàn shì bù xūyào biérén tíxǐng, měitiān dōu néng zìjué jiānchí qù zuò shí, jiù chéng le hǎo xíguàn.",
            },
        ],
        _ => vec![
            CuratedOpenQa {
                prompt_zh: "人工智能的发展给人们的工作和生活带来了哪些变化？",
                prompt_py: "Réngōng zhìnéng de fāzhǎn gěi rénmen de gōngzuò hé shēnghuó dàilái le nǎxiē biànhuà?",
                prompt_vi: "Sự phát triển của trí tuệ nhân tạo đã mang lại những thay đổi gì cho công việc và đời sống?",
                req_kws: &["效率|方便|变化|工作|生活"],
                sample_zh: "人工智能极大地提高了工作效率，也让人们的日常生活更加便利。",
                sample_py: "Réngōng zhìnéng jídà de tígāo le gōngzuò xiàolǜ, yě ràng rénmen de rìcháng shēnghuó gèngjiā biànlì.",
            },
            CuratedOpenQa {
                prompt_zh: "在职场中，你认为个人能力与团队合作哪一个更关键？请说明理由。",
                prompt_py: "Zài zhíchǎng zhōng, nǐ rènwéi gèrén nénglì yǔ tuánduì hézuò nǎ yí gè gèng guānjiàn? Qǐng shuōmíng lǐyóu.",
                prompt_vi: "Trong môi trường công việc, bạn cho rằng năng lực cá nhân hay tinh thần đồng đội quan trọng hơn?",
                req_kws: &["能力|合作|团队|重要"],
                sample_zh: "个人能力是基础，但只有加强团队合作，才能顺利完成复杂的项目。",
                sample_py: "Gèrén nénglì shì jīchǔ, dàn zhǐyǒu jiāqiáng tuánduì hézuò, cái néng shùnlì wánchéng fùzá de xiàngmù.",
            },
            CuratedOpenQa {
                prompt_zh: "面对快速变化的社会，为什么终身学习变得越来越重要？",
                prompt_py: "Miànduì kuàisù biànhuà de shèhuì, wèishénme zhōngshēn xuéxí biànde yuèláiyuè zhòngyào?",
                prompt_vi: "Trước xã hội biến đổi nhanh chóng, vì sao việc học tập suốt đời ngày càng quan trọng?",
                req_kws: &["学习|适应|社会|知识"],
                sample_zh: "因为知识更新得非常快，只有不断学习才能适应时代的发展。",
                sample_py: "Yīnwèi zhīshi gēngxīn de fēicháng kuài, zhǐyǒu búduàn xuéxí cái néng shìyìng shídài de fāzhǎn.",
            },
            CuratedOpenQa {
                prompt_zh: "你如何看待年轻人选择到大城市发展还是回乡创业的问题？",
                prompt_py: "Nǐ rúhé kàndài niánqīngrén xuǎnzé dào dà chéngshì fāzhǎn háishi huíxiāng chuàngyè de wèntí?",
                prompt_vi: "Bạn nhìn nhận thế nào về việc người trẻ chọn phát triển ở thành phố lớn hay về quê khởi nghiệp?",
                req_kws: &["城市|机会|适合|发展"],
                sample_zh: "大城市机会多，但竞争也激烈；关键还是要结合自己的实际情况来选择。",
                sample_py: "Dà chéngshì jīhuì duō, dàn jìngzhēng yě jīliè; guānjiàn háishi yào jiéhé zìjǐ de shíjì qíngkuàng lái xuǎnzé.",
            },
            CuratedOpenQa {
                prompt_zh: "在跨文化交流中，遇到文化差异时应该持有什么样的态度？",
                prompt_py: "Zài kuà wénhuà jiāoliú zhōng, yùdào wénhuà chāyì shí yīnggāi chíyǒu shénme yàng de tàidù?",
                prompt_vi: "Trong giao lưu liên văn hóa, khi gặp khác biệt văn hóa ta nên giữ thái độ như thế nào?",
                req_kws: &["尊重|理解|文化|包容"],
                sample_zh: "我们应该保持开放和尊重的态度，积极去理解对方的文化传统。",
                sample_py: "Wǒmen yīnggāi bǎochí kāifàng hé zūnzhòng de tàidù, jījí qù lǐjiě duìfāng de wénhuà chuántǒng.",
            },
            CuratedOpenQa {
                prompt_zh: "不少人习惯用碎片时间看短视频，你觉得这会对深度阅读产生什么影响？",
                prompt_py: "Bùshǎo rén xíguàn yòng suìpiàn shíjiān kàn duǎn shìpín, nǐ juéde zhè huì duì shēndù yuèdú chǎnshēng shénme yǐngxiǎng?",
                prompt_vi: "Nhiều người quen xem video ngắn vào thời gian rảnh, điều đó ảnh hưởng thế nào đến việc đọc sâu?",
                req_kws: &["注意力|阅读|思考|影响"],
                sample_zh: "过度看短视频容易分散注意力，让人很难静下心来进行深度思考。",
                sample_py: "Guòdù kàn duǎn shìpín róngyì fēnsàn zhùyìlì, ràng rén hěn nán jìngxià xīn lái jìnxíng shēndù sīkǎo.",
            },
            CuratedOpenQa {
                prompt_zh: "当失败或挫折发生时，如何调整心态才能更快地重新出发？",
                prompt_py: "Dāng shībài huò cuòzhé fāshēng shí, rúhé tiáozhěng xīntài cái néng gèng kuài de chóngxīn chūfā?",
                prompt_vi: "Khi gặp thất bại hoặc trở ngại, cần điều chỉnh tâm lý ra sao để nhanh chóng bắt đầu lại?",
                req_kws: &["总结|经验|心态|坚持"],
                sample_zh: "首先要接纳现实并总结经验教训，把每一次挫折都当作宝贵的成长机会。",
                sample_py: "Shǒuxiān yào jiēnà xiànshí bìng zǒngjié jīngyàn jiàoxun, bǎ měi yí cì cuòzhé dōu dàngzuò bǎoguì de chéngzhǎng jīhuì.",
            },
            CuratedOpenQa {
                prompt_zh: "你认为衡量一份工作是否理想，除了薪资之外还有哪些重要因素？",
                prompt_py: "Nǐ rènwéi héngliáng yí fèn gōngzuò shìfǒu lǐxiǎng, chúle xīnzī zhīwài hái yǒu nǎxiē zhòngyào yīnsù?",
                prompt_vi: "Theo bạn, ngoài lương thưởng, còn yếu tố nào quan trọng để đánh giá một công việc lý tưởng?",
                req_kws: &["成长|环境|平衡|兴趣"],
                sample_zh: "工作氛围、成长空间以及工作与生活的平衡同样非常重要。",
                sample_py: "Gōngzuò fēnwéi, chéngzhǎng kōngjiān yǐjí gōngzuò yǔ shēnghuó de pínghéng tóngyàng fēicháng zhòngyào.",
            },
            CuratedOpenQa {
                prompt_zh: "随着网络购物越来越普及，实体店应该如何发挥自身优势？",
                prompt_py: "Suízhe wǎngluò gòuwù yuèláiyuè pǔjí, shítǐdiàn yīnggāi rúhé fāhuī zìshēn yōushì?",
                prompt_vi: "Khi mua sắm trực tuyến ngày càng phổ biến, cửa hàng truyền thống nên phát huy lợi thế gì?",
                req_kws: &["体验|服务|实体店"],
                sample_zh: "实体店可以通过提供优质的现场体验和贴心服务来吸引顾客。",
                sample_py: "Shítǐdiàn kěyǐ tōngguò tígōng yōuzhì de xiànchǎng tǐyàn hé tiēxīn fúwù lái xīyǐn gùkè.",
            },
            CuratedOpenQa {
                prompt_zh: "请谈谈合理规划时间对实现长期目标的作用。",
                prompt_py: "Qǐng tántan hélǐ guīhuà shíjiān duì shíxiàn chángqī mùbiāo de zuòyòng.",
                prompt_vi: "Hãy chia sẻ vai trò của việc lập kế hoạch thời gian hợp lý đối với mục tiêu dài hạn.",
                req_kws: &["计划|时间|目标|坚持"],
                sample_zh: "合理规划时间能分清轻重缓急，帮助我们一步步稳步实现长期目标。",
                sample_py: "Hélǐ guīhuà shíjiān néng fēnqīng qīngzhòng huǎnjí, bāngzhù wǒmen yíbùbù wěnbù shíxiàn chángqī mùbiāo.",
            },
            CuratedOpenQa {
                prompt_zh: "环保政策与经济发展之间常常存在矛盾，你认为该如何平衡？",
                prompt_py: "Huánbǎo zhèngcè yǔ jīngjì fāzhǎn zhījiān chángcháng cúnzài máodùn, nǐ rènwéi gāi rúhé pínghéng?",
                prompt_vi: "Chính sách môi trường và phát triển kinh tế thường có mâu thuẫn, theo bạn cần cân bằng thế nào?",
                req_kws: &["绿色|发展|环保|平衡"],
                sample_zh: "应该大力发展绿色科技，在保护生态的同时实现可持续发展。",
                sample_py: "Yīnggāi dàlì fāzhǎn lǜsè kējì, zài bǎohù shēngtài de tóngshí shíxiàn kě chíxù fāzhǎn.",
            },
            CuratedOpenQa {
                prompt_zh: "你觉得真正的成功应该如何定义？",
                prompt_py: "Nǐ juéde zhēnzhèng de chénggōng yīnggāi rúhé dìngyì?",
                prompt_vi: "Bạn nghĩ thành công thực sự nên được định nghĩa như thế nào?",
                req_kws: &["价值|快乐|努力|成功"],
                sample_zh: "真正的成功不仅在于物质收获，更在于实现自我价值并为他人带来积极影响。",
                sample_py: "Zhēnzhèng de chénggōng bùjǐn zàiyú wùzhì shōuhuò, gèng zàiyú shíxiàn zìwǒ jiàzhí bìng wèi tārén dàilái jījí yǐngxiǎng.",
            },
            CuratedOpenQa {
                prompt_zh: "当数字服务全面普及后，社会应如何避免老年人被“数字鸿沟”边缘化？",
                prompt_py: "Dāng shùzì fúwù quánmiàn pǔjí hòu, shèhuì yīng rúhé bìmiǎn lǎoniánrén bèi “shùzì hónggōu” biānyuánhuà?",
                prompt_vi: "Khi dịch vụ số phổ cập toàn diện, xã hội cần làm gì để người cao tuổi không bị bỏ lại phía sau?",
                req_kws: &["老年|服务|保留|传统|帮助"],
                sample_zh: "一方面应保留线下人工窗口，另一方面可以设计更简洁易用的适老化界面。",
                sample_py: "Yì fāngmiàn yīng bǎoliú xiànxià réngōng chuāngkǒu, lìng yì fāngmiàn kěyǐ shèjì gèng jiǎnjié yìyòng de shìlǎohuà jièmiàn.",
            },
            CuratedOpenQa {
                prompt_zh: "人工智能是否会取代人类艺术家的创作？请谈谈你的看法。",
                prompt_py: "Réngōng zhìnéng shìfǒu huì qǔdài rénlèi yìshùjiā de chuàngzuò? Qǐng tántan nǐ de kànfǎ.",
                prompt_vi: "Trí tuệ nhân tạo có thay thế được sáng tác của nghệ sĩ con người không? Hãy nêu quan điểm của bạn.",
                req_kws: &["情感|创作|工具|人类"],
                sample_zh: "人工智能可以成为辅助创作的高效工具，但人类作品中蕴含的真实情感与生命体验难以被替代。",
                sample_py: "Réngōng zhìnéng kěyǐ chéngwéi fǔzhù chuàngzuò de gāoxiào gōngjù, dàn rénlèi zuòpǐn zhōng yùnhán de zhēnshí qínggǎn yǔ shēngmìng tǐyàn nányǐ bèi tìdài.",
            },
            CuratedOpenQa {
                prompt_zh: "在城市更新过程中，如何平衡历史建筑保护与现代商业开发？",
                prompt_py: "Zài chéngshì gēngxīn guòchéng zhōng, rúhé pínghéng lìshǐ jiànzhù bǎohù yǔ xiàndài shāngyè kāifā?",
                prompt_vi: "Trong quá trình chỉnh trang đô thị, làm thế nào cân bằng bảo tồn kiến trúc lịch sử và phát triển thương mại?",
                req_kws: &["历史|保护|城市|平衡|文化"],
                sample_zh: "应在保留历史风貌和文化记忆的前提下进行合理改造，避免过度商业化破坏原有特色。",
                sample_py: "Yīng zài bǎoliú lìshǐ fēngmào hé wénhuà jìyì de qiántí xià jìnxíng hélǐ gǎizào, bìmiǎn guòdù shāngyèhuà pòhuài yuányǒu tèsè.",
            },
            CuratedOpenQa {
                prompt_zh: "面对激烈的社会竞争，年轻人该如何看待“努力奋斗”与“适度休息”的关系？",
                prompt_py: "Miànduì jīliè de shèhuì jìngzhēng, niánqīngrén gāi rúhé kàndài “nǔlì fèndòu” yǔ “shìdù xiūxi” de guānxì?",
                prompt_vi: "Trước cạnh tranh xã hội gay gắt, người trẻ nên nhìn nhận mối quan hệ giữa nỗ lực và nghỉ ngơi hợp lý ra sao?",
                req_kws: &["平衡|休息|效率|努力"],
                sample_zh: "适度休息并不是逃避竞争，而是为了保持长期的身心健康与更高的工作热情。",
                sample_py: "Shìdù xiūxi bìng bú shì táobì jìngzhēng, ér shì wèile bǎochí chángqī de shēnxīn jiànkāng yǔ gèng gāo de gōngzuò rèqíng.",
            },
            CuratedOpenQa {
                prompt_zh: "在翻译外语作品时，译者应当如何处理文化专有词汇？",
                prompt_py: "Zài fānyì wàiyǔ zuòpǐn shí, yìzhě yīngdāng rúhé chǔlǐ wénhuà zhuānyǒu cíhuì?",
                prompt_vi: "Khi dịch tác phẩm ngoại ngữ, người dịch nên xử lý các từ vựng đặc trưng văn hóa như thế nào?",
                req_kws: &["翻译|文化|理解|注释|准确"],
                sample_zh: "既要尽量传达原文的文化意蕴，也要结合目标语读者的理解习惯，必要时可加简短注释。",
                sample_py: "Jì yào jǐnliàng chuándá yuánwén de wénhuà yìyùn, yě yào jiéhé mùbiāoyǔ dúzhě de lǐjiě xíguàn, bìyào shí kě jiā jiǎnduǎn zhùshì.",
            },
            CuratedOpenQa {
                prompt_zh: "公共图书馆或城市公园等空间，为什么不能仅仅用经济收益来衡量？",
                prompt_py: "Gōnggòng túshūguǎn huò chéngshì gōngyuán děng kōngjiān, wèishénme bù néng jǐnjǐn yòng jīngjì shōuyì lái héngliáng?",
                prompt_vi: "Vì sao thư viện công cộng hay công viên đô thị không thể chỉ đo bằng lợi ích kinh tế?",
                req_kws: &["社会|价值|公共|市民"],
                sample_zh: "因为它们承载着教育、休闲与社区凝聚等深层社会价值，能长远提升市民的幸福感。",
                sample_py: "Yīnwèi tāmen chéngzài zhe jiàoyù, xiūxián yǔ shèqū níngjù děng shēncéng shèhuì jiàzhí, néng chángyuǎn tíshēng shìmín de xìngfúgǎn.",
            },
            CuratedOpenQa {
                prompt_zh: "大数据与个性化推荐算法带来了哪些便利与隐忧？",
                prompt_py: "Dàshùjù yǔ gèxìnghuà tuījiàn suànfǎ dàilái le nǎxiē biànlì yǔ yǐnyōu?",
                prompt_vi: "Dữ liệu lớn và thuật toán đề xuất cá nhân hóa mang lại tiện ích và nỗi lo gì?",
                req_kws: &["便利|隐私|信息|思考"],
                sample_zh: "算法推荐节省了筛选信息的时间，但也可能导致“信息茧房”与个人隐私泄露的风险。",
                sample_py: "Suànfǎ tuījiàn jiéshěng le shāixuǎn xìnxī de shíjiān, dàn yě kěnéng dǎozhì “xìnxī jiǎnfáng” yǔ gèrén yǐnsī xièlòu de fēngxiǎn.",
            },
            CuratedOpenQa {
                prompt_zh: "结合自身经验，谈谈阅读经典文学作品对当代人的意义。",
                prompt_py: "Jiéhé zìshēn jīngyàn, tántan yuèdú jīngdiǎn wénxué zuòpǐn duì dāngdàirén de yìyì.",
                prompt_vi: "Kết hợp trải nghiệm cá nhân, hãy chia sẻ ý nghĩa của việc đọc tác phẩm văn học kinh điển với người hiện đại.",
                req_kws: &["阅读|思想|思考|生活"],
                sample_zh: "阅读经典能让我们跳出眼前的浮躁，在跨越时空的对话中获得更深刻的人生思考。",
                sample_py: "Yuèdú jīngdiǎn néng ràng wǒmen tiàochū yǎnqián de fúzào, zài kuàyuè shíkōng de duìhuà zhōng huòdé gèng shēnkè de rénshēng sīkǎo.",
            },
        ],
    }
}

static EXAM_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub fn generate_dynamic_exam(
    conn: &Connection,
    hsk_level: &str,
    test_number: i32,
    seed: Option<u64>,
    previous_prompts: Option<Vec<String>>,
) -> Result<ExamTestPayload, String> {
    let lvl = hsk_level.trim();
    let seq = EXAM_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let rng_seed = seed.unwrap_or_else(|| {
        Utc::now().timestamp_nanos_opt().unwrap_or(1234567) as u64
    }) ^ seq.wrapping_mul(0x9e3779b97f4a7c15);
    let prev_set: HashSet<String> = previous_prompts.unwrap_or_default().into_iter().collect();

    let mut pool = fetch_word_pool(conn, lvl, 160)?;
    if pool.is_empty() {
        return Err(format!("Kho từ HSK {lvl} đang trống."));
    }
    shuffle_slice(&mut pool, rng_seed ^ 11);
    let mut used_sentences: HashSet<String> = HashSet::new();

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Start dynamic exam tx error: {e}"))?;

    tx.execute(
        "DELETE FROM exam_questions WHERE hsk_level = ?1 AND test_number = ?2",
        params![lvl, test_number],
    )
    .map_err(|e| format!("Clear old dynamic questions error: {e}"))?;

    let mut passages = Vec::new();
    let mut word_bank_out: Option<ExamWordBank> = None;
    let mut questions_out = Vec::new();

    match test_number {
        1 => {
            tx.execute("DELETE FROM exam_passages WHERE hsk_level = ?1 AND topic_tag = 'dynamic'", params![lvl])
                .map_err(|e| format!("Clear old passages error: {e}"))?;

            let mut curated_passages = curated_reading_passages(lvl);
            shuffle_slice(&mut curated_passages, rng_seed ^ 101);
            curated_passages.sort_by_key(|cp| {
                if cp.sentences.iter().any(|(zh, _)| prev_set.contains(*zh)) {
                    1
                } else {
                    0
                }
            });
            for (p_idx, cp) in curated_passages.iter().take(2).enumerate() {
                let mut sent_list = Vec::new();
                let mut py_list = Vec::new();
                for &(zh, py) in &cp.sentences {
                    used_sentences.insert(zh.to_string());
                    sent_list.push(zh.to_string());
                    py_list.push(py.to_string());
                }

                let content_zh = sent_list.join("");
                let content_pinyin = py_list.join(" ");
                let title = cp.title.to_string();

                tx.execute(
                    "INSERT INTO exam_passages (hsk_level, title, content_zh, content_pinyin, content_vi, topic_tag)
                     VALUES (?1, ?2, ?3, ?4, '', 'dynamic')",
                    params![lvl, title, content_zh, content_pinyin],
                )
                .map_err(|e| format!("Insert passage error: {e}"))?;
                let pid = tx.last_insert_rowid();
                passages.push(ExamPassage {
                    id: pid,
                    title,
                    content_zh,
                    content_pinyin,
                    content_vi: String::new(),
                });

                for (q_i, (s, s_py)) in sent_list.iter().zip(py_list.iter()).enumerate() {
                    let make_false = (q_i + p_idx + (rng_seed as usize)) % 2 == 1;
                    let tf = mutate_sentence_tf(s, s_py, lvl, make_false, q_i);
                    let correct = if tf.is_true { "Đúng (对)" } else { "Sai (错)" };
                    let opts = vec!["Đúng (对)".to_string(), "Sai (错)".to_string()];
                    let opts_json = serde_json::to_string(&opts).unwrap();
                    let order_idx = (41 + p_idx * 5 + q_i) as i32;

                    tx.execute(
                        "INSERT INTO exam_questions (
                            hsk_level, test_number, part_code, order_index, passage_id,
                            prompt_zh, prompt_pinyin, prompt_vi, options_json, correct_answer,
                            explanation_vi, error_highlight, corrected_zh, corrected_pinyin, grammar_tip
                         ) VALUES (?1, 1, 'reading_tf', ?2, ?3, ?4, ?5, '', ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                        params![
                            lvl,
                            order_idx,
                            pid,
                            tf.prompt_zh,
                            tf.prompt_pinyin,
                            opts_json,
                            correct,
                            tf.explanation_vi,
                            tf.error_highlight,
                            tf.corrected_zh,
                            tf.corrected_pinyin,
                            tf.grammar_tip
                        ],
                    )
                    .map_err(|e| format!("Insert reading_tf error: {e}"))?;

                    questions_out.push(ExamQuestion {
                        id: tx.last_insert_rowid(),
                        hsk_level: lvl.to_string(),
                        test_number: 1,
                        part_code: "reading_tf".to_string(),
                        order_index: order_idx,
                        passage_id: Some(pid),
                        word_bank_id: None,
                        image_path: None,
                        prompt_zh: tf.prompt_zh,
                        prompt_pinyin: tf.prompt_pinyin,
                        prompt_vi: String::new(),
                        options: opts,
                        options_pinyin: Vec::new(),
                        required_keywords: Vec::new(),
                        sample_answer_zh: String::new(),
                        explanation_vi: tf.explanation_vi,
                        translation_vi: String::new(),
                        error_highlight: tf.error_highlight,
                        corrected_zh: tf.corrected_zh,
                        corrected_pinyin: tf.corrected_pinyin,
                        grammar_tip: tf.grammar_tip,
                    });
                }
            }

            // 10 câu grammar_error (100% không trùng lặp & đúng cấp HSK)
            let mut distractor_pool: Vec<(String, String)> = Vec::new();
            for w in &pool {
                if let Some((zh, py)) = pick_real_example(w, lvl) {
                    if !used_sentences.contains(&zh) && !distractor_pool.iter().any(|(s, _)| s == &zh) {
                        distractor_pool.push((zh, py));
                    }
                }
            }
            for (zh, py) in curated_natural_sentences(lvl) {
                if !used_sentences.contains(&zh) && !distractor_pool.iter().any(|(s, _)| s == &zh) {
                    distractor_pool.push((zh, py));
                }
            }
            shuffle_slice(&mut distractor_pool, rng_seed ^ 77);
            let mut grammar_pool = build_grammar_error_pool(lvl, rng_seed ^ 202);
            shuffle_slice(&mut grammar_pool, rng_seed ^ 203);
            let mut distractor_cursor = 0usize;
            for i in 0..10 {
                let mut valid_3 = Vec::new();
                while valid_3.len() < 3 && distractor_cursor < distractor_pool.len() {
                    let cand = distractor_pool[distractor_cursor].clone();
                    distractor_cursor += 1;
                    if !used_sentences.contains(&cand.0) {
                        used_sentences.insert(cand.0.clone());
                        valid_3.push(cand);
                    }
                }
                let mutated = &grammar_pool[i % grammar_pool.len()];
                let mut raw_opts: Vec<(String, String)> = valid_3;
                raw_opts.push((mutated.wrong_sentence.clone(), mutated.wrong_pinyin.clone()));
                shuffle_slice(&mut raw_opts, rng_seed ^ (i as u64 * 31 + 99));

                let labels = ["A", "B", "C", "D"];
                let labeled_opts: Vec<String> = raw_opts
                    .iter()
                    .enumerate()
                    .map(|(k, (s, _))| format!("{}. {}", labels[k], s))
                    .collect();
                let opts_pinyin: Vec<String> = raw_opts.iter().map(|(_, p)| p.clone()).collect();
                let correct_opt = labeled_opts
                    .iter()
                    .find(|s| s.ends_with(&mutated.wrong_sentence))
                    .cloned()
                    .unwrap_or_else(|| labeled_opts[0].clone());

                let opts_json = serde_json::to_string(&labeled_opts).unwrap();
                let opts_py_json = serde_json::to_string(&opts_pinyin).unwrap();
                let order_idx = (51 + i) as i32;

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index,
                        prompt_zh, prompt_pinyin, prompt_vi, options_json, options_pinyin_json, correct_answer,
                        explanation_vi, translation_vi, error_highlight, corrected_zh, corrected_pinyin, grammar_tip
                     ) VALUES (?1, 1, 'grammar_error', ?2, '选出语法错误的句子：', '', 'Chọn câu sai ngữ pháp:', ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    params![
                        lvl,
                        order_idx,
                        opts_json,
                        opts_py_json,
                        correct_opt,
                        mutated.explanation,
                        mutated.translation_vi,
                        mutated.error_highlight,
                        mutated.corrected_zh,
                        mutated.corrected_pinyin,
                        mutated.grammar_tip
                    ],
                )
                .map_err(|e| format!("Insert grammar_error error: {e}"))?;

                questions_out.push(ExamQuestion {
                    id: tx.last_insert_rowid(),
                    hsk_level: lvl.to_string(),
                    test_number: 1,
                    part_code: "grammar_error".to_string(),
                    order_index: order_idx,
                    passage_id: None,
                    word_bank_id: None,
                    image_path: None,
                    prompt_zh: "选出语法错误的句子：".to_string(),
                    prompt_pinyin: String::new(),
                    prompt_vi: "Chọn câu sai ngữ pháp:".to_string(),
                    options: labeled_opts,
                    options_pinyin: opts_pinyin,
                    required_keywords: Vec::new(),
                    sample_answer_zh: String::new(),
                    explanation_vi: mutated.explanation.clone(),
                    translation_vi: mutated.translation_vi.clone(),
                    error_highlight: mutated.error_highlight.clone(),
                    corrected_zh: mutated.corrected_zh.clone(),
                    corrected_pinyin: mutated.corrected_pinyin.clone(),
                    grammar_tip: mutated.grammar_tip.clone(),
                });
            }
        }
        2 => {
            tx.execute("DELETE FROM exam_word_banks WHERE hsk_level = ?1", params![lvl])
                .map_err(|e| format!("Clear old word bank error: {e}"))?;

            let mut curated_sents = curated_natural_sentences(lvl);
            shuffle_slice(&mut curated_sents, rng_seed ^ 303);
            // (hanzi, pinyin, meaning_vi, full_s, full_py)
            let mut chosen_items: Vec<(String, String, String, String, String)> = Vec::new();
            // Pass 1: ưu tiên từ >= 2 chữ Hán, xuất hiện đúng 1 lần trong câu ví dụ thật
            for w in &pool {
                if w.hanzi.chars().count() < 2 || chosen_items.iter().any(|(h, _, _, _, _)| h == &w.hanzi) {
                    continue;
                }
                if let Some((s, py)) = pick_real_example(w, lvl) {
                    if !used_sentences.contains(&s) && s.matches(&w.hanzi).count() == 1 {
                        used_sentences.insert(s.clone());
                        chosen_items.push((w.hanzi.clone(), w.pinyin.clone(), w.meaning_vi.clone(), s, py));
                    }
                }
                if chosen_items.len() == 10 {
                    break;
                }
            }
            // Pass 2: bổ sung từ >= 2 chữ Hán từ câu chuẩn + ví dụ thật
            if chosen_items.len() < 10 {
                let mut extra_sents = curated_sents.clone();
                for cp in curated_reading_passages(lvl) {
                    for &(zh, py) in &cp.sentences {
                        extra_sents.push((zh.to_string(), py.to_string()));
                    }
                }
                for w in &pool {
                    if w.hanzi.chars().count() < 2 || chosen_items.iter().any(|(h, _, _, _, _)| h == &w.hanzi) {
                        continue;
                    }
                    if let Some((s, py)) = extra_sents.iter().find(|(s, _)| {
                        s.matches(&w.hanzi).count() == 1 && !used_sentences.contains(s)
                    }) {
                        used_sentences.insert(s.clone());
                        chosen_items.push((w.hanzi.clone(), w.pinyin.clone(), w.meaning_vi.clone(), s.clone(), py.clone()));
                    } else if let Some((s, py)) = pick_real_example(w, lvl) {
                        if !used_sentences.contains(&s) && s.matches(&w.hanzi).count() == 1 {
                            used_sentences.insert(s.clone());
                            chosen_items.push((w.hanzi.clone(), w.pinyin.clone(), w.meaning_vi.clone(), s, py));
                        }
                    }
                    if chosen_items.len() == 10 {
                        break;
                    }
                }
            }
            // Pass 3: fallback truy vấn các từ >= 2 chữ Hán có example_zh chuẩn trong DB (KHÔNG vượt cấp)
            if chosen_items.len() < 10 {
                let max_lvl_num = hsk_level_rank(lvl);
                if let Ok(mut stmt) = tx.prepare(
                    "SELECT hanzi, pinyin, meaning_vi, example_zh, example_pinyin
                     FROM words
                     WHERE LENGTH(hanzi) >= 2
                       AND CAST(CASE WHEN hsk_level = '7-9' THEN '7' ELSE hsk_level END AS INTEGER) <= ?1
                       AND INSTR(example_zh, hanzi) > 0
                       AND LENGTH(TRIM(example_zh)) >= 4
                       AND TRIM(COALESCE(example_pinyin, '')) != ''
                       AND TRIM(COALESCE(example_vi, '')) != ''
                     ORDER BY CASE WHEN hsk_level = ?2 THEN 0 ELSE 1 END, RANDOM()
                     LIMIT 80",
                ) {
                    if let Ok(rows) = stmt.query_map(params![max_lvl_num, lvl], |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, String>(2)?,
                            r.get::<_, String>(3)?,
                            r.get::<_, String>(4)?,
                        ))
                    }) {
                        for (hz, py, m_vi, ex_zh, ex_py) in rows.flatten() {
                            if hz.chars().count() < 2 || chosen_items.iter().any(|(h, _, _, _, _)| h == &hz) {
                                continue;
                            }
                            let trimmed_ex = ex_zh.trim().to_string();
                            if !used_sentences.contains(&trimmed_ex)
                                && trimmed_ex.matches(&hz).count() == 1
                                && is_valid_example_sentence(&trimmed_ex)
                            {
                                used_sentences.insert(trimmed_ex.clone());
                                chosen_items.push((hz, py, m_vi, trimmed_ex, ex_py.trim().to_string()));
                            }
                            if chosen_items.len() == 10 {
                                break;
                            }
                        }
                    }
                }
            }
            let mut bank_pairs: Vec<(String, String)> = chosen_items
                .iter()
                .map(|(h, p, _, _, _)| (h.clone(), p.clone()))
                .collect();
            shuffle_slice(&mut bank_pairs, rng_seed ^ 333);
            shuffle_slice(&mut chosen_items, rng_seed ^ 444);
            let bank_terms: Vec<String> = bank_pairs.iter().map(|(h, _)| h.clone()).collect();
            let bank_pinyin: Vec<String> = bank_pairs.iter().map(|(_, p)| p.clone()).collect();
            let bank_json = serde_json::to_string(&bank_terms).unwrap();
            let bank_py_json = serde_json::to_string(&bank_pinyin).unwrap();

            tx.execute(
                "INSERT INTO exam_word_banks (hsk_level, words_json, words_pinyin_json) VALUES (?1, ?2, ?3)",
                params![lvl, bank_json, bank_py_json],
            )
            .map_err(|e| format!("Insert word bank error: {e}"))?;
            let wb_id = tx.last_insert_rowid();
            word_bank_out = Some(ExamWordBank {
                id: wb_id,
                words: bank_terms,
                words_pinyin: bank_pinyin,
            });

            for (i, (hz, py, m_vi, full_s, full_py)) in chosen_items.iter().enumerate() {
                used_sentences.insert(full_s.clone());
                let blank_s = full_s.replacen(hz, "______", 1);
                // Chỗ trống ______ không hiện Pinyin gợi ý để tránh lộ đáp án
                let blank_py = mask_pinyin_term(&full_py, py);
                let exp = format!(
                    "Chỗ trống cần từ「{}」({}) mang nghĩa \"{}\". Ghép vào câu hoàn chỉnh: 「{}」.",
                    hz, py, m_vi, full_s
                );
                let trans_vi = format!("Từ cần điền: {} ({}) — {}", hz, py, m_vi);
                let tip = format!("Ghi nhớ từ vựng「{}」({}) để điền nhanh theo ngữ cảnh.", hz, py);
                let order_idx = (11 + i) as i32;

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index, word_bank_id,
                        prompt_zh, prompt_pinyin, prompt_vi, correct_answer,
                        explanation_vi, translation_vi, error_highlight, corrected_zh, corrected_pinyin, grammar_tip
                     ) VALUES (?1, 2, 'fill_blank', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, '______', ?10, ?11, ?12)",
                    params![lvl, order_idx, wb_id, blank_s, blank_py, m_vi, hz, exp, trans_vi, full_s, full_py, tip],
                )
                .map_err(|e| format!("Insert fill_blank error: {e}"))?;

                questions_out.push(ExamQuestion {
                    id: tx.last_insert_rowid(),
                    hsk_level: lvl.to_string(),
                    test_number: 2,
                    part_code: "fill_blank".to_string(),
                    order_index: order_idx,
                    passage_id: None,
                    word_bank_id: Some(wb_id),
                    image_path: None,
                    prompt_zh: blank_s,
                    prompt_pinyin: blank_py,
                    prompt_vi: m_vi.clone(),
                    options: Vec::new(),
                    options_pinyin: Vec::new(),
                    required_keywords: Vec::new(),
                    sample_answer_zh: String::new(),
                    explanation_vi: exp,
                    translation_vi: trans_vi,
                    error_highlight: "______".to_string(),
                    corrected_zh: full_s.clone(),
                    corrected_pinyin: full_py.clone(),
                    grammar_tip: tip,
                });
            }

            // 10 câu sentence_order (100% câu duy nhất, không trùng fill_blank)
            let mut order_curated = curated_natural_sentences(lvl);
            shuffle_slice(&mut order_curated, rng_seed ^ 313);
            order_curated.sort_by_key(|(s, _)| if prev_set.contains(s) { 1 } else { 0 });
            let mut order_curated_idx = 0usize;
            let mut order_cursor = 10usize;
            for i in 0..10 {
                let mut chosen = &pool[order_cursor % pool.len()];
                let mut found_pair: Option<(String, String)> = None;
                for step in 0..pool.len() {
                    let cand_w = &pool[(order_cursor + step) % pool.len()];
                    if let Some((cs, cpy)) = pick_real_example(cand_w, lvl) {
                        if !used_sentences.contains(&cs) {
                            chosen = cand_w;
                            found_pair = Some((cs, cpy));
                            order_cursor += step + 1;
                            break;
                        }
                    }
                }
                let (full_s, full_py) = if let Some(pair) = found_pair {
                    pair
                } else {
                    let mut picked = order_curated[i % order_curated.len()].clone();
                    while order_curated_idx < order_curated.len() {
                        let cand = &order_curated[order_curated_idx];
                        order_curated_idx += 1;
                        if !used_sentences.contains(&cand.0) {
                            picked = cand.clone();
                            break;
                        }
                    }
                    picked
                };
                used_sentences.insert(full_s.clone());
                let w = chosen;
                let segs = split_sentence_into_4_segments(&full_s);
                let mut tagged: Vec<(usize, String)> = segs.into_iter().enumerate().collect();
                shuffle_slice(&mut tagged, i as u64 + 555);

                let labels = ["A", "B", "C", "D"];
                let opts: Vec<String> = tagged
                    .iter()
                    .enumerate()
                    .map(|(k, (_, text))| format!("{}. {}", labels[k], text))
                    .collect();

                let mut order_letters = Vec::new();
                for orig_idx in 0..4 {
                    if let Some(pos) = tagged.iter().position(|(oi, _)| *oi == orig_idx) {
                        order_letters.push(labels[pos]);
                    }
                }
                let correct_seq = order_letters.join(" ");
                let opts_json = serde_json::to_string(&opts).unwrap();
                let order_idx = (31 + i) as i32;
                let exp = format!(
                    "Trật tự câu chuẩn tiếng Trung: Chủ ngữ + (Thời gian/Địa điểm) + Động từ + Tân ngữ. Câu đúng là 「{}」.",
                    full_s
                );
                let trans_vi = format!("Từ khóa câu: {} ({})", w.hanzi, w.meaning_vi);
                let tip = "Luôn xác định Chủ ngữ và Động từ chính trước, sau đó đặt Thời gian / Địa điểm trước Động từ.".to_string();

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index,
                        prompt_zh, prompt_pinyin, prompt_vi, options_json, correct_answer,
                        explanation_vi, translation_vi, corrected_zh, corrected_pinyin, grammar_tip
                     ) VALUES (?1, 2, 'sentence_order', ?2, 'Sắp xếp thành câu hoàn chỉnh:', ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    params![lvl, order_idx, full_py, w.meaning_vi, opts_json, correct_seq, exp, trans_vi, full_s, full_py, tip],
                )
                .map_err(|e| format!("Insert sentence_order error: {e}"))?;

                questions_out.push(ExamQuestion {
                    id: tx.last_insert_rowid(),
                    hsk_level: lvl.to_string(),
                    test_number: 2,
                    part_code: "sentence_order".to_string(),
                    order_index: order_idx,
                    passage_id: None,
                    word_bank_id: None,
                    image_path: None,
                    prompt_zh: "Sắp xếp thành câu hoàn chỉnh:".to_string(),
                    prompt_pinyin: full_py.clone(),
                    prompt_vi: w.meaning_vi.clone(),
                    options: opts,
                    options_pinyin: Vec::new(),
                    required_keywords: Vec::new(),
                    sample_answer_zh: String::new(),
                    explanation_vi: exp,
                    translation_vi: trans_vi,
                    error_highlight: String::new(),
                    corrected_zh: full_s,
                    corrected_pinyin: full_py,
                    grammar_tip: tip,
                });
            }
        }
        3 => {
            // Phần I — Trả lời tình huống (order_index 1..10, 100% câu hỏi tự nhiên viết sẵn)
            let mut qa_pool = curated_open_qa(lvl);
            shuffle_slice(&mut qa_pool, rng_seed ^ 404);
            qa_pool.sort_by_key(|qa| if prev_set.contains(qa.prompt_zh) { 1 } else { 0 });
            for (i, qa) in qa_pool.into_iter().take(10).enumerate() {
                let req_kws: Vec<String> = qa.req_kws.iter().map(|s| (*s).to_string()).collect();
                let req_json = serde_json::to_string(&req_kws).unwrap();
                let exp_vi = format!(
                    "Trả lời tự nhiên đúng trọng tâm câu hỏi, viết thành câu hoàn chỉnh (mẫu tham khảo: {}).",
                    qa.sample_zh
                );
                let tip = "Viết câu hoàn chỉnh ≥ 4 chữ Hán, chứa từ khóa gợi ý và kết thúc bằng dấu câu (。/？/！).".to_string();
                let order_idx = (1 + i) as i32;

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index,
                        prompt_zh, prompt_pinyin, prompt_vi, required_keywords_json, sample_answer_zh,
                        explanation_vi, corrected_zh, corrected_pinyin, grammar_tip
                     ) VALUES (?1, 3, 'open_qa', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    params![
                        lvl,
                        order_idx,
                        qa.prompt_zh,
                        qa.prompt_py,
                        qa.prompt_vi,
                        req_json,
                        qa.sample_zh,
                        exp_vi,
                        qa.sample_zh,
                        qa.sample_py,
                        tip
                    ],
                )
                .map_err(|e| format!("Insert open_qa error: {e}"))?;

                questions_out.push(ExamQuestion {
                    id: tx.last_insert_rowid(),
                    hsk_level: lvl.to_string(),
                    test_number: 3,
                    part_code: "open_qa".to_string(),
                    order_index: order_idx,
                    passage_id: None,
                    word_bank_id: None,
                    image_path: None,
                    prompt_zh: qa.prompt_zh.to_string(),
                    prompt_pinyin: qa.prompt_py.to_string(),
                    prompt_vi: qa.prompt_vi.to_string(),
                    options: Vec::new(),
                    options_pinyin: Vec::new(),
                    required_keywords: req_kws,
                    sample_answer_zh: qa.sample_zh.to_string(),
                    explanation_vi: exp_vi,
                    translation_vi: String::new(),
                    error_highlight: String::new(),
                    corrected_zh: qa.sample_zh.to_string(),
                    corrected_pinyin: qa.sample_py.to_string(),
                    grammar_tip: tip,
                });
            }

            // Phần II — Đặt câu theo gợi ý (order_index 11..20)
            let mut structures: Vec<(&str, &str, &str)> = match lvl {
                "1" => vec![
                    ("很", "hěn", "Dùng '很 + Tính từ' (VD: 今天很忙)."),
                    ("在", "zài", "Dùng '在 + Nơi chốn + Động từ' (VD: 在学校学习)."),
                    ("喜欢", "xǐhuan", "Dùng '喜欢 + Danh từ/Động từ'."),
                    ("想", "xiǎng", "Dùng '想 + Động từ' để diễn tả mong muốn."),
                    ("有 / 没有", "yǒu / méiyǒu", "Dùng '有' hoặc phủ định '没有'."),
                    ("去 + Nơi chốn", "qù", "Dùng '去 + Địa điểm + Làm gì'."),
                    ("和……一起", "hé……yìqǐ", "Dùng 'A 和 B 一起 + Động từ'."),
                    ("……吗？", "ma", "Đặt câu hỏi Có/Không với trợ từ '吗'."),
                    ("……了", "le", "Biểu thị hành động đã xảy ra với '了'."),
                    ("会", "huì", "Dùng '会 + Động từ' chỉ kỹ năng biết làm gì."),
                ],
                "2" => vec![
                    ("比", "bǐ", "Câu so sánh 'A 比 B + Tính từ'."),
                    ("因为……所以……", "yīnwèi……suǒyǐ……", "Câu nhân quả '因为……所以……'."),
                    ("虽然……但是……", "suīrán……dànshì……", "Câu chuyển ngoặt '虽然……但是……'."),
                    ("已经……了", "yǐjīng……le", "Biểu thị hành động đã hoàn thành '已经……了'."),
                    ("……过", "guo", "Diễn tả kinh nghiệm từng làm gì 'Động từ + 过'."),
                    ("正在……呢", "zhèngzài……ne", "Diễn tả hành động đang diễn ra."),
                    ("最", "zuì", "So sánh nhất '最 + Tính từ'."),
                    ("觉得", "juéde", "Nêu cảm nhận cá nhân với '觉得'."),
                    ("准备", "zhǔnbèi", "Diễn tả dự định '准备 + Động từ'."),
                    ("……得……", "de", "Bổ ngữ trình độ 'Động từ + 得 + Tính từ'."),
                ],
                "3" | "4" => vec![
                    ("越来越", "yuèláiyuè", "Dùng '越来越' để diễn tả mức độ tăng dần."),
                    ("不但……而且……", "búdàn……érqiě……", "Câu phức tăng tiến: 不但……而且……"),
                    ("把……", "bǎ……", "Câu chữ 把: Chủ ngữ + 把 + Tân ngữ + Động từ + Thành phần khác."),
                    ("被……", "bèi……", "Câu bị động: Chủ ngữ + 被 + Tác nhân + Động từ."),
                    ("不管……都……", "bùguǎn……dōu……", "Câu điều kiện không giới hạn: 不管……都……"),
                    ("一边……一边……", "yìbiān……yìbiān……", "Hai hành động diễn ra song song."),
                    ("对……感兴趣", "duì……gǎn xìngqù", "Diễn tả sự hứng thú với điều gì."),
                    ("除了……以外", "chúle……yǐwài", "Cấu trúc loại trừ hoặc bổ sung: 除了……以外."),
                    ("只要……就……", "zhǐyào……jiù……", "Câu điều kiện đủ: 只要……就……"),
                    ("……极了", "jíle", "Mức độ cực cao: Tính từ + 极了."),
                ],
                _ => vec![
                    ("之所以……是因为……", "zhīsuǒyǐ……shì yīnwèi……", "Giải thích nguyên nhân trang trọng: 之所以……是因为……"),
                    ("与其……不如……", "yǔqí……bùrú……", "So sánh lựa chọn: 与其……不如……"),
                    ("即便……也……", "jíbiàn……yě……", "Nhượng bộ giả thiết: 即便……也……"),
                    ("固然……但也……", "gùrán……dàn yě……", "Thừa nhận một mặt rồi chuyển ý: 固然……但也……"),
                    ("随着……", "suízhe……", "Cùng với sự biến đổi của...: 随着……"),
                    ("无论……都……", "wúlùn……dōu……", "Khẳng định không đổi trong mọi tình huống."),
                    ("宁可……也不……", "nìngkě……yě bù……", "Lựa chọn kiên quyết thà... chứ không..."),
                    ("不仅……反而……", "bùjǐn……fǎn'ér……", "Chuyển ý trái ngược bất ngờ."),
                    ("免得……", "miǎnde……", "Phòng tránh điều không mong muốn xảy ra."),
                    ("归根结底", "guīgēnjiédǐ", "Tổng kết vấn đề: xét cho cùng / quy về cốt lõi."),
                ],
            };
            shuffle_slice(&mut structures, rng_seed ^ 71);

            let mut valid_targets: Vec<&WordWithSrs> = Vec::new();
            let mut seen_target_hz: HashSet<String> = HashSet::new();
            for w in &pool {
                if is_valid_target_word(w) && seen_target_hz.insert(w.hanzi.clone()) {
                    valid_targets.push(w);
                }
            }
            if valid_targets.len() < 10 {
                for w in &pool {
                    if !w.hanzi.trim().is_empty() && seen_target_hz.insert(w.hanzi.clone()) {
                        valid_targets.push(w);
                    }
                    if valid_targets.len() >= 12 {
                        break;
                    }
                }
            }
            shuffle_slice(&mut valid_targets, rng_seed ^ 707);
            valid_targets.sort_by_key(|w| {
                if prev_set.iter().any(|p| p.starts_with(&w.hanzi)) {
                    1
                } else {
                    0
                }
            });

            for i in 0..10 {
                let w = valid_targets[i % valid_targets.len()];
                let (st_label, st_py, st_note) = structures[i % structures.len()];
                let st_kw = st_label
                    .split(|c| c == '…' || c == ' ' || c == '+')
                    .next()
                    .unwrap_or(st_label)
                    .trim();
                let req_kws = if st_label.contains("不但") {
                    vec![w.hanzi.clone(), "不但".to_string(), "而且".to_string()]
                } else if st_label.contains("因为") {
                    vec![w.hanzi.clone(), "因为".to_string(), "所以".to_string()]
                } else if st_label.contains("虽然") {
                    vec![w.hanzi.clone(), "虽然".to_string(), "但是".to_string()]
                } else if st_label == "有 / 没有" {
                    vec![w.hanzi.clone(), "有|没有".to_string()]
                } else {
                    vec![w.hanzi.clone(), st_kw.to_string()]
                };
                let prompt_zh = format!("{}、{}", w.hanzi, st_label);
                let prompt_py = format!("{} · {}", w.pinyin, st_py);
                let prompt_vi = format!(
                    "Đặt câu với từ '{}' ({}) kết hợp cấu trúc '{}'",
                    w.hanzi, w.meaning_vi, st_label
                );
                let scene_opt: Option<String> = pick_scene_for_word(&w.hanzi).map(str::to_string);
                let (sample, sample_py) = ensure_sentence_with_pinyin(w, lvl, i, "我", "Wǒ");
                used_sentences.insert(sample.clone());
                let req_json = serde_json::to_string(&req_kws).unwrap();
                let order_idx = (11 + i) as i32;
                let tip = format!("Luôn dùng đủ từ khóa ({}) và kết thúc bằng dấu câu (。/？/！).", req_kws.join(", "));

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index, image_path,
                        prompt_zh, prompt_pinyin, prompt_vi, required_keywords_json, sample_answer_zh,
                        explanation_vi, corrected_zh, corrected_pinyin, grammar_tip
                     ) VALUES (?1, 3, 'picture_sentence', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                    params![lvl, order_idx, scene_opt, prompt_zh, prompt_py, prompt_vi, req_json, sample, st_note, sample, sample_py, tip],
                )
                .map_err(|e| format!("Insert picture_sentence error: {e}"))?;

                questions_out.push(ExamQuestion {
                    id: tx.last_insert_rowid(),
                    hsk_level: lvl.to_string(),
                    test_number: 3,
                    part_code: "picture_sentence".to_string(),
                    order_index: order_idx,
                    passage_id: None,
                    word_bank_id: None,
                    image_path: scene_opt,
                    prompt_zh,
                    prompt_pinyin: prompt_py,
                    prompt_vi,
                    options: Vec::new(),
                    options_pinyin: Vec::new(),
                    required_keywords: req_kws,
                    sample_answer_zh: sample.clone(),
                    explanation_vi: st_note.to_string(),
                    translation_vi: String::new(),
                    error_highlight: String::new(),
                    corrected_zh: sample,
                    corrected_pinyin: sample_py,
                    grammar_tip: tip,
                });
            }
        }
        _ => return Err(format!("Invalid test_number: {test_number}")),
    }

    tx.commit()
        .map_err(|e| format!("Commit dynamic exam error: {e}"))?;

    Ok(ExamTestPayload {
        hsk_level: lvl.to_string(),
        test_number,
        passages,
        word_bank: word_bank_out,
        questions: questions_out,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;

    #[test]
    fn test_all_levels_exam_quality() {
        let tmp = std::env::temp_dir().join("panda_hsk_exam_audit.db");
        let _ = std::fs::remove_file(&tmp);
        let conn = init_db(&tmp).expect("init_db");

        for &lvl in LEVEL_ORDER {
            let max_rank = hsk_level_rank(lvl);
            for round in 0..5 {
                for test_num in 1..=3 {
                    let payload = generate_dynamic_exam(
                        &conn,
                        lvl,
                        test_num,
                        Some((round as u64 + 1) * 99991 + test_num as u64),
                        None,
                    )
                        .unwrap_or_else(|e| panic!("HSK {lvl} round {round} test {test_num} failed: {e}"));
                    assert_eq!(
                        payload.questions.len(),
                        20,
                        "HSK {lvl} round {round} test {test_num} should have 20 questions"
                    );

                    // Check passages
                    for p in &payload.passages {
                        assert!(!p.content_zh.trim().is_empty());
                        assert!(!p.content_pinyin.trim().is_empty());
                        assert!(!p.content_zh.contains("小张们"));
                        assert!(!p.content_zh.contains("小李们"));
                        assert!(!p.content_zh.contains("小王们"));
                        assert!(!p.content_zh.contains("小陈们"));
                        assert!(!p.content_pinyin.contains("Zhāngmen"));
                        assert!(!p.content_pinyin.contains("Lǐmen"));
                    }

                    // Deduplicate prompts across the exam (except fixed-header parts whose content is in options/corrected_zh)
                    let mut seen_prompts = HashSet::new();
                    for q in &payload.questions {
                        if q.part_code != "grammar_error" && q.part_code != "sentence_order" {
                            assert!(
                                seen_prompts.insert(q.prompt_zh.clone()),
                                "Duplicate prompt in HSK {lvl} round {round} test {test_num}: {}",
                                q.prompt_zh
                            );
                        }
                        assert!(!q.prompt_zh.trim().is_empty());
                        assert!(!q.prompt_zh.contains("____") || q.part_code == "fill_blank");
                        assert!(!q.prompt_zh.contains("小张们"));
                        assert!(!q.prompt_zh.contains("小李们"));
                    }

                    // Check word bank on test 2: every word used once, 10 unique sentences, 1-1 match, level <= target
                    if test_num == 2 {
                        let wb = payload.word_bank.as_ref().expect("Test 2 must have word_bank");
                        let fb_qs: Vec<&ExamQuestion> = payload
                            .questions
                            .iter()
                            .filter(|q| q.part_code == "fill_blank")
                            .collect();
                        assert_eq!(wb.words.len(), fb_qs.len(), "word_bank.len() must equal fill_blank len");
                        assert_eq!(wb.words.len(), 10, "Word bank must have 10 words");
                        assert_eq!(wb.words_pinyin.len(), 10, "Word bank pinyin must have 10 items");
                        let wb_set: HashSet<&str> = wb.words.iter().map(|s| s.as_str()).collect();
                        assert_eq!(wb_set.len(), 10, "Word bank must contain 10 distinct words in HSK {lvl}");

                        // Verify 1-1 match with DB correct_answer
                        let mut db_stmt = conn
                            .prepare("SELECT correct_answer FROM exam_questions WHERE hsk_level = ?1 AND test_number = 2 AND part_code = 'fill_blank'")
                            .unwrap();
                        let db_answers: HashSet<String> = db_stmt
                            .query_map(params![lvl], |r| r.get::<_, String>(0))
                            .unwrap()
                            .filter_map(Result::ok)
                            .collect();
                        assert_eq!(db_answers.len(), 10);
                        for w in &wb.words {
                            assert!(db_answers.contains(w), "Word bank word {w} missing from fill_blank answers");
                        }

                        // Verify none of the word_bank words exceed target level
                        for w in &wb.words {
                            if let Ok(w_lvl) = conn.query_row(
                                "SELECT MIN(CAST(CASE WHEN hsk_level = '7-9' THEN '7' ELSE hsk_level END AS INTEGER)) FROM words WHERE hanzi = ?1",
                                params![w],
                                |r| r.get::<_, i32>(0),
                            ) {
                                assert!(
                                    w_lvl <= max_rank,
                                    "fill_blank word '{w}' (HSK {w_lvl}) exceeds target HSK {lvl}"
                                );
                            }
                        }

                        let fb_sentences: HashSet<&str> = fb_qs.iter().map(|q| q.corrected_zh.as_str()).collect();
                        assert_eq!(fb_sentences.len(), 10, "fill_blank must have 10 distinct sentences in HSK {lvl}");
                        let so_sentences: HashSet<&str> = payload
                            .questions
                            .iter()
                            .filter(|q| q.part_code == "sentence_order")
                            .map(|q| q.corrected_zh.as_str())
                            .collect();
                        assert_eq!(so_sentences.len(), 10, "sentence_order must have 10 distinct sentences in HSK {lvl}");
                    }

                    if test_num == 1 {
                        let mut seen_grammar_opts = HashSet::new();
                        for q in payload.questions.iter().filter(|q| q.part_code == "grammar_error") {
                            for opt in &q.options {
                                let body = opt.splitn(2, ". ").nth(1).unwrap_or(opt.as_str());
                                assert!(
                                    seen_grammar_opts.insert(body.to_string()),
                                    "Duplicate grammar_error sentence in HSK {lvl}: {body}"
                                );
                            }
                        }
                    }

                    for q in &payload.questions {
                        match q.part_code.as_str() {
                            "reading_tf" => {
                                assert_eq!(q.options.len(), 2);
                                assert!(!q.prompt_pinyin.trim().is_empty());
                                assert!(is_valid_example_sentence(&q.prompt_zh));
                            }
                            "grammar_error" => {
                                assert_eq!(q.options.len(), 4);
                                assert_eq!(q.options_pinyin.len(), 4);
                            }
                            "fill_blank" => {
                                assert!(q.prompt_zh.contains("______"));
                                assert!(q.prompt_pinyin.contains("______"));
                                assert!(!q.prompt_vi.trim().is_empty());
                                assert!(is_valid_example_sentence(&q.corrected_zh));
                            }
                            "sentence_order" => {
                                assert_eq!(q.options.len(), 4);
                                assert!(is_valid_example_sentence(&q.corrected_zh));
                            }
                            "picture_sentence" => {
                                assert!(!q.prompt_pinyin.trim().is_empty());
                                assert!(!q.sample_answer_zh.trim().is_empty());
                                assert!(!q.required_keywords.is_empty());
                                assert!(is_valid_example_sentence(&q.sample_answer_zh));
                                let kw = &q.required_keywords[0];
                                assert_eq!(q.image_path.as_deref(), pick_scene_for_word(kw));
                            }
                            "open_qa" => {
                                assert!(!q.prompt_pinyin.trim().is_empty());
                                assert!(!q.sample_answer_zh.trim().is_empty());
                                assert!(!q.required_keywords.is_empty());
                                assert!(
                                    curated_open_qa(lvl).iter().any(|c| c.prompt_zh == q.prompt_zh),
                                    "open_qa prompt must come from curated_open_qa: {}",
                                    q.prompt_zh
                                );
                            }
                            other => panic!("Unexpected part_code: {other}"),
                        }
                    }

                    if test_num == 3 {
                        for (idx, q) in payload.questions.iter().enumerate() {
                            if idx < 10 {
                                assert_eq!(q.part_code, "open_qa", "First 10 of Test 3 must be open_qa (Phần I)");
                            } else {
                                assert_eq!(q.part_code, "picture_sentence", "Last 10 of Test 3 must be picture_sentence (Phần II)");
                            }
                            assert_eq!(q.order_index, (idx + 1) as i32);
                        }
                    }
                }
            }
        }

        drop(conn);
        let _ = std::fs::remove_file(&tmp);
    }
}
