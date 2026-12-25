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

fn is_valid_example_sentence(zh: &str) -> bool {
    let trimmed = zh.trim();
    if trimmed.is_empty() {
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
    let ex = w.example_zh.trim();
    let ex_py = w.example_pinyin.trim();
    if ex.is_empty() || ex_py.is_empty() || !ex.contains(&w.hanzi) || !is_valid_example_sentence(ex) {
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
        ],
        _ => vec![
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

fn pick_scene_for_word(idx: usize, hanzi: &str) -> &'static str {
    if hanzi.contains("车") || hanzi.contains("铁") || hanzi.contains("路") {
        "train"
    } else if hanzi.contains("灯") || hanzi.contains("走") {
        "traffic_light"
    } else if hanzi.contains("衣") || hanzi.contains("裙") || hanzi.contains("试") {
        "clothes"
    } else if hanzi.contains("病") || hanzi.contains("医") || hanzi.contains("烧") {
        "sick"
    } else if hanzi.contains("雨") || hanzi.contains("天") {
        "rain"
    } else if hanzi.contains("学") || hanzi.contains("书") || hanzi.contains("字") {
        "study"
    } else if hanzi.contains("会") || hanzi.contains("工") || hanzi.contains("司") {
        "meeting"
    } else {
        const SCENES: &[&str] = &[
            "train",
            "study",
            "meeting",
            "clothes",
            "badminton",
            "desk",
            "watermelon",
            "rain",
            "traffic_light",
            "sick",
        ];
        SCENES[idx % SCENES.len()]
    }
}

pub fn generate_dynamic_exam(
    conn: &Connection,
    hsk_level: &str,
    test_number: i32,
) -> Result<ExamTestPayload, String> {
    let lvl = hsk_level.trim();
    let pool = fetch_word_pool(conn, lvl, 160)?;
    if pool.is_empty() {
        return Err(format!("Kho từ HSK {lvl} đang trống."));
    }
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

            let curated_passages = curated_reading_passages(lvl);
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
                    let make_false = (q_i + p_idx) % 2 == 1;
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
            shuffle_slice(&mut distractor_pool, Utc::now().timestamp() as u64 ^ 77);
            let grammar_pool = build_grammar_error_pool(lvl, Utc::now().timestamp() as u64);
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
                shuffle_slice(&mut raw_opts, i as u64 + 99);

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

            let curated_sents = curated_natural_sentences(lvl);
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
            // Pass 3: fallback truy vấn các từ >= 2 chữ Hán có example_zh chuẩn trong DB
            if chosen_items.len() < 10 {
                if let Ok(mut stmt) = tx.prepare(
                    "SELECT hanzi, pinyin, meaning_vi, example_zh, example_pinyin
                     FROM words
                     WHERE LENGTH(hanzi) >= 2
                       AND INSTR(example_zh, hanzi) > 0
                       AND LENGTH(TRIM(example_zh)) >= 4
                     ORDER BY CASE WHEN hsk_level = ?1 THEN 0 ELSE 1 END, RANDOM()
                     LIMIT 80",
                ) {
                    if let Ok(rows) = stmt.query_map(params![lvl], |r| {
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
            shuffle_slice(&mut bank_pairs, 333);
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
            shuffle_slice(&mut order_curated, Utc::now().timestamp() as u64 ^ 313);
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
            shuffle_slice(&mut structures, Utc::now().timestamp() as u64 + 71);

            for i in 0..10 {
                let w = &pool[i % pool.len()];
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
                } else {
                    vec![w.hanzi.clone(), st_kw.to_string()]
                };
                let prompt_zh = format!("{}、{}", w.hanzi, st_label);
                let prompt_py = format!("{} · {}", w.pinyin, st_py);
                let prompt_vi = format!(
                    "Đặt câu với từ '{}' ({}) kết hợp cấu trúc '{}'",
                    w.hanzi, w.meaning_vi, st_label
                );
                let scene = pick_scene_for_word(i, &w.hanzi).to_string();
                let (sample, sample_py) = ensure_sentence_with_pinyin(w, lvl, i, "我", "Wǒ");
                let req_json = serde_json::to_string(&req_kws).unwrap();
                let order_idx = (21 + i) as i32;
                let tip = format!("Luôn dùng đủ từ khóa ({}) và kết thúc bằng dấu câu (。/？/！).", req_kws.join(", "));

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index, image_path,
                        prompt_zh, prompt_pinyin, prompt_vi, required_keywords_json, sample_answer_zh,
                        explanation_vi, corrected_zh, corrected_pinyin, grammar_tip
                     ) VALUES (?1, 3, 'picture_sentence', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                    params![lvl, order_idx, scene, prompt_zh, prompt_py, prompt_vi, req_json, sample, st_note, sample, sample_py, tip],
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
                    image_path: Some(scene),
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

            for i in 0..10 {
                let w = &pool[(10 + i) % pool.len()];
                let (q_zh, q_py, q_vi, req_kws, sample_zh) = if lvl == "1" {
                    match i % 10 {
                        0 => (
                            format!("你喜欢“{}”吗？为什么？", w.hanzi),
                            format!("Nǐ xǐhuan “{}” ma? Wèishénme?", w.pinyin),
                            format!("Bạn có thích '{}' ({}) không? Tại sao?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我很喜欢{}，因为很好。", w.hanzi),
                        ),
                        1 => (
                            format!("你今天想“{}”吗？", w.hanzi),
                            format!("Nǐ jīntiān xiǎng “{}” ma?", w.pinyin),
                            format!("Hôm nay bạn có muốn '{}' ({}) không?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我今天很想{}。", w.hanzi),
                        ),
                        2 => (
                            format!("你每天什么时候“{}”？", w.hanzi),
                            format!("Nǐ měitiān shénme shíhou “{}”?", w.pinyin),
                            format!("Mỗi ngày bạn '{}' ({}) vào lúc nào?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我每天上午在学校{}。", w.hanzi),
                        ),
                        3 => (
                            format!("你在哪儿看到过“{}”？", w.hanzi),
                            format!("Nǐ zài nǎr kàndào guo “{}”?", w.pinyin),
                            format!("Bạn từng thấy '{}' ({}) ở đâu?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我在学校看到过{}。", w.hanzi),
                        ),
                        4 => (
                            format!("你的朋友也喜欢“{}”吗？", w.hanzi),
                            format!("Nǐ de péngyou yě xǐhuan “{}” ma?", w.pinyin),
                            format!("Bạn của bạn cũng thích '{}' ({}) chứ?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("是的，我的朋友也很喜欢{}。", w.hanzi),
                        ),
                        5 => (
                            format!("你觉得“{}”好吗？", w.hanzi),
                            format!("Nǐ juéde “{}” hǎo ma?", w.pinyin),
                            format!("Bạn thấy '{}' ({}) thế nào?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我觉得{}很好，我很喜欢。", w.hanzi),
                        ),
                        6 => (
                            format!("昨天你“{}”了吗？", w.hanzi),
                            format!("Zuótiān nǐ “{}” le ma?", w.pinyin),
                            format!("Hôm qua bạn đã '{}' ({}) chưa?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("昨天下午我{}了。", w.hanzi),
                        ),
                        7 => (
                            format!("明天你想和谁一起“{}”？", w.hanzi),
                            format!("Míngtiān nǐ xiǎng hé shéi yìqǐ “{}”?", w.pinyin),
                            format!("Ngày mai bạn muốn cùng ai '{}' ({})?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("明天我想和朋友一起{}。", w.hanzi),
                        ),
                        8 => (
                            format!("在家里，谁最喜欢“{}”？", w.hanzi),
                            format!("Zài jiālǐ, shéi zuì xǐhuan “{}”?", w.pinyin),
                            format!("Ở nhà, ai thích '{}' ({}) nhất?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("在家里，妈妈最喜欢{}。", w.hanzi),
                        ),
                        _ => (
                            format!("你会用中文说“{}”吗？请写一个句子。", w.hanzi),
                            format!("Nǐ huì yòng Zhōngwén shuō “{}” ma? Qǐng xiě yí gè jùzi.", w.pinyin),
                            format!("Bạn biết nói '{}' ({}) bằng tiếng Trung chưa? Hãy viết 1 câu.", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我每天都练习{}。", w.hanzi),
                        ),
                    }
                } else if lvl == "2" {
                    match i % 10 {
                        0 => (
                            format!("你喜欢“{}”吗？请用“因为”回答。", w.hanzi),
                            format!("Nǐ xǐhuan “{}” ma? Qǐng yòng “yīnwèi” huídá.", w.pinyin),
                            format!("Bạn có thích '{}' ({}) không? Trả lời với '因为'.", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone(), "因为".to_string()],
                            format!("我很喜欢{}，因为很有意思。", w.hanzi),
                        ),
                        1 => (
                            format!("你以前“{}”过吗？感觉怎么样？", w.hanzi),
                            format!("Nǐ yǐqián “{}” guo ma? Gǎnjué zěnmeyàng?", w.pinyin),
                            format!("Trước đây bạn từng '{}' ({}) chưa? Cảm thấy thế nào?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我以前{}过，觉得非常不错。", w.hanzi),
                        ),
                        2 => (
                            format!("周末你准备“{}”吗？", w.hanzi),
                            format!("Zhōumò nǐ zhǔnbèi “{}” ma?", w.pinyin),
                            format!("Cuối tuần bạn dự định '{}' ({}) không?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("周末我准备和朋友一起{}。", w.hanzi),
                        ),
                        3 => (
                            format!("对你来说，“{}”难不难？为什么？", w.hanzi),
                            format!("Duì nǐ láishuō, “{}” nán bù nán? Wèishénme?", w.pinyin),
                            format!("Với bạn, '{}' ({}) có khó không? Tại sao?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我觉得{}不难，因为我经常练习。", w.hanzi),
                        ),
                        4 => (
                            format!("你经常和同学聊“{}”吗？", w.hanzi),
                            format!("Nǐ jīngcháng hé tóngxué liáo “{}” ma?", w.pinyin),
                            format!("Bạn có thường nói chuyện với bạn học về '{}' ({}) không?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我经常和同学聊{}。", w.hanzi),
                        ),
                        5 => (
                            format!("虽然很忙，你每天还会“{}”吗？", w.hanzi),
                            format!("Suīrán hěn máng, nǐ měitiān hái huì “{}” ma?", w.pinyin),
                            format!("Tuy bận nhưng mỗi ngày bạn vẫn '{}' ({}) chứ?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("虽然很忙，但是我每天都会{}。", w.hanzi),
                        ),
                        6 => (
                            format!("你已经学过“{}”了吗？", w.hanzi),
                            format!("Nǐ yǐjīng xué guo “{}” le ma?", w.pinyin),
                            format!("Bạn đã học '{}' ({}) rồi phải không?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我已经学过{}了，现在会用了。", w.hanzi),
                        ),
                        7 => (
                            format!("为什么大家都很看重“{}”？", w.hanzi),
                            format!("Wèishénme dàjiā dōu hěn kànzhòng “{}”?", w.pinyin),
                            format!("Tại sao mọi người đều coi trọng '{}' ({})?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("因为{}对我们的生活很有帮助。", w.hanzi),
                        ),
                        8 => (
                            format!("明天早上你打算几点“{}”？", w.hanzi),
                            format!("Míngtiān zǎoshang nǐ dǎsuàn jǐ diǎn “{}”?", w.pinyin),
                            format!("Sáng mai bạn định mấy giờ '{}' ({})?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("明天早上我打算八点{}。", w.hanzi),
                        ),
                        _ => (
                            format!("请用“{}”造一个完整的句子。", w.hanzi),
                            format!("Qǐng yòng “{}” zào yí gè wánzhěng de jùzi.", w.pinyin),
                            format!("Hãy dùng '{}' ({}) đặt một câu hoàn chỉnh.", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我每天都在认真练习{}。", w.hanzi),
                        ),
                    }
                } else {
                    match i % 10 {
                        0 => (
                            format!("你平时怎么学习或使用“{}”？为什么？", w.hanzi),
                            format!("Nǐ píngshí zěnme xuéxí huò shǐyòng “{}”? Wèishénme?", w.pinyin),
                            format!("Bình thường bạn học hoặc sử dụng '{}' ({}) như thế nào? Tại sao?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我平时经常在生活中使用{}，因为这样很有帮助。", w.hanzi),
                        ),
                        1 => (
                            format!("对你来说，“{}”重要吗？请说说理由。", w.hanzi),
                            format!("Duì nǐ láishuō, “{}” zhòngyào ma? Qǐng shuōshuo lǐyóu.", w.pinyin),
                            format!("Đối với bạn, '{}' ({}) có quan trọng không? Hãy nêu lý do.", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("对我来说{}很重要，因为每个人都需要它。", w.hanzi),
                        ),
                        2 => (
                            format!("如果遇到关于“{}”的问题，你会怎么办？", w.hanzi),
                            format!("Rúguǒ yùdào guānyú “{}” de wèntí, nǐ huì zěnmebàn?", w.pinyin),
                            format!("Nếu gặp vấn đề liên quan đến '{}' ({}), bạn sẽ làm thế nào?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("如果遇到关于{}的问题，我会认真思考并想办法解决。", w.hanzi),
                        ),
                        3 => (
                            format!("你喜欢“{}”吗？请用“因为”回答。", w.hanzi),
                            format!("Nǐ xǐhuan “{}” ma? Qǐng yòng “yīnwèi” huídá.", w.pinyin),
                            format!("Bạn có thích '{}' ({}) không? Hãy trả lời dùng '因为'.", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone(), "因为".to_string()],
                            format!("我很喜欢{}，因为{}让我的生活更有意思。", w.hanzi, w.hanzi),
                        ),
                        4 => (
                            format!("为了更好地掌握“{}”，你有什么好习惯？", w.hanzi),
                            format!("Wèile gènghǎo de zhǎngwò “{}”, nǐ yǒu shénme hǎo xíguàn?", w.pinyin),
                            format!("Để nắm vững '{}' ({}) hơn, bạn có thói quen tốt nào?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("为了更好地掌握{}，我每天都会认真练习和复习。", w.hanzi),
                        ),
                        5 => (
                            format!("在工作或学习中，“{}”带来什么变化？", w.hanzi),
                            format!("Zài gōngzuò huò xuéxí zhōng, “{}” dàilái shénme biànhuà?", w.pinyin),
                            format!("Trong công việc hoặc học tập, '{}' ({}) mang lại thay đổi gì?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("{}让我的学习效率越来越高。", w.hanzi),
                        ),
                        6 => (
                            format!("关于“{}”，你最看重哪一点？", w.hanzi),
                            format!("Guānyú “{}”, nǐ zuì kànzhòng nǎ yì diǎn?", w.pinyin),
                            format!("Về '{}' ({}), bạn coi trọng điểm nào nhất?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("关于{}，我最看重的是实际效果。", w.hanzi),
                        ),
                        7 => (
                            format!("你认为年轻人应该怎样看待“{}”？", w.hanzi),
                            format!("Nǐ rènwéi niánqīngrén yīnggāi zěnyàng kàndài “{}”?", w.pinyin),
                            format!("Bạn nghĩ người trẻ nên nhìn nhận '{}' ({}) như thế nào?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("我认为年轻人应该理性地看待{}。", w.hanzi),
                        ),
                        8 => (
                            format!("请举例说明“{}”在生活中的应用。", w.hanzi),
                            format!("Qǐng jǔlì shuōmíng “{}” zài shēnghuó zhōng de yìngyòng.", w.pinyin),
                            format!("Hãy nêu ví dụ về ứng dụng của '{}' ({}) trong đời sống.", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("比如在日常生活中，{}常常帮助我们提高效率。", w.hanzi),
                        ),
                        _ => (
                            format!("随着社会发展，“{}”有什么新趋势？", w.hanzi),
                            format!("Suízhe shèhuì fāzhǎn, “{}” yǒu shénme xīn qūshì?", w.pinyin),
                            format!("Cùng với sự phát triển của xã hội, '{}' ({}) có xu hướng mới nào?", w.hanzi, w.meaning_vi),
                            vec![w.hanzi.clone()],
                            format!("随着社会发展，{}越来越受到大家的关注。", w.hanzi),
                        ),
                    }
                };

                let req_json = serde_json::to_string(&req_kws).unwrap();
                let exp_vi = format!("Câu trả lời cần nhắc tới '{}' và viết thành câu hoàn chỉnh có Chủ ngữ + Vị ngữ.", w.hanzi);
                let tip = "Viết câu hoàn chỉnh ≥ 4 chữ Hán, chứa đúng từ khóa và kết thúc bằng dấu câu (。/？/！).".to_string();
                let order_idx = (1 + i) as i32;

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index,
                        prompt_zh, prompt_pinyin, prompt_vi, required_keywords_json, sample_answer_zh,
                        explanation_vi, corrected_zh, grammar_tip
                     ) VALUES (?1, 3, 'open_qa', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                    params![lvl, order_idx, q_zh, q_py, q_vi, req_json, sample_zh, exp_vi, sample_zh, tip],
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
                    prompt_zh: q_zh,
                    prompt_pinyin: q_py,
                    prompt_vi: q_vi,
                    options: Vec::new(),
                    options_pinyin: Vec::new(),
                    required_keywords: req_kws,
                    sample_answer_zh: sample_zh.clone(),
                    explanation_vi: exp_vi,
                    translation_vi: String::new(),
                    error_highlight: String::new(),
                    corrected_zh: sample_zh,
                    corrected_pinyin: String::new(),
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
            for test_num in 1..=3 {
                let payload = generate_dynamic_exam(&conn, lvl, test_num)
                    .unwrap_or_else(|e| panic!("HSK {lvl} test {test_num} failed: {e}"));
                assert_eq!(
                    payload.questions.len(),
                    20,
                    "HSK {lvl} test {test_num} should have 20 questions"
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

                // Check word bank on test 2: every word used once, 10 unique sentences
                if test_num == 2 {
                    let wb = payload.word_bank.as_ref().expect("Test 2 must have word_bank");
                    assert_eq!(wb.words.len(), 10, "Word bank must have 10 words");
                    assert_eq!(wb.words_pinyin.len(), 10, "Word bank pinyin must have 10 items");
                    let wb_set: HashSet<&str> = wb.words.iter().map(|s| s.as_str()).collect();
                    assert_eq!(wb_set.len(), 10, "Word bank must contain 10 distinct words in HSK {lvl}");
                    let fb_sentences: HashSet<&str> = payload
                        .questions
                        .iter()
                        .filter(|q| q.part_code == "fill_blank")
                        .map(|q| q.corrected_zh.as_str())
                        .collect();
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
                    assert!(!q.prompt_zh.trim().is_empty());
                    assert!(!q.prompt_zh.contains("小张们"));
                    assert!(!q.prompt_zh.contains("小李们"));
                    match q.part_code.as_str() {
                        "reading_tf" => {
                            assert_eq!(q.options.len(), 2);
                            assert!(!q.prompt_pinyin.trim().is_empty());
                        }
                        "grammar_error" => {
                            assert_eq!(q.options.len(), 4);
                            assert_eq!(q.options_pinyin.len(), 4);
                        }
                        "fill_blank" => {
                            assert!(
                                q.prompt_zh.contains("______"),
                                "fill_blank missing blank in HSK {lvl}: {}",
                                q.prompt_zh
                            );
                            assert!(
                                q.prompt_pinyin.contains("______"),
                                "fill_blank leaked pinyin in HSK {lvl}: {}",
                                q.prompt_pinyin
                            );
                        }
                        "sentence_order" => {
                            assert_eq!(q.options.len(), 4);
                        }
                        "picture_sentence" | "open_qa" => {
                            assert!(!q.prompt_pinyin.trim().is_empty());
                            assert!(!q.sample_answer_zh.trim().is_empty());
                            assert!(!q.required_keywords.is_empty());
                        }
                        other => panic!("Unexpected part_code: {other}"),
                    }
                }
            }
        }

        drop(conn);
        let _ = std::fs::remove_file(&tmp);
    }
}
