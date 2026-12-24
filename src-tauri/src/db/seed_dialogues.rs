use rusqlite::{params, Connection};
use serde_json::json;

pub fn seed_dialogues_if_empty(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM dialogues", [], |r| r.get(0))
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }

    let dialogues = vec![
        (
            "1",
            "在咖啡店点饮料",
            "Gọi đồ uống ở quán cà phê",
            "Quán ăn",
            json!([
                {
                    "speaker": "Nhân viên",
                    "zh": "你好！请问你想喝点儿什么？",
                    "pinyin": "Nǐ hǎo! Qǐngwèn nǐ xiǎng hē diǎnr shénme?",
                    "vi": "Xin chào! Xin hỏi bạn muốn uống gì ạ?",
                    "tokens": ["你好", "！", "请问", "你", "想", "喝", "点儿", "什么", "？"]
                },
                {
                    "speaker": "Tiểu Minh",
                    "zh": "你好，我想要一杯热茶。",
                    "pinyin": "Nǐ hǎo, wǒ xiǎng yào yì bēi rè chá.",
                    "vi": "Chào bạn, tôi muốn một ly trà nóng.",
                    "tokens": ["你好", "，", "我", "想", "要", "一", "杯", "热", "茶", "。"]
                },
                {
                    "speaker": "Nhân viên",
                    "zh": "好的。你还要吃别的东西吗？",
                    "pinyin": "Hǎo de. Nǐ hái yào chī bié de dōngxi ma?",
                    "vi": "Vâng ạ. Bạn có muốn ăn thêm đồ gì khác không?",
                    "tokens": ["好的", "。", "你", "还", "要", "吃", "别的", "东西", "吗", "？"]
                },
                {
                    "speaker": "Tiểu Minh",
                    "zh": "给我两块小面包吧。",
                    "pinyin": "Gěi wǒ liǎng kuài xiǎo miànbāo ba.",
                    "vi": "Cho tôi hai cái bánh mì nhỏ nhé.",
                    "tokens": ["给", "我", "两", "块", "小", "面包", "吧", "。"]
                },
                {
                    "speaker": "Nhân viên",
                    "zh": "一共二十五块钱，谢谢！",
                    "pinyin": "Yígòng èrshíwǔ kuài qián, xièxie!",
                    "vi": "Tổng cộng 25 tệ, cảm ơn bạn!",
                    "tokens": ["一共", "二十五", "块", "钱", "，", "谢谢", "！"]
                },
                {
                    "speaker": "Tiểu Minh",
                    "zh": "不客气，我在这里喝。",
                    "pinyin": "Bú kèqi, wǒ zài zhèlǐ hē.",
                    "vi": "Không có gì, tôi uống tại đây luôn.",
                    "tokens": ["不客气", "，", "我", "在", "这里", "喝", "。"]
                }
            ]),
        ),
        (
            "1",
            "去商店买水果",
            "Đi cửa hàng mua trái cây",
            "Mua sắm",
            json!([
                {
                    "speaker": "Tiểu Lan",
                    "zh": "老板，这些苹果多少钱一斤？",
                    "pinyin": "Lǎobǎn, zhèxiē píngguǒ duōshao qián yì jīn?",
                    "vi": "Ông chủ ơi, táo này bao nhiêu tiền một cân vậy?",
                    "tokens": ["老板", "，", "这些", "苹果", "多少", "钱", "一", "斤", "？"]
                },
                {
                    "speaker": "Chủ quán",
                    "zh": "这种苹果很甜，八块钱一斤。",
                    "pinyin": "Zhè zhǒng píngguǒ hěn tián, bā kuài qián yì jīn.",
                    "vi": "Loại táo này ngọt lắm, 8 tệ một cân.",
                    "tokens": ["这种", "苹果", "很", "甜", "，", "八", "块", "钱", "一", "斤", "。"]
                },
                {
                    "speaker": "Tiểu Lan",
                    "zh": "我买三个苹果和一个西瓜。",
                    "pinyin": "Wǒ mǎi sān gè píngguǒ hé yí gè xīguā.",
                    "vi": "Tôi mua ba quả táo và một quả dưa hấu.",
                    "tokens": ["我", "买", "三", "个", "苹果", "和", "一", "个", "西瓜", "。"]
                },
                {
                    "speaker": "Chủ quán",
                    "zh": "好的，西瓜今天也很新鲜。",
                    "pinyin": "Hǎo de, xīguā jīntiān yě hěn xīnxiān.",
                    "vi": "Được rồi, dưa hấu hôm nay cũng rất tươi.",
                    "tokens": ["好的", "，", "西瓜", "今天", "也", "很", "新鲜", "。"]
                },
                {
                    "speaker": "Tiểu Lan",
                    "zh": "请问可以用手机支付吗？",
                    "pinyin": "Qǐngwèn kěyǐ yòng shǒujī zhīfù ma?",
                    "vi": "Xin hỏi có thể thanh toán bằng điện thoại không ạ?",
                    "tokens": ["请问", "可以", "用", "手机", "支付", "吗", "？"]
                },
                {
                    "speaker": "Chủ quán",
                    "zh": "可以，请扫这边的二维码。",
                    "pinyin": "Kěyǐ, qǐng sǎo zhèbiān de èrwéimǎ.",
                    "vi": "Được chứ, mời bạn quét mã QR bên này nhé.",
                    "tokens": ["可以", "，", "请", "扫", "这边", "的", "二维码", "。"]
                }
            ]),
        ),
        (
            "2",
            "问路去地铁站",
            "Hỏi đường đến ga tàu điện ngầm",
            "Du lịch",
            json!([
                {
                    "speaker": "Tiểu Hoa",
                    "zh": "不好意思，请问地铁站怎么走？",
                    "pinyin": "Bù hǎoyìsi, qǐngwèn dìtiězhàn zěnme zǒu?",
                    "vi": "Ngại quá, xin hỏi ga tàu điện ngầm đi đường nào ạ?",
                    "tokens": ["不好意思", "，", "请问", "地铁站", "怎么", "走", "？"]
                },
                {
                    "speaker": "Người qua đường",
                    "zh": "你往前走五分钟，然后往右拐。",
                    "pinyin": "Nǐ wǎng qián zǒu wǔ fēnzhōng, ránhòu wǎng yòu guǎi.",
                    "vi": "Bạn đi thẳng 5 phút rồi rẽ phải nhé.",
                    "tokens": ["你", "往", "前", "走", "五", "分钟", "，", "然后", "往", "右", "拐", "。"]
                },
                {
                    "speaker": "Tiểu Hoa",
                    "zh": "离这里远吗？需要坐公交车吗？",
                    "pinyin": "Lí zhèlǐ yuǎn ma? Xūyào zuò gōngjiāochē ma?",
                    "vi": "Có xa đây không ạ? Có cần đi xe buýt không?",
                    "tokens": ["离", "这里", "远", "吗", "？", "需要", "坐", "公交车", "吗", "？"]
                },
                {
                    "speaker": "Người qua đường",
                    "zh": "不远，走过去比坐车还快。",
                    "pinyin": "Bù yuǎn, zǒu guòqù bǐ zuò chē hái kuài.",
                    "vi": "Không xa đâu, đi bộ qua còn nhanh hơn đi xe.",
                    "tokens": ["不", "远", "，", "走", "过去", "比", "坐", "车", "还", "快", "。"]
                },
                {
                    "speaker": "Tiểu Hoa",
                    "zh": "太好了，非常感谢您的帮助！",
                    "pinyin": "Tài hǎo le, fēicháng gǎnxiè nín de bāngzhù!",
                    "vi": "Hay quá, cảm ơn sự giúp đỡ của bác rất nhiều!",
                    "tokens": ["太好了", "，", "非常", "感谢", "您", "的", "帮助", "！"]
                },
                {
                    "speaker": "Người qua đường",
                    "zh": "别客气，路上注意安全。",
                    "pinyin": "Bié kèqi, lùshang zhùyì ānquán.",
                    "vi": "Đừng khách sáo, đi đường cẩn thận nhé.",
                    "tokens": ["别客气", "，", "路上", "注意", "安全", "。"]
                }
            ]),
        ),
        (
            "2",
            "周末的打算",
            "Kế hoạch cuối tuần",
            "Đời sống",
            json!([
                {
                    "speaker": "A Cường",
                    "zh": "这个周末你有什么打算？",
                    "pinyin": "Zhège zhōumò nǐ yǒu shénme dǎsuàn?",
                    "vi": "Cuối tuần này cậu có dự định gì chưa?",
                    "tokens": ["这个", "周末", "你", "有", "什么", "打算", "？"]
                },
                {
                    "speaker": "Tiểu Mỹ",
                    "zh": "如果天气好，我想去公园跑步。",
                    "pinyin": "Rúguǒ tiānqì hǎo, wǒ xiǎng qù gōngyuán pǎobù.",
                    "vi": "Nếu thời tiết đẹp, mình muốn đi công viên chạy bộ.",
                    "tokens": ["如果", "天气", "好", "，", "我", "想", "去", "公园", "跑步", "。"]
                },
                {
                    "speaker": "A Cường",
                    "zh": "我听说星期六可能会下雨。",
                    "pinyin": "Wǒ tīngshuō xīngqīliù kěnéng huì xià yǔ.",
                    "vi": "Mình nghe nói thứ Bảy có thể sẽ mưa đấy.",
                    "tokens": ["我", "听说", "星期六", "可能", "会", "下", "雨", "。"]
                },
                {
                    "speaker": "Tiểu Mỹ",
                    "zh": "那我们去图书馆看书或者看电影吧。",
                    "pinyin": "Nà wǒmen qù túshūguǎn kàn shū huòzhě kàn diànyǐng ba.",
                    "vi": "Vậy tụi mình đi thư viện đọc sách hoặc đi xem phim nhé.",
                    "tokens": ["那", "我们", "去", "图书馆", "看书", "或者", "看", "电影", "吧", "。"]
                },
                {
                    "speaker": "A Cường",
                    "zh": "好主意！我也很久没看电影了。",
                    "pinyin": "Hǎo zhǔyi! Wǒ yě hěn jiǔ méi kàn diànyǐng le.",
                    "vi": "Ý hay đấy! Mình cũng lâu rồi chưa đi xem phim.",
                    "tokens": ["好", "主意", "！", "我", "也", "很", "久", "没", "看", "电影", "了", "。"]
                },
                {
                    "speaker": "Tiểu Mỹ",
                    "zh": "那就星期六下午两点在门口见面。",
                    "pinyin": "Nà jiù xīngqīliù xiàwǔ liǎng diǎn zài ménkǒu jiànmiàn.",
                    "vi": "Vậy hẹn 2 giờ chiều thứ Bảy gặp nhau ở cổng nhé.",
                    "tokens": ["那", "就", "星期六", "下午", "两", "点", "在", "门口", "见面", "。"]
                }
            ]),
        ),
        (
            "3",
            "在医院看病",
            "Đi khám bệnh ở bệnh viện",
            "Đời sống",
            json!([
                {
                    "speaker": "Bác sĩ",
                    "zh": "你哪里不舒服？什么时候开始的？",
                    "pinyin": "Nǐ nǎlǐ bù shūfu? Shénme shíhou kāishǐ de?",
                    "vi": "Bạn thấy khó chịu ở đâu? Bắt đầu từ khi nào?",
                    "tokens": ["你", "哪里", "不", "舒服", "？", "什么", "时候", "开始", "的", "？"]
                },
                {
                    "speaker": "Tiểu Lý",
                    "zh": "我从昨天晚上开始头疼，还有点儿发烧。",
                    "pinyin": "Wǒ cóng zuótiān wǎnshang kāishǐ tóuténg, hái yǒudiǎnr fāshāo.",
                    "vi": "Em bắt đầu đau đầu từ tối qua, còn hơi sốt nữa.",
                    "tokens": ["我", "从", "昨天", "晚上", "开始", "头疼", "，", "还", "有点儿", "发烧", "。"]
                },
                {
                    "speaker": "Bác sĩ",
                    "zh": "你先量一下体温，让我看看你的嗓子。",
                    "pinyin": "Nǐ xiān liáng yíxià tǐwēn, ràng wǒ kànkan nǐ de sǎngzi.",
                    "vi": "Bạn đo nhiệt độ trước đi, để tôi xem họng cho bạn.",
                    "tokens": ["你", "先", "量", "一下", "体温", "，", "让", "我", "看看", "你", "的", "嗓子", "。"]
                },
                {
                    "speaker": "Tiểu Lý",
                    "zh": "严重吗？需要打针吗？",
                    "pinyin": "Yánzhòng ma? Xūyào dǎzhēn ma?",
                    "vi": "Có nặng không ạ? Có cần tiêm không bác sĩ?",
                    "tokens": ["严重", "吗", "？", "需要", "打针", "吗", "？"]
                },
                {
                    "speaker": "Bác sĩ",
                    "zh": "只是普通感冒，不用打针，按时吃药就行。",
                    "pinyin": "Zhǐshì pǔtōng gǎnmào, búyòng dǎzhēn, ànshí chī yào jiù xíng.",
                    "vi": "Chỉ là cảm cúm thông thường thôi, không cần tiêm, uống thuốc đúng giờ là được.",
                    "tokens": ["只是", "普通", "感冒", "，", "不用", "打针", "，", "按时", "吃", "药", "就", "行", "。"]
                },
                {
                    "speaker": "Tiểu Lý",
                    "zh": "明白了，我回去会多喝热水、多休息。",
                    "pinyin": "Míngbai le, wǒ huíqù huì duō hē rè shuǐ, duō xiūxi.",
                    "vi": "Em hiểu rồi, về nhà em sẽ uống nhiều nước ấm và nghỉ ngơi nhiều.",
                    "tokens": ["明白", "了", "，", "我", "回去", "会", "多", "喝", "热", "水", "、", "多", "休息", "。"]
                }
            ]),
        ),
        (
            "3",
            "网购衣服换尺码",
            "Đổi size quần áo mua online",
            "Mua sắm",
            json!([
                {
                    "speaker": "Tiểu Vân",
                    "zh": "你好，我前天买的衬衫今天收到了。",
                    "pinyin": "Nǐ hǎo, wǒ qiántiān mǎi de chènshān jīntiān shōudào le.",
                    "vi": "Chào shop, chiếc áo sơ mi mình đặt hôm kia hôm nay nhận được rồi.",
                    "tokens": ["你好", "，", "我", "前天", "买", "的", "衬衫", "今天", "收到", "了", "。"]
                },
                {
                    "speaker": "CSKH",
                    "zh": "请问衣服有什么问题吗？",
                    "pinyin": "Qǐngwèn yīfu yǒu shénme wèntí ma?",
                    "vi": "Xin hỏi áo có vấn đề gì không ạ?",
                    "tokens": ["请问", "衣服", "有", "什么", "问题", "吗", "？"]
                },
                {
                    "speaker": "Tiểu Vân",
                    "zh": "颜色我很喜欢，但是尺码有点儿小了。",
                    "pinyin": "Yánsè wǒ hěn xǐhuan, dànshì chǐmǎ yǒudiǎnr xiǎo le.",
                    "vi": "Màu sắc mình rất thích nhưng size hơi chật một chút.",
                    "tokens": ["颜色", "我", "很", "喜欢", "，", "但是", "尺码", "有点儿", "小", "了", "。"]
                },
                {
                    "speaker": "CSKH",
                    "zh": "没关系，我们可以免费帮您换大一号的。",
                    "pinyin": "Méi guānxi, wǒmen kěyǐ miǎnfèi bāng nín huàn dà yí hào de.",
                    "vi": "Không sao ạ, bên em có thể hỗ trợ đổi miễn phí lên 1 size lớn hơn.",
                    "tokens": ["没关系", "，", "我们", "可以", "免费", "帮", "您", "换", "大", "一", "号", "的", "。"]
                },
                {
                    "speaker": "Tiểu Vân",
                    "zh": "太好了，我已经把衣服重新包好了。",
                    "pinyin": "Tài hǎo le, wǒ yǐjīng bǎ yīfu chóngxīn bāo hǎo le.",
                    "vi": "Tuyệt quá, mình đã gói lại áo cẩn thận rồi.",
                    "tokens": ["太好了", "，", "我", "已经", "把", "衣服", "重新", "包", "好", "了", "。"]
                },
                {
                    "speaker": "CSKH",
                    "zh": "好的，快递员明天上午会上门取件。",
                    "pinyin": "Hǎo de, kuàidìyuán míngtiān shàngwǔ huì shàngmén qǔjiàn.",
                    "vi": "Vâng ạ, sáng mai shipper sẽ đến tận nhà lấy hàng giúp chị.",
                    "tokens": ["好的", "，", "快递员", "明天", "上午", "会", "上门", "取件", "。"]
                }
            ]),
        ),
        (
            "4",
            "面试新工作",
            "Phỏng vấn công việc mới",
            "Công sở",
            json!([
                {
                    "speaker": "Nhà tuyển dụng",
                    "zh": "请你简单介绍一下自己的工作经验吧。",
                    "pinyin": "Qǐng nǐ jiǎndān jièshào yíxià zìjǐ de gōngzuò jīngyàn ba.",
                    "vi": "Mời bạn giới thiệu ngắn gọn về kinh nghiệm làm việc của bản thân nhé.",
                    "tokens": ["请", "你", "简单", "介绍", "一下", "自己", "的", "工作", "经验", "吧", "。"]
                },
                {
                    "speaker": "Ứng viên",
                    "zh": "我在一家科技公司工作了三年，主要负责市场推广。",
                    "pinyin": "Wǒ zài yì jiā kējì gōngsī gōngzuò le sān nián, zhǔyào fùzé shìchǎng tuīguǎng.",
                    "vi": "Tôi đã làm việc 3 năm ở một công ty công nghệ, chủ yếu phụ trách tiếp thị.",
                    "tokens": ["我", "在", "一", "家", "科技", "公司", "工作", "了", "三", "年", "，", "主要", "负责", "市场", "推广", "。"]
                },
                {
                    "speaker": "Nhà tuyển dụng",
                    "zh": "你为什么想离开原来的公司呢？",
                    "pinyin": "Nǐ wèishénme xiǎng líkāi yuánlái de gōngsī ne?",
                    "vi": "Tại sao bạn lại muốn rời công ty cũ vậy?",
                    "tokens": ["你", "为什么", "想", "离开", "原来", "的", "公司", "呢", "？"]
                },
                {
                    "speaker": "Ứng viên",
                    "zh": "我希望能够接触更大的项目，提高专业能力。",
                    "pinyin": "Wǒ xīwàng nénggòu jiēchù gèng dà de xiàngmù, tígāo zhuānyè nénglì.",
                    "vi": "Tôi hy vọng được tiếp xúc với những dự án lớn hơn để nâng cao năng lực chuyên môn.",
                    "tokens": ["我", "希望", "能够", "接触", "更", "大", "的", "项目", "，", "提高", "专业", "能力", "。"]
                },
                {
                    "speaker": "Nhà tuyển dụng",
                    "zh": "你对加班和团队合作有什么看法？",
                    "pinyin": "Nǐ duì jiābān hé tuánduì hézuò yǒu shénme kànfǎ?",
                    "vi": "Bạn có quan điểm thế nào về làm thêm giờ và làm việc nhóm?",
                    "tokens": ["你", "对", "加班", "和", "团队", "合作", "有", "什么", "看法", "？"]
                },
                {
                    "speaker": "Ứng viên",
                    "zh": "只要工作需要，我完全愿意配合团队完成任务。",
                    "pinyin": "Zhǐyào gōngzuò xūyào, wǒ wánquán yuànyì pèihé tuánduì wánchéng rènwu.",
                    "vi": "Chỉ cần công việc yêu cầu, tôi hoàn toàn sẵn sàng phối hợp cùng cả nhóm hoàn thành nhiệm vụ.",
                    "tokens": ["只要", "工作", "需要", "，", "我", "完全", "愿意", "配合", "团队", "完成", "任务", "。"]
                }
            ]),
        ),
        (
            "5",
            "绿色出行与环保",
            "Di chuyển xanh & bảo vệ môi trường",
            "Đời sống",
            json!([
                {
                    "speaker": "Tiểu Trương",
                    "zh": "最近城市里的共享单车越来越多了。",
                    "pinyin": "Zuìjìn chéngshì lǐ de gòngxiǎng dānchē yuèláiyuè duō le.",
                    "vi": "Gần đây xe đạp chia sẻ trong thành phố ngày càng nhiều lên rồi.",
                    "tokens": ["最近", "城市", "里", "的", "共享", "单车", "越来越", "多", "了", "。"]
                },
                {
                    "speaker": "Tiểu Trần",
                    "zh": "是啊，短途骑车既方便又环保，还能锻炼身体。",
                    "pinyin": "Shì a, duǎntú qí chē jì fāngbiàn yòu huánbǎo, hái néng duànliàn shēntǐ.",
                    "vi": "Đúng thế, đi đoạn ngắn bằng xe đạp vừa tiện vừa bảo vệ môi trường, lại còn rèn luyện sức khỏe.",
                    "tokens": ["是", "啊", "，", "短途", "骑车", "既", "方便", "又", "环保", "，", "还", "能", "锻炼", "身体", "。"]
                },
                {
                    "speaker": "Tiểu Trương",
                    "zh": "如果大家都减少开私家车，空气质量肯定会改善。",
                    "pinyin": "Rúguǒ dàjiā dōu jiǎnshǎo kāi sījiāchē, kōngqì zhìliàng kěndìng huì gǎishàn.",
                    "vi": "Nếu mọi người đều giảm đi xe riêng thì chất lượng không khí chắc chắn sẽ cải thiện.",
                    "tokens": ["如果", "大家", "都", "减少", "开", "私家车", "，", "空气", "质量", "肯定", "会", "改善", "。"]
                },
                {
                    "speaker": "Tiểu Trần",
                    "zh": "除了出行方式，平时减少使用一次性塑料袋也很重要。",
                    "pinyin": "Chúle chūxíng fāngshì, píngshí jiǎnshǎo shǐyòng yícìxìng sùliàodài yě hěn zhòngyào.",
                    "vi": "Ngoài cách đi lại, thường ngày hạn chế dùng túi ni-lông một lần cũng rất quan trọng.",
                    "tokens": ["除了", "出行", "方式", "，", "平时", "减少", "使用", "一次性", "塑料袋", "也", "很", "重要", "。"]
                },
                {
                    "speaker": "Tiểu Trương",
                    "zh": "没错，我已经习惯随身带一个环保布袋了。",
                    "pinyin": "Méicuò, wǒ yǐjīng xíguàn suíshēn dài yí gè huánbǎo bùdài le.",
                    "vi": "Chuẩn luôn, mình đã quen mang theo một chiếc túi vải bảo vệ môi trường bên người rồi.",
                    "tokens": ["没错", "，", "我", "已经", "习惯", "随身", "带", "一", "个", "环保", "布袋", "了", "。"]
                },
                {
                    "speaker": "Tiểu Trần",
                    "zh": "保护环境要从日常生活中的小事做起。",
                    "pinyin": "Bǎohù huánjìng yào cóng rìcháng shēnghuó zhōng de xiǎoshì zuòqǐ.",
                    "vi": "Bảo vệ môi trường phải bắt đầu từ những việc nhỏ trong cuộc sống hằng ngày.",
                    "tokens": ["保护", "环境", "要", "从", "日常", "生活", "中", "的", "小事", "做起", "。"]
                }
            ]),
        ),
    ];

    let mut stmt = conn
        .prepare(
            "INSERT INTO dialogues (hsk_level, title_zh, title_vi, topic, lines_json)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .map_err(|e| format!("Prepare dialogue seed error: {e}"))?;

    for (lvl, tzh, tvi, topic, lines) in dialogues {
        stmt.execute(params![lvl, tzh, tvi, topic, lines.to_string()])
            .map_err(|e| format!("Insert dialogue seed error: {e}"))?;
    }

    Ok(())
}
