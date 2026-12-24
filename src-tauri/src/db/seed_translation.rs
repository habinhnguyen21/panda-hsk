use rusqlite::{params, Connection};

struct SeedTranslation {
    hsk_level: &'static str,
    target_keyword: &'static str,
    sentence_zh: &'static str,
    sentence_pinyin: &'static str,
    sentence_vi: &'static str,
    grammar_point: &'static str,
}

const SEED_TRANSLATIONS: &[SeedTranslation] = &[
    // HSK 1
    SeedTranslation {
        hsk_level: "1",
        target_keyword: "很",
        sentence_zh: "我今天很忙。",
        sentence_pinyin: "Wǒ jīntiān hěn máng.",
        sentence_vi: "Hôm nay tôi rất bận.",
        grammar_point: "很 + tính từ",
    },
    SeedTranslation {
        hsk_level: "1",
        target_keyword: "什么",
        sentence_zh: "你想喝什么？",
        sentence_pinyin: "Nǐ xiǎng hē shénme?",
        sentence_vi: "Bạn muốn uống gì?",
        grammar_point: "什么 giữ vị trí của tân ngữ",
    },
    SeedTranslation {
        hsk_level: "1",
        target_keyword: "在",
        sentence_zh: "我们在学校学习汉语。",
        sentence_pinyin: "Wǒmen zài xuéxiào xuéxí Hànyǔ.",
        sentence_vi: "Chúng tôi học tiếng Trung ở trường.",
        grammar_point: "在 + nơi chốn đứng trước động từ",
    },
    // HSK 2
    SeedTranslation {
        hsk_level: "2",
        target_keyword: "因为",
        sentence_zh: "因为下雨，所以我没去商店。",
        sentence_pinyin: "Yīnwèi xiàyǔ, suǒyǐ wǒ méi qù shāngdiàn.",
        sentence_vi: "Vì trời mưa nên tôi không đi cửa hàng.",
        grammar_point: "因为…所以…",
    },
    SeedTranslation {
        hsk_level: "2",
        target_keyword: "比",
        sentence_zh: "他比我高一点儿。",
        sentence_pinyin: "Tā bǐ wǒ gāo yìdiǎnr.",
        sentence_vi: "Anh ấy cao hơn tôi một chút.",
        grammar_point: "A 比 B + tính từ",
    },
    SeedTranslation {
        hsk_level: "2",
        target_keyword: "已经",
        sentence_zh: "我已经吃过早饭了。",
        sentence_pinyin: "Wǒ yǐjīng chī guo zǎofàn le.",
        sentence_vi: "Tôi ăn sáng rồi.",
        grammar_point: "已经…过…了",
    },
    // HSK 3
    SeedTranslation {
        hsk_level: "3",
        target_keyword: "把",
        sentence_zh: "请把门关上。",
        sentence_pinyin: "Qǐng bǎ mén guānshang.",
        sentence_vi: "Vui lòng đóng cửa lại.",
        grammar_point: "Câu chữ 把",
    },
    SeedTranslation {
        hsk_level: "3",
        target_keyword: "虽然",
        sentence_zh: "虽然工作很累，但是他很开心。",
        sentence_pinyin: "Suīrán gōngzuò hěn lèi, dànshì tā hěn kāixīn.",
        sentence_vi: "Tuy công việc rất mệt nhưng anh ấy rất vui.",
        grammar_point: "虽然…但是…",
    },
    SeedTranslation {
        hsk_level: "3",
        target_keyword: "越",
        sentence_zh: "汉语越学越有意思。",
        sentence_pinyin: "Hànyǔ yuè xué yuè yǒu yìsi.",
        sentence_vi: "Tiếng Trung càng học càng thú vị.",
        grammar_point: "越…越…",
    },
    // HSK 4
    SeedTranslation {
        hsk_level: "4",
        target_keyword: "不管",
        sentence_zh: "不管天气怎么样，我们都要出发。",
        sentence_pinyin: "Bùguǎn tiānqì zěnmeyàng, wǒmen dōu yào chūfā.",
        sentence_vi: "Bất kể thời tiết thế nào, chúng ta đều phải xuất phát.",
        grammar_point: "不管…都…",
    },
    SeedTranslation {
        hsk_level: "4",
        target_keyword: "被",
        sentence_zh: "这个问题被他解决了。",
        sentence_pinyin: "Zhège wèntí bèi tā jiějué le.",
        sentence_vi: "Vấn đề này đã được anh ấy giải quyết.",
        grammar_point: "被 dịch là \"được\" khi kết quả tốt",
    },
    SeedTranslation {
        hsk_level: "4",
        target_keyword: "随着",
        sentence_zh: "随着经济的发展，人们的生活越来越好。",
        sentence_pinyin: "Suízhe jīngjì de fāzhǎn, rénmen de shēnghuó yuèláiyuè hǎo.",
        sentence_vi: "Cùng với sự phát triển kinh tế, đời sống người dân ngày càng tốt hơn.",
        grammar_point: "随着",
    },
    // HSK 5
    SeedTranslation {
        hsk_level: "5",
        target_keyword: "与其",
        sentence_zh: "与其在家等消息，不如亲自去问问。",
        sentence_pinyin: "Yǔqí zài jiā děng xiāoxi, bùrú qīnzì qù wènwen.",
        sentence_vi: "Thay vì ở nhà đợi tin, chi bằng tự mình đi hỏi.",
        grammar_point: "与其…不如…",
    },
    SeedTranslation {
        hsk_level: "5",
        target_keyword: "之所以",
        sentence_zh: "他之所以成功，是因为从来不轻易放弃。",
        sentence_pinyin: "Tā zhīsuǒyǐ chénggōng, shì yīnwèi cónglái bù qīngyì fàngqì.",
        sentence_vi: "Sở dĩ anh ấy thành công là vì không bao giờ dễ dàng bỏ cuộc.",
        grammar_point: "之所以…是因为…",
    },
    SeedTranslation {
        hsk_level: "5",
        target_keyword: "方面",
        sentence_zh: "这家公司在环保方面投入了大量资金。",
        sentence_pinyin: "Zhè jiā gōngsī zài huánbǎo fāngmiàn tóurù le dàliàng zījīn.",
        sentence_vi: "Công ty này đã đầu tư một khoản vốn lớn vào bảo vệ môi trường.",
        grammar_point: "在…方面",
    },
    // HSK 6
    SeedTranslation {
        hsk_level: "6",
        target_keyword: "即便",
        sentence_zh: "即便面临重重困难，她也不曾动摇过。",
        sentence_pinyin: "Jíbiàn miànlín chóngchóng kùnnan, tā yě bùcéng dòngyáo guo.",
        sentence_vi: "Dù đối mặt với muôn vàn khó khăn, cô ấy cũng chưa từng dao động.",
        grammar_point: "即便…也…",
    },
    SeedTranslation {
        hsk_level: "6",
        target_keyword: "刻不容缓",
        sentence_zh: "保护环境刻不容缓。",
        sentence_pinyin: "Bǎohù huánjìng kèbùrónghuǎn.",
        sentence_vi: "Bảo vệ môi trường là việc cấp bách, không thể chậm trễ.",
        grammar_point: "刻不容缓",
    },
    SeedTranslation {
        hsk_level: "6",
        target_keyword: "关注",
        sentence_zh: "这种现象引起了社会各界的广泛关注。",
        sentence_pinyin: "Zhè zhǒng xiànxiàng yǐnqǐ le shèhuì gèjiè de guǎngfàn guānzhù.",
        sentence_vi: "Hiện tượng này đã thu hút sự quan tâm rộng rãi của mọi tầng lớp xã hội.",
        grammar_point: "引起…关注",
    },
    // HSK 7-9
    SeedTranslation {
        hsk_level: "7-9",
        target_keyword: "固然",
        sentence_zh: "科技进步固然带来了便利，但也使人们对它过度依赖。",
        sentence_pinyin: "Kējì jìnbù gùrán dàilái le biànlì, dàn yě shǐ rénmen duì tā guòdù yīlài.",
        sentence_vi: "Tiến bộ công nghệ tuy mang lại tiện lợi, nhưng cũng khiến con người quá phụ thuộc vào nó.",
        grammar_point: "固然…但也…",
    },
    SeedTranslation {
        hsk_level: "7-9",
        target_keyword: "预则立",
        sentence_zh: "凡事预则立，不预则废。",
        sentence_pinyin: "Fánshì yù zé lì, bú yù zé fèi.",
        sentence_vi: "Việc gì có chuẩn bị trước thì thành, không chuẩn bị thì hỏng.",
        grammar_point: "Câu văn cổ",
    },
    SeedTranslation {
        hsk_level: "7-9",
        target_keyword: "尚有待",
        sentence_zh: "这项政策能否取得预期效果，尚有待时间检验。",
        sentence_pinyin: "Zhè xiàng zhèngcè néngfǒu qǔdé yùqī xiàoguǒ, shàng yǒudài shíjiān jiǎnyàn.",
        sentence_vi: "Chính sách này có đạt hiệu quả như mong đợi hay không còn phải chờ thời gian kiểm chứng.",
        grammar_point: "尚有待",
    },
];

pub fn seed_translation_exercises(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM translation_exercises", [], |r| r.get(0))
        .unwrap_or(0);

    if count < SEED_TRANSLATIONS.len() as i64 {
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| format!("Failed to start translation seed tx: {e}"))?;
        tx.execute("DELETE FROM translation_exercises", [])
            .map_err(|e| format!("Failed to clear translation_exercises: {e}"))?;

        for item in SEED_TRANSLATIONS {
            tx.execute(
                "INSERT INTO translation_exercises (
                    hsk_level, target_keyword, sentence_zh, sentence_pinyin, sentence_vi, grammar_point
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    item.hsk_level,
                    item.target_keyword,
                    item.sentence_zh,
                    item.sentence_pinyin,
                    item.sentence_vi,
                    item.grammar_point,
                ],
            )
            .map_err(|e| format!("Failed to insert translation exercise: {e}"))?;
        }
        tx.commit()
            .map_err(|e| format!("Failed to commit translation seed: {e}"))?;
    }

    Ok(())
}
