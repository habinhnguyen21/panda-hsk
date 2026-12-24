use crate::models::{
    ExamPassage, ExamQuestion, ExamTestPayload, ExamWordBank, WordWithSrs,
};
use chrono::Utc;
use rusqlite::{params, Connection, Row};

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
        ORDER BY COALESCE(s.lapses, 0) DESC, RANDOM()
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

    shuffle_slice(&mut pool, 42);
    Ok(pool)
}

fn is_numeral_word(hz: &str, pos: &str) -> bool {
    pos.contains("Số từ")
        || matches!(
            hz,
            "零" | "一"
                | "二"
                | "两"
                | "三"
                | "四"
                | "五"
                | "六"
                | "七"
                | "八"
                | "九"
                | "十"
                | "百"
                | "千"
                | "万"
                | "半"
                | "几"
                | "多少"
        )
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

fn ensure_sentence_with_pinyin(
    w: &WordWithSrs,
    idx: usize,
    subject_zh: &str,
    subject_py: &str,
) -> (String, String) {
    let ex = w.example_zh.trim();
    let ex_py = w.example_pinyin.trim();
    if !ex.is_empty()
        && ex.contains(&w.hanzi)
        && ex.chars().count() >= 6
        && !ex_py.is_empty()
        && is_valid_example_sentence(ex)
    {
        return (ex.to_string(), ex_py.to_string());
    }
    let pos = w.part_of_speech.as_str();
    let hz = w.hanzi.trim();
    let py = w.pinyin.trim();

    if is_numeral_word(hz, pos) {
        return match idx % 3 {
            0 => (
                format!("为了做好准备，{subject_zh}提前了解了{hz}个问题。"),
                format!("Wèile zuòhǎo zhǔnbèi, {subject_py} tíqián liǎojiě le {py} gè wèntí."),
            ),
            1 => (
                format!("{subject_zh}今天买了{hz}本汉语书。"),
                format!("{subject_py} jīntiān mǎi le {py} běn Hànyǔ shū."),
            ),
            _ => (
                format!("桌子上放着{hz}个苹果。"),
                format!("Zhuōzi shàng fàng zhe {py} gè píngguǒ."),
            ),
        };
    }

    if pos.contains("Động từ") {
        match idx % 3 {
            0 => (
                format!("{subject_zh}每天都会认真{hz}。"),
                format!("{subject_py} měitiān dōu huì rènzhēn {py}."),
            ),
            1 => (
                format!("在老师的帮助下，{subject_zh}学会了{hz}。"),
                format!("Zài lǎoshī de bāngzhù xià, {subject_py} xuéhuì le {py}."),
            ),
            _ => (
                format!("{subject_zh}现在准备去{hz}。"),
                format!("{subject_py} xiànzài zhǔnbèi qù {py}."),
            ),
        }
    } else if pos.contains("Tính từ") {
        match idx % 3 {
            0 => (
                format!("{subject_zh}觉得这里越来越{hz}了。"),
                format!("{subject_py} juéde zhèlǐ yuèláiyuè {py} le."),
            ),
            1 => (
                format!("今天的情况非常{hz}，大家都很开心。"),
                format!("Jīntiān de qíngkuàng fēicháng {py}, dàjiā dōu hěn kāixīn."),
            ),
            _ => (
                format!("这件事不但很重要，而且很{hz}。"),
                format!("Zhè jiàn shì búdàn hěn zhòngyào, érqiě hěn {py}."),
            ),
        }
    } else {
        match idx % 4 {
            0 => (
                format!("{subject_zh}对这个{hz}很感兴趣。"),
                format!("{subject_py} duì zhège {py} hěn gǎn xìngqù."),
            ),
            1 => (
                format!("老师今天给{subject_zh}介绍了{hz}。"),
                format!("Lǎoshī jīntiān gěi {subject_py} jièshào le {py}."),
            ),
            2 => (
                format!("为了做好准备，{subject_zh}提前了解了{hz}的情况。"),
                format!("Wèile zuòhǎo zhǔnbèi, {subject_py} tíqián liǎojiě le {py} de qíngkuàng."),
            ),
            _ => (
                format!("{subject_zh}经常和朋友聊起关于{hz}的事情。"),
                format!("{subject_py} jīngcháng hé péngyou liáoqǐ guānyú {py} de shìqing."),
            ),
        }
    }
}

fn mutate_sentence_tf(
    sentence: &str,
    sentence_py: &str,
    make_false: bool,
    idx: usize,
) -> (String, String, bool, String) {
    if !make_false {
        return (
            sentence.to_string(),
            sentence_py.to_string(),
            true,
            format!("Đúng với thông tin trong đoạn văn: {sentence}"),
        );
    }
    let rules: &[(&str, &str, &str, &str, &str)] = &[
        ("高铁", "飞机", "gāotiě", "fēijī", "Đoạn văn nhắc đến 高铁 (tàu cao tốc), không phải 飞机."),
        ("飞机", "高铁", "fēijī", "gāotiě", "Đoạn văn nhắc đến 飞机 (máy bay), không phải 高铁."),
        ("三天", "一天", "sān tiān", "yì tiān", "Thời gian trong đoạn văn là 三天, không phải 一天."),
        ("很容易", "很难", "hěn róngyì", "hěn nán", "Đoạn văn nêu 很容易, không phải 很难."),
        ("很难", "很容易", "hěn nán", "hěn róngyì", "Đoạn văn nêu 很难, không phải 很容易."),
        ("每天", "从来不", "měitiān", "cónglái bù", "Đoạn văn nêu 每天 (mỗi ngày), câu hỏi đổi thành 从来不."),
        ("非常", "不太", "fēicháng", "bú tài", "Đoạn văn nêu 非常 (rất), câu hỏi đổi thành 不太."),
        ("都会", "都不会", "dōu huì", "dōu bú huì", "Đoạn văn dùng khẳng định 都会, câu hỏi phủ định 都不会."),
        ("学会了", "还没学会", "xuéhuì le", "hái méi xuéhuì", "Đoạn văn nêu 学会了, câu hỏi đổi thành 还没学会."),
        ("很感兴趣", "不感兴趣", "hěn gǎn xìngqù", "bù gǎn xìngqù", "Đoạn văn nêu 很感兴趣, câu hỏi phủ định 不感兴趣."),
        ("很开心", "很不开心", "hěn kāixīn", "hěn bù kāixīn", "Đoạn văn nêu 很开心, câu hỏi đổi thành 很不开心."),
    ];

    for &(from, to, py_from, py_to, note) in rules {
        if sentence.contains(from) {
            return (
                sentence.replacen(from, to, 1),
                sentence_py.replacen(py_from, py_to, 1),
                false,
                note.to_string(),
            );
        }
    }

    let fallback_false = if idx % 2 == 0 {
        format!("他们从来没有提到过：{}", sentence)
    } else {
        sentence.replacen("。", "，其实不是这样。", 1)
    };
    let fallback_py = if idx % 2 == 0 {
        format!("Tāmen cónglái méiyǒu tídào guò: {}", sentence_py)
    } else {
        format!("{} (qíshí bú shì zhèyàng)", sentence_py)
    };
    (
        fallback_false,
        fallback_py,
        false,
        "Câu phát biểu đã bị đảo nghĩa so với đoạn văn gốc.".to_string(),
    )
}

struct MutatedGrammar {
    wrong_sentence: String,
    wrong_pinyin: String,
    explanation: String,
}

fn build_grammar_error_item(lvl: &str, idx: usize) -> MutatedGrammar {
    let basic_templates: &[(&str, &str, &str)] = &[
        ("今天天气很非常热。", "Jīntiān tiānqì hěn fēicháng rè.", "Lỗi HSK 1–2: không dùng hai phó từ mức độ '很' và '非常' liền nhau."),
        ("我们在学校学习了汉语在昨天。", "Wǒmen zài xuéxiào xuéxí le Hànyǔ zài zuótiān.", "Lỗi HSK 1–2: trạng ngữ thời gian/nơi chốn ('昨天', '在学校') đặt trước động từ."),
        ("他比我很高一点儿。", "Tā bǐ wǒ hěn gāo yìdiǎnr.", "Lỗi câu so sánh '比': không dùng '很' trước tính từ trong câu 'A 比 B + Tính từ'."),
        ("你喝茶或者喝咖啡吗？", "Nǐ hē chá huòzhě hē kāfēi ma?", "Lỗi câu hỏi lựa chọn: phải dùng '还是' thay vì '或者', và không thêm '吗'."),
        ("我吃过已经早饭了。", "Wǒ chī guo yǐjīng zǎofàn le.", "Lỗi vị trí phó từ '已经': phải đứng trước động từ ('已经吃过早饭了')."),
        ("请问现在几了点？", "Qǐngwèn xiànzài jǐ le diǎn?", "Lỗi cụm từ hỏi giờ: đúng phải là '几点了？'."),
        ("我昨天买了一书。", "Wǒ zuótiān mǎi le yì shū.", "Lỗi thiếu lượng từ: phải có lượng từ '本' ('一本书')."),
        ("他喜欢很打篮球。", "Tā xǐhuan hěn dǎ lánqiú.", "Lỗi vị trí phó từ '很': đặt trước động từ tâm lý ('很喜欢打篮球')."),
    ];

    let mid_templates: &[(&str, &str, &str)] = &[
        ("他越来越很忙了。", "Tā yuèláiyuè hěn máng le.", "Lỗi thừa phó từ: '越来越' không đi cùng '很'. Đúng: '他越来越忙了。'"),
        ("这件衣服极了漂亮。", "Zhè jiàn yīfu jíle piàoliang.", "Lỗi vị trí '极了': phải đặt sau tính từ ('漂亮极了')."),
        ("他睡觉了八个小时。", "Tā shuìjiào le bā gè xiǎoshí.", "Lỗi động từ ly hợp '睡觉': thời lượng đặt giữa ('睡了八个小时觉')."),
        ("我听懂不老师的话。", "Wǒ tīng dǒng bù lǎoshī de huà.", "Lỗi bổ ngữ khả năng: '不' đặt giữa động từ và kết quả ('听不懂')."),
        ("外面起下雨来了。", "Wàimiàn qǐ xiàyǔ lái le.", "Lỗi bổ ngữ xu hướng: tách động từ ly hợp thành '下起雨来了'."),
        ("他把去了学校。", "Tā bǎ qù le xuéxiào.", "Lỗi câu chữ '把': sau '把' bắt buộc có tân ngữ xác định."),
        ("为了我每天运动身体健康。", "Wèile wǒ měitiān yùndòng shēntǐ jiànkāng.", "Lỗi trật tự câu: đúng phải là '为了身体健康，我每天运动。'"),
        ("这个问题被解决了他。", "Zhège wèntí bèi jiějué le tā.", "Lỗi câu chữ '被': tác nhân '他' phải đứng ngay sau '被' ('被他解决了')."),
    ];

    let adv_templates: &[(&str, &str, &str)] = &[
        ("他之所以成功，因为从来不放弃。", "Tā zhīsuǒyǐ chénggōng, yīnwèi cónglái bù fàngqì.", "Lỗi cặp liên từ: '之所以' cần đi với '是因为' ở vế sau."),
        ("与其在家等消息，不如不亲自去问。", "Yǔqí zài jiā děng xiāoxi, bùrú bù qīnzì qù wèn.", "Lỗi logic '与其…不如…': vế sau '不如' nêu lựa chọn tốt hơn."),
        ("即便面临重重困难，她也不曾动摇过吗。", "Jíbiàn miànlín chóngchóng kùnnan, tā yě bùcéng dòngyáo guo ma.", "Lỗi ngữ khí: '即便…也…' là câu trần thuật, không thêm '吗'."),
        ("科技进步固然带来了便利，所以使人过度依赖。", "Kējì jìnbù gùrán dàilái le biànlì, suǒyǐ shǐ rén guòdù yīlài.", "Lỗi liên từ chuyển ngoặt: '固然' đi với '但也/但是', không dùng '所以'."),
        ("随着经济的发展，使人们的生活越来越好。", "Suízhe jīngjì de fāzhǎn, shǐ rénmen de shēnghuó yuèláiyuè hǎo.", "Lỗi thiếu chủ ngữ: dùng cả '随着…' và '使…' làm mất chủ ngữ chính."),
        ("保护环境是我们刻不容缓的很重要。", "Bǎohù huánjìng shì wǒmen kèbùrónghuǎn de hěn zhòngyào.", "Lỗi cấu trúc thành ngữ '刻不容缓': dùng làm vị ngữ trực tiếp."),
        ("这种现象引起了社会各界的广泛被关注。", "Zhè zhǒng xiànxiàng yǐnqǐ le shèhuì gèjiè de guǎngfàn bèi guānzhù.", "Lỗi thừa '被': '引起……关注' đã mang nghĩa thu hút sự chú ý."),
        ("我看清楚不黑板上的字。", "Wǒ kàn qīngchu bù hēibǎn shàng de zì.", "Lỗi bổ ngữ khả năng: phải nói '看不清楚' thay vì '看清楚不'."),
    ];

    let pool = match lvl {
        "1" | "2" => basic_templates,
        "3" | "4" => mid_templates,
        _ => adv_templates,
    };
    let (wrong, py, exp) = pool[idx % pool.len()];
    MutatedGrammar {
        wrong_sentence: wrong.to_string(),
        wrong_pinyin: py.to_string(),
        explanation: exp.to_string(),
    }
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
    let pool = fetch_word_pool(conn, lvl, 80)?;
    if pool.is_empty() {
        return Err(format!("Kho từ HSK {lvl} đang trống."));
    }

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
            tx.execute("DELETE FROM exam_passages WHERE hsk_level = ?1", params![lvl])
                .map_err(|e| format!("Clear old passages error: {e}"))?;

            // Ưu tiên từ ghép (>= 2 chữ) hoặc từ có ví dụ để câu đọc tự nhiên
            let content_pool: Vec<&WordWithSrs> = pool
                .iter()
                .filter(|w| w.hanzi.chars().count() >= 2 || !w.example_zh.is_empty())
                .collect();
            let active_pool: Vec<&WordWithSrs> = if content_pool.len() >= 15 {
                content_pool
            } else {
                pool.iter().collect()
            };

            let actors = [("小李", "Xiǎo Lǐ"), ("小王", "Xiǎo Wáng"), ("小张", "Xiǎo Zhāng"), ("小陈", "Xiǎo Chén")];
            for p_idx in 0..2 {
                let (actor, actor_py) = actors[(Utc::now().timestamp() as usize + p_idx) % actors.len()];
                let slice_start = p_idx * 5;
                let mut sent_list = Vec::new();
                let mut py_list = Vec::new();
                for i in 0..5 {
                    let w = active_pool[(slice_start + i) % active_pool.len()];
                    let (zh, py) = ensure_sentence_with_pinyin(w, i + p_idx * 5, actor, actor_py);
                    sent_list.push(zh);
                    py_list.push(py);
                }

                let content_zh = sent_list.join("");
                let content_pinyin = py_list.join(" ");
                let title = format!("阅读{}：{}的日常 (HSK {})", p_idx + 1, actor, lvl);

                tx.execute(
                    "INSERT INTO exam_passages (hsk_level, title, content_zh, content_pinyin, content_vi)
                     VALUES (?1, ?2, ?3, ?4, '')",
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
                    let (q_text, q_py, is_true, exp) = mutate_sentence_tf(s, s_py, make_false, q_i);
                    let correct = if is_true { "Đúng (对)" } else { "Sai (错)" };
                    let opts = vec!["Đúng (对)".to_string(), "Sai (错)".to_string()];
                    let opts_json = serde_json::to_string(&opts).unwrap();
                    let order_idx = (41 + p_idx * 5 + q_i) as i32;

                    tx.execute(
                        "INSERT INTO exam_questions (
                            hsk_level, test_number, part_code, order_index, passage_id,
                            prompt_zh, prompt_pinyin, prompt_vi, options_json, correct_answer, explanation_vi
                         ) VALUES (?1, 1, 'reading_tf', ?2, ?3, ?4, ?5, '', ?6, ?7, ?8)",
                        params![lvl, order_idx, pid, q_text, q_py, opts_json, correct, exp],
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
                        prompt_zh: q_text,
                        prompt_pinyin: q_py,
                        prompt_vi: String::new(),
                        options: opts,
                        options_pinyin: Vec::new(),
                        required_keywords: Vec::new(),
                        sample_answer_zh: String::new(),
                        explanation_vi: exp,
                    });
                }
            }

            // 10 câu grammar_error
            for i in 0..10 {
                let mut valid_3 = Vec::new();
                for j in 0..3 {
                    let w = active_pool[(10 + i * 3 + j) % active_pool.len()];
                    valid_3.push(ensure_sentence_with_pinyin(w, i + j, "我", "Wǒ"));
                }
                let mutated = build_grammar_error_item(lvl, i);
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
                        prompt_zh, prompt_pinyin, prompt_vi, options_json, options_pinyin_json, correct_answer, explanation_vi
                     ) VALUES (?1, 1, 'grammar_error', ?2, '选出语法错误的句子：', '', 'Chọn câu sai ngữ pháp:', ?3, ?4, ?5, ?6)",
                    params![lvl, order_idx, opts_json, opts_py_json, correct_opt, mutated.explanation],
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
                    explanation_vi: mutated.explanation,
                });
            }
        }
        2 => {
            tx.execute("DELETE FROM exam_word_banks WHERE hsk_level = ?1", params![lvl])
                .map_err(|e| format!("Clear old word bank error: {e}"))?;

            let mut chosen_words = Vec::new();
            for w in &pool {
                if !chosen_words.iter().any(|x: &WordWithSrs| x.hanzi == w.hanzi) {
                    chosen_words.push(w.clone());
                }
                if chosen_words.len() == 10 {
                    break;
                }
            }
            let mut bank_pairs: Vec<(String, String)> = chosen_words
                .iter()
                .map(|w| (w.hanzi.clone(), w.pinyin.clone()))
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

            for (i, w) in chosen_words.iter().enumerate() {
                let (full_s, full_py) = ensure_sentence_with_pinyin(w, i, "我", "Wǒ");
                let blank_s = full_s.replacen(&w.hanzi, "______", 1);
                // Chỗ trống ______ không hiện Pinyin gợi ý để tránh lộ đáp án
                let blank_py = mask_pinyin_term(&full_py, &w.pinyin);
                let exp = format!("{} ({}) — {}", w.hanzi, w.pinyin, w.meaning_vi);
                let order_idx = (11 + i) as i32;

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index, word_bank_id,
                        prompt_zh, prompt_pinyin, prompt_vi, correct_answer, explanation_vi
                     ) VALUES (?1, 2, 'fill_blank', ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![lvl, order_idx, wb_id, blank_s, blank_py, w.meaning_vi, w.hanzi, exp],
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
                    prompt_vi: w.meaning_vi.clone(),
                    options: Vec::new(),
                    options_pinyin: Vec::new(),
                    required_keywords: Vec::new(),
                    sample_answer_zh: String::new(),
                    explanation_vi: exp,
                });
            }

            // 10 câu sentence_order
            for i in 0..10 {
                let w = &pool[(10 + i) % pool.len()];
                let (full_s, full_py) = ensure_sentence_with_pinyin(w, i + 7, "我", "Wǒ");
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

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index,
                        prompt_zh, prompt_pinyin, prompt_vi, options_json, correct_answer, explanation_vi
                     ) VALUES (?1, 2, 'sentence_order', ?2, 'Sắp xếp thành câu hoàn chỉnh:', ?3, ?4, ?5, ?6, ?7)",
                    params![lvl, order_idx, full_py, w.meaning_vi, opts_json, correct_seq, full_s],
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
                    prompt_pinyin: full_py,
                    prompt_vi: w.meaning_vi.clone(),
                    options: opts,
                    options_pinyin: Vec::new(),
                    required_keywords: Vec::new(),
                    sample_answer_zh: String::new(),
                    explanation_vi: full_s,
                });
            }
        }
        3 => {
            let structures: &[(&str, &str, &str)] = match lvl {
                "1" | "2" => &[
                    ("很", "hěn", "Dùng '很 + Tính từ' (VD: 今天很忙)."),
                    ("在", "zài", "Dùng '在 + Nơi chốn + Động từ' (VD: 在学校学习)."),
                    ("比", "bǐ", "Câu so sánh 'A 比 B + Tính từ'."),
                    ("因为……所以……", "yīnwèi……suǒyǐ……", "Câu nhân quả '因为……所以……'."),
                    ("已经……了", "yǐjīng……le", "Biểu thị hành động đã hoàn thành '已经……了'."),
                ],
                "3" | "4" => &[
                    ("越来越", "yuèláiyuè", "Dùng '越来越' để diễn tả mức độ tăng dần."),
                    ("不但……而且……", "búdàn……érqiě……", "Câu phức tăng tiến: 不但……而且……"),
                    ("把……", "bǎ……", "Câu chữ 把: Chủ ngữ + 把 + Tân ngữ + Động từ + Thành phần khác."),
                    ("虽然……但是……", "suīrán……dànshì……", "Câu chuyển ngoặt: 虽然……但是……"),
                    ("不管……都……", "bùguǎn……dōu……", "Câu điều kiện không giới hạn: 不管……都……"),
                ],
                _ => &[
                    ("之所以……是因为……", "zhīsuǒyǐ……shì yīnwèi……", "Giải thích nguyên nhân trang trọng: 之所以……是因为……"),
                    ("与其……不如……", "yǔqí……bùrú……", "So sánh lựa chọn: 与其……不如……"),
                    ("即便……也……", "jíbiàn……yě……", "Nhượng bộ giả thiết: 即便……也……"),
                    ("固然……但也……", "gùrán……dàn yě……", "Thừa nhận một mặt rồi chuyển ý: 固然……但也……"),
                    ("随着……", "suízhe……", "Cùng với sự biến đổi của...: 随着……"),
                ],
            };

            for i in 0..10 {
                let w = &pool[i % pool.len()];
                let (st_label, st_py, st_note) = structures[i % structures.len()];
                let st_kw = st_label.split('…').next().unwrap_or(st_label).trim();
                let req_kws = if st_label.contains("不但") {
                    vec![w.hanzi.clone(), "不但".to_string(), "而且".to_string()]
                } else if st_label.contains("因为") {
                    vec![w.hanzi.clone(), "因为".to_string(), "所以".to_string()]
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
                let (sample, _) = ensure_sentence_with_pinyin(w, i, "我", "Wǒ");
                let req_json = serde_json::to_string(&req_kws).unwrap();
                let order_idx = (21 + i) as i32;

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index, image_path,
                        prompt_zh, prompt_pinyin, prompt_vi, required_keywords_json, sample_answer_zh, explanation_vi
                     ) VALUES (?1, 3, 'picture_sentence', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![lvl, order_idx, scene, prompt_zh, prompt_py, prompt_vi, req_json, sample, st_note],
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
                    sample_answer_zh: sample,
                    explanation_vi: st_note.to_string(),
                });
            }

            for i in 0..10 {
                let w = &pool[(10 + i) % pool.len()];
                let (q_zh, q_py, q_vi, req_kws, sample_zh) = match i % 5 {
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
                    _ => (
                        format!("为了更好地掌握“{}”，你有什么好习惯？", w.hanzi),
                        format!("Wèile gènghǎo de zhǎngwò “{}”, nǐ yǒu shénme hǎo xíguàn?", w.pinyin),
                        format!("Để nắm vững '{}' ({}) hơn, bạn có thói quen tốt nào?", w.hanzi, w.meaning_vi),
                        vec![w.hanzi.clone()],
                        format!("为了更好地掌握{}，我每天都会认真练习和复习。", w.hanzi),
                    ),
                };

                let req_json = serde_json::to_string(&req_kws).unwrap();
                let exp_vi = format!("Câu trả lời cần nhắc tới '{}' và viết thành câu hoàn chỉnh.", w.hanzi);
                let order_idx = (1 + i) as i32;

                tx.execute(
                    "INSERT INTO exam_questions (
                        hsk_level, test_number, part_code, order_index,
                        prompt_zh, prompt_pinyin, prompt_vi, required_keywords_json, sample_answer_zh, explanation_vi
                     ) VALUES (?1, 3, 'open_qa', ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![lvl, order_idx, q_zh, q_py, q_vi, req_json, sample_zh, exp_vi],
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
                    sample_answer_zh: sample_zh,
                    explanation_vi: exp_vi,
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

                // Check word bank on test 2
                if test_num == 2 {
                    let wb = payload.word_bank.as_ref().expect("Test 2 must have word_bank");
                    assert_eq!(wb.words.len(), 10, "Word bank must have 10 words");
                    assert_eq!(wb.words_pinyin.len(), 10, "Word bank pinyin must have 10 items");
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
