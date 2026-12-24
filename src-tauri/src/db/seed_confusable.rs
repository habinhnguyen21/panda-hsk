use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Serialize)]
struct ConfusableItem<'a> {
    hanzi: &'a str,
    pinyin: &'a str,
    han_viet: &'a str,
    meaning_vi: &'a str,
    usage_tip: &'a str,
    example_zh: &'a str,
    example_vi: &'a str,
}

#[derive(Serialize)]
struct QuickQuiz<'a> {
    question_zh: &'a str,
    question_vi: &'a str,
    options: Vec<&'a str>,
    correct_answer: &'a str,
    explanation_vi: &'a str,
}

struct SeedPair<'a> {
    hsk_level: &'a str,
    pair_type: &'a str,
    title: &'a str,
    items: Vec<ConfusableItem<'a>>,
    quizzes: Vec<QuickQuiz<'a>>,
}

pub fn seed_confusable_pairs(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM confusable_pairs", [], |r| r.get(0))
        .unwrap_or(0);
    if count >= 15 {
        return Ok(());
    }

    let pairs: Vec<SeedPair> = vec![
        // 1. ĐỒNG ÂM / GẦN HÌNH (7)
        SeedPair {
            hsk_level: "1-2",
            pair_type: "homophone",
            title: "在 vs 再",
            items: vec![
                ConfusableItem {
                    hanzi: "在",
                    pinyin: "zài",
                    han_viet: "Tại",
                    meaning_vi: "ở, tại; đang (hành động)",
                    usage_tip: "Đứng trước địa điểm hoặc động từ để chỉ vị trí / thì tiếp diễn.",
                    example_zh: "我在图书馆学习。",
                    example_vi: "Tôi đang học ở thư viện.",
                },
                ConfusableItem {
                    hanzi: "再",
                    pinyin: "zài",
                    han_viet: "Tái",
                    meaning_vi: "lại, nữa (chưa xảy ra)",
                    usage_tip: "Phó từ đứng trước động từ chỉ hành động lặp lại trong tương lai.",
                    example_zh: "请再说一遍。",
                    example_vi: "Xin hãy nói lại một lần nữa.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "明天我______来找你。",
                question_vi: "Ngày mai tôi sẽ lại đến tìm bạn.",
                options: vec!["在", "再"],
                correct_answer: "再",
                explanation_vi: "Hành động lặp lại ở tương lai (ngày mai) dùng 再.",
            }],
        },
        SeedPair {
            hsk_level: "1-2",
            pair_type: "homophone",
            title: "做 vs 作",
            items: vec![
                ConfusableItem {
                    hanzi: "做",
                    pinyin: "zuò",
                    han_viet: "Tố",
                    meaning_vi: "làm (hành động cụ thể)",
                    usage_tip: "Thường đi với việc làm cụ thể: 做饭 (nấu cơm), 做作业 (làm bài tập).",
                    example_zh: "妈妈正在做晚饭。",
                    example_vi: "Mẹ đang nấu bữa tối.",
                },
                ConfusableItem {
                    hanzi: "作",
                    pinyin: "zuò",
                    han_viet: "Tác",
                    meaning_vi: "tác phẩm, làm (trừu tượng)",
                    usage_tip: "Thường ghép từ mang tính văn viết: 工作 (công việc), 作文 (bài văn), 作业 (bài tập).",
                    example_zh: "我每天都要写作业。",
                    example_vi: "Mỗi ngày tôi đều phải làm bài tập.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "姐姐很会______中国菜。",
                question_vi: "Chị gái rất biết nấu món Trung Quốc.",
                options: vec!["做", "作"],
                correct_answer: "做",
                explanation_vi: "Nấu ăn là hành động cụ thể nên dùng 做.",
            }],
        },
        SeedPair {
            hsk_level: "2-3",
            pair_type: "homophone",
            title: "带 vs 戴",
            items: vec![
                ConfusableItem {
                    hanzi: "带",
                    pinyin: "dài",
                    han_viet: "Đái",
                    meaning_vi: "mang theo, dẫn theo",
                    usage_tip: "Mang đồ vật bên người hoặc dẫn ai đi: 带伞 (mang ô), 带孩子 (dẫn con).",
                    example_zh: "出门别忘了带钥匙。",
                    example_vi: "Ra ngoài đừng quên mang chìa khóa.",
                },
                ConfusableItem {
                    hanzi: "戴",
                    pinyin: "dài",
                    han_viet: "Đới",
                    meaning_vi: "đeo, đội (phụ kiện trên người)",
                    usage_tip: "Dùng cho mũ, kính, đồng hồ, nhẫn, khẩu trang: 戴眼镜, 戴帽子.",
                    example_zh: "他戴着一副黑框眼镜。",
                    example_vi: "Anh ấy đang đeo một chiếc kính gọng đen.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "今天太阳很大，记得______帽子。",
                question_vi: "Hôm nay nắng to lắm, nhớ đội mũ nhé.",
                options: vec!["带", "戴"],
                correct_answer: "戴",
                explanation_vi: "Đội mũ lên đầu dùng 戴.",
            }],
        },
        SeedPair {
            hsk_level: "1",
            pair_type: "homophone",
            title: "他 vs 她 vs 它",
            items: vec![
                ConfusableItem {
                    hanzi: "他",
                    pinyin: "tā",
                    han_viet: "Tha",
                    meaning_vi: "anh ấy, ông ấy (nam / chung)",
                    usage_tip: "Bộ Nhân (亻): dùng cho nam giới hoặc gọi chung không rõ giới tính.",
                    example_zh: "他是我的汉语老师。",
                    example_vi: "Thầy ấy là giáo viên tiếng Trung của tôi.",
                },
                ConfusableItem {
                    hanzi: "她",
                    pinyin: "tā",
                    han_viet: "Tha",
                    meaning_vi: "cô ấy, chị ấy, bà ấy (nữ)",
                    usage_tip: "Bộ Nữ (女): chỉ dùng cho nữ giới.",
                    example_zh: "她是我妹妹。",
                    example_vi: "Cô ấy là em gái tôi.",
                },
                ConfusableItem {
                    hanzi: "它",
                    pinyin: "tā",
                    han_viet: "Tha",
                    meaning_vi: "nó (đồ vật, con vật)",
                    usage_tip: "Chỉ động vật, đồ vật hoặc sự vật không phải người.",
                    example_zh: "这只小猫很可爱，我很喜欢它。",
                    example_vi: "Con mèo nhỏ này rất đáng yêu, tôi rất thích nó.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "我买了一只小狗，______每天都很开心。",
                question_vi: "Tôi mua một chú chó nhỏ, nó ngày nào cũng rất vui.",
                options: vec!["他", "她", "它"],
                correct_answer: "它",
                explanation_vi: "Chú chó là động vật nên dùng 它.",
            }],
        },
        SeedPair {
            hsk_level: "2-3",
            pair_type: "homophone",
            title: "的 vs 地 vs 得",
            items: vec![
                ConfusableItem {
                    hanzi: "的",
                    pinyin: "de",
                    han_viet: "Đích",
                    meaning_vi: "của (nối định ngữ + danh từ)",
                    usage_tip: "Đứng trước DANH TỪ: 我的书 (sách của tôi), 漂亮的衣服.",
                    example_zh: "这是我的新电脑。",
                    example_vi: "Đây là máy tính mới của tôi.",
                },
                ConfusableItem {
                    hanzi: "地",
                    pinyin: "de",
                    han_viet: "Địa",
                    meaning_vi: "một cách (nối trạng ngữ + động từ)",
                    usage_tip: "Đứng trước ĐỘNG TỪ: 高兴地说 (nói một cách vui vẻ).",
                    example_zh: "他认真地写汉字。",
                    example_vi: "Anh ấy chăm chú viết chữ Hán.",
                },
                ConfusableItem {
                    hanzi: "得",
                    pinyin: "de",
                    han_viet: "Đắc",
                    meaning_vi: "đến mức (nối động/tính từ + bổ ngữ)",
                    usage_tip: "Đứng SAU ĐỘNG/TÍNH TỪ: 跑得很快 (chạy rất nhanh).",
                    example_zh: "她汉语说得非常流利。",
                    example_vi: "Cô ấy nói tiếng Trung vô cùng lưu loát.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "小李今天起______很早。",
                question_vi: "Tiểu Lý hôm nay dậy rất sớm.",
                options: vec!["的", "地", "得"],
                correct_answer: "得",
                explanation_vi: "Sau động từ 起 để nối bổ ngữ trình độ 很早, dùng 得.",
            }],
        },
        SeedPair {
            hsk_level: "1-2",
            pair_type: "homophone",
            title: "二 vs 两",
            items: vec![
                ConfusableItem {
                    hanzi: "二",
                    pinyin: "èr",
                    han_viet: "Nhị",
                    meaning_vi: "số 2 (đếm số, số thứ tự)",
                    usage_tip: "Dùng khi đếm 1, 2, 3; số thứ tự (第二), ngày/tháng (二月), hàng chục (二十).",
                    example_zh: "今天是二月二号。",
                    example_vi: "Hôm nay là ngày 2 tháng 2.",
                },
                ConfusableItem {
                    hanzi: "两",
                    pinyin: "liǎng",
                    han_viet: "Lưỡng",
                    meaning_vi: "hai (đi với lượng từ)",
                    usage_tip: "Đứng trước lượng từ để chỉ số lượng: 两个人, 两本书, 两点.",
                    example_zh: "我买了两杯奶茶。",
                    example_vi: "Tôi đã mua hai ly trà sữa.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "桌上有______支笔。",
                question_vi: "Trên bàn có hai cây bút.",
                options: vec!["二", "两"],
                correct_answer: "两",
                explanation_vi: "Đứng trước lượng từ 支 để chỉ số lượng dùng 两.",
            }],
        },
        SeedPair {
            hsk_level: "1-2",
            pair_type: "homophone",
            title: "不 vs 没",
            items: vec![
                ConfusableItem {
                    hanzi: "不",
                    pinyin: "bù",
                    han_viet: "Bất",
                    meaning_vi: "không (hiện tại, tương lai, thói quen, tính từ)",
                    usage_tip: "Phủ định ý muốn, thói quen, tương lai hoặc tính từ: 不喝茶, 不冷.",
                    example_zh: "我不喜欢喝咖啡。",
                    example_vi: "Tôi không thích uống cà phê.",
                },
                ConfusableItem {
                    hanzi: "没",
                    pinyin: "méi",
                    han_viet: "Một",
                    meaning_vi: "chưa, không có (quá khứ, động từ 有)",
                    usage_tip: "Phủ định hành động đã xảy ra trong quá khứ hoặc phủ định của 有 (没有).",
                    example_zh: "昨天他没去上课。",
                    example_vi: "Hôm qua anh ấy đã không đi học.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "我今天早上______吃早饭。",
                question_vi: "Sáng nay tôi chưa/đã không ăn sáng.",
                options: vec!["不", "没"],
                correct_answer: "没",
                explanation_vi: "Phủ định sự việc đã xảy ra trong quá khứ (sáng nay) dùng 没.",
            }],
        },

        // 2. HÁN-VIỆT DỄ DỊCH SAI (7)
        SeedPair {
            hsk_level: "2-3",
            pair_type: "han_viet_trap",
            title: "小心 (Cẩn thận ≠ Tiểu tâm)",
            items: vec![
                ConfusableItem {
                    hanzi: "小心",
                    pinyin: "xiǎoxīn",
                    han_viet: "Tiểu tâm",
                    meaning_vi: "cẩn thận, coi chừng",
                    usage_tip: "Không phải 'nhỏ nhen/hẹp hòi'. Dùng để nhắc nhở an toàn hoặc làm việc kỹ lưỡng.",
                    example_zh: "路上车多，请小心！",
                    example_vi: "Trên đường nhiều xe, xin hãy cẩn thận!",
                },
                ConfusableItem {
                    hanzi: "小气",
                    pinyin: "xiǎoqì",
                    han_viet: "Tiểu khí",
                    meaning_vi: "keo kiệt, nhỏ nhen",
                    usage_tip: "Nếu muốn nói tính cách nhỏ nhen/keo kiệt trong tiếng Trung, dùng 小气.",
                    example_zh: "他一点儿也不小气。",
                    example_vi: "Anh ấy không hề keo kiệt chút nào.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "地很滑，走路要______。",
                question_vi: "Đất rất trơn, đi bộ phải cẩn thận.",
                options: vec!["小心", "小气"],
                correct_answer: "小心",
                explanation_vi: "小心 nghĩa là cẩn thận, coi chừng (không phải nhỏ nhen).",
            }],
        },
        SeedPair {
            hsk_level: "3",
            pair_type: "han_viet_trap",
            title: "打算 (Dự định ≠ Đả toán)",
            items: vec![
                ConfusableItem {
                    hanzi: "打算",
                    pinyin: "dǎsuàn",
                    han_viet: "Đả toán",
                    meaning_vi: "dự định, tính toán (kế hoạch)",
                    usage_tip: "Dùng rất phổ biến khi nói kế hoạch tương lai: 你打算什么时候去？",
                    example_zh: "我打算明年去中国留学。",
                    example_vi: "Tôi dự định năm sau đi Trung Quốc du học.",
                },
                ConfusableItem {
                    hanzi: "计算",
                    pinyin: "jìsuàn",
                    han_viet: "Kế toán",
                    meaning_vi: "tính toán (con số, phép tính)",
                    usage_tip: "Nếu là tính toán số học, dùng 计算.",
                    example_zh: "请计算一下总费用。",
                    example_vi: "Vui lòng tính thử tổng chi phí.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "周末你______做什么？",
                question_vi: "Cuối tuần bạn dự định làm gì?",
                options: vec!["打算", "计算"],
                correct_answer: "打算",
                explanation_vi: "Hỏi dự định, kế hoạch dùng 打算.",
            }],
        },
        SeedPair {
            hsk_level: "3",
            pair_type: "han_viet_trap",
            title: "方便 (Tiện lợi ≠ Đi vệ sinh)",
            items: vec![
                ConfusableItem {
                    hanzi: "方便",
                    pinyin: "fāngbiàn",
                    han_viet: "Phương tiện",
                    meaning_vi: "thuận tiện, tiện lợi",
                    usage_tip: "Nghĩa chính là tiện lợi (交通很方便). Chỉ khi nói tế nhị 'đi WC' mới dùng 去方便一下.",
                    example_zh: "坐地铁上班非常方便。",
                    example_vi: "Đi tàu điện ngầm đi làm rất tiện lợi.",
                },
                ConfusableItem {
                    hanzi: "交通工具",
                    pinyin: "jiāotōng gōngjù",
                    han_viet: "Giao thông công cụ",
                    meaning_vi: "phương tiện giao thông",
                    usage_tip: "Tiếng Việt gọi là 'phương tiện', nhưng trong tiếng Trung phải dùng 交通工具.",
                    example_zh: "高铁是一种很快的交通工具。",
                    example_vi: "Tàu cao tốc là một loại phương tiện giao thông rất nhanh.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "用手机支付真______！",
                question_vi: "Thanh toán bằng điện thoại thật tiện lợi!",
                options: vec!["方便", "交通工具"],
                correct_answer: "方便",
                explanation_vi: "方便 là tính từ chỉ sự tiện lợi, thuận tiện.",
            }],
        },
        SeedPair {
            hsk_level: "2-3",
            pair_type: "han_viet_trap",
            title: "意思 (Ý nghĩa / Thú vị)",
            items: vec![
                ConfusableItem {
                    hanzi: "有意思",
                    pinyin: "yǒu yìsi",
                    han_viet: "Hữu ý tứ",
                    meaning_vi: "thú vị, hay ho",
                    usage_tip: "Dùng khen phim, sách, câu chuyện hay: 这本书很有意思.",
                    example_zh: "这部电影非常有意思。",
                    example_vi: "Bộ phim này vô cùng thú vị.",
                },
                ConfusableItem {
                    hanzi: "不好意思",
                    pinyin: "bù hǎo yìsi",
                    han_viet: "Bất hảo ý tứ",
                    meaning_vi: "ngại quá, xin lỗi",
                    usage_tip: "Không phải 'ý xấu'! Dùng để xin lỗi nhẹ hoặc tỏ ý ngại ngùng.",
                    example_zh: "不好意思，请问洗手间在哪儿？",
                    example_vi: "Xin lỗi, cho hỏi nhà vệ sinh ở đâu ạ?",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "______，我来晚了。",
                question_vi: "Ngại quá / Xin lỗi, tôi đến muộn rồi.",
                options: vec!["不好意思", "没有意思"],
                correct_answer: "不好意思",
                explanation_vi: "不好意思 dùng để nói 'ngại quá, xin lỗi'; còn 没意思 là 'nhàm chán'.",
            }],
        },
        SeedPair {
            hsk_level: "1-2",
            pair_type: "han_viet_trap",
            title: "东西 (Đồ vật ≠ Đông Tây)",
            items: vec![
                ConfusableItem {
                    hanzi: "东西 (dōngxi)",
                    pinyin: "dōngxi",
                    han_viet: "Đông tây",
                    meaning_vi: "đồ vật, đồ đạc (thanh nhẹ)",
                    usage_tip: "Khi đọc thanh nhẹ 'dōngxi', nghĩa là đồ vật (买东西 = mua đồ).",
                    example_zh: "桌子上放着很多东西。",
                    example_vi: "Trên bàn đặt rất nhiều đồ đạc.",
                },
                ConfusableItem {
                    hanzi: "东西 (dōngxī)",
                    pinyin: "dōngxī",
                    han_viet: "Đông Tây",
                    meaning_vi: "hướng Đông và hướng Tây (thanh 1)",
                    usage_tip: "Khi đọc đầy đủ thanh 1 'dōngxī', mới mang nghĩa phương hướng Đông - Tây.",
                    example_zh: "这条街是东西方向的。",
                    example_vi: "Con phố này chạy theo hướng Đông - Tây.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "周末我去超市买______。",
                question_vi: "Cuối tuần tôi đi siêu thị mua đồ.",
                options: vec!["东西", "南北"],
                correct_answer: "东西",
                explanation_vi: "买东西 (dōngxi) là mua đồ đạc.",
            }],
        },
        SeedPair {
            hsk_level: "2-3",
            pair_type: "han_viet_trap",
            title: "爱人 (Vợ / Chồng ≠ Người yêu)",
            items: vec![
                ConfusableItem {
                    hanzi: "爱人",
                    pinyin: "àirén",
                    han_viet: "Ái nhân",
                    meaning_vi: "vợ hoặc chồng (đã kết hôn)",
                    usage_tip: "Trong tiếng Trung đại lục, 爱人 chỉ bạn đời đã cưới (khác với 'người yêu' tiếng Việt).",
                    example_zh: "我爱人在医院工作。",
                    example_vi: "Vợ/chồng tôi làm việc ở bệnh viện.",
                },
                ConfusableItem {
                    hanzi: "男朋友 / 女朋友",
                    pinyin: "nán / nǚ péngyou",
                    han_viet: "Nam / Nữ bằng hữu",
                    meaning_vi: "bạn trai / bạn gái (người yêu)",
                    usage_tip: "Khi đang hẹn hò (chưa cưới), phải gọi là 男朋友 hoặc 女朋友.",
                    example_zh: "这是我的女朋友。",
                    example_vi: "Đây là bạn gái (người yêu) của tôi.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "结婚以后，大家常叫对方“______”。",
                question_vi: "Sau khi kết hôn, mọi người thường gọi bạn đời là...",
                options: vec!["爱人", "朋友"],
                correct_answer: "爱人",
                explanation_vi: "爱人 nghĩa là vợ hoặc chồng (đã kết hôn).",
            }],
        },
        SeedPair {
            hsk_level: "1-2",
            pair_type: "han_viet_trap",
            title: "走 (Đi bộ ≠ Chạy)",
            items: vec![
                ConfusableItem {
                    hanzi: "走",
                    pinyin: "zǒu",
                    han_viet: "Tẩu",
                    meaning_vi: "đi bộ, rời đi",
                    usage_tip: "Đừng nhầm với 'tẩu thoát = chạy'! Trong tiếng Trung hiện đại, 走 là đi bộ hoặc đi khỏi.",
                    example_zh: "我们走着去公园吧。",
                    example_vi: "Chúng ta đi bộ đến công viên đi.",
                },
                ConfusableItem {
                    hanzi: "跑",
                    pinyin: "pǎo",
                    han_viet: "Bào",
                    meaning_vi: "chạy",
                    usage_tip: "Muốn nói 'chạy bộ / chạy nhanh', tiếng Trung dùng 跑 (跑步).",
                    example_zh: "他每天早上都去跑步。",
                    example_vi: "Mỗi sáng anh ấy đều đi chạy bộ.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "学校很近，我每天______去上学。",
                question_vi: "Trường học rất gần, mỗi ngày tôi đi bộ đến trường.",
                options: vec!["走", "跑"],
                correct_answer: "走",
                explanation_vi: "走 là đi bộ; còn 跑 mới là chạy.",
            }],
        },

        // 3. TỪ GẦN NGHĨA HAY THI HSK (4)
        SeedPair {
            hsk_level: "2-3",
            pair_type: "near_synonym",
            title: "次 vs 遍",
            items: vec![
                ConfusableItem {
                    hanzi: "次",
                    pinyin: "cì",
                    han_viet: "Thứ",
                    meaning_vi: "lần (chỉ số lần nói chung)",
                    usage_tip: "Chỉ đếm số lần lặp lại hành động, không nhấn mạnh có làm hết từ đầu đến cuối hay không.",
                    example_zh: "我去过三次北京。",
                    example_vi: "Tôi đã đi Bắc Kinh ba lần.",
                },
                ConfusableItem {
                    hanzi: "遍",
                    pinyin: "biàn",
                    han_viet: "Biến",
                    meaning_vi: "lượt (từ đầu đến cuối)",
                    usage_tip: "Nhấn mạnh toàn bộ quá trình từ đầu tới cuối: 看一遍 (xem hết 1 lượt), 读两遍.",
                    example_zh: "这篇课文请再读一遍。",
                    example_vi: "Bài khóa này xin hãy đọc lại một lượt (từ đầu đến cuối).",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "这本书我从头到尾看了两______。",
                question_vi: "Cuốn sách này tôi đã đọc từ đầu đến cuối hai lượt.",
                options: vec!["次", "遍"],
                correct_answer: "遍",
                explanation_vi: "Có cụm 'từ đầu đến cuối' (从头到尾) nên dùng 遍.",
            }],
        },
        SeedPair {
            hsk_level: "1-2",
            pair_type: "near_synonym",
            title: "能 vs 会 vs 可以",
            items: vec![
                ConfusableItem {
                    hanzi: "会",
                    pinyin: "huì",
                    han_viet: "Hội",
                    meaning_vi: "biết (kỹ năng học được); sẽ",
                    usage_tip: "Kỹ năng phải học mới biết: 会说汉语, 会游泳, 会开车.",
                    example_zh: "我会说一点儿汉语。",
                    example_vi: "Tôi biết nói một chút tiếng Trung.",
                },
                ConfusableItem {
                    hanzi: "能",
                    pinyin: "néng",
                    han_viet: "Năng",
                    meaning_vi: "có thể (năng lực, điều kiện)",
                    usage_tip: "Chỉ khả năng thực tế hoặc điều kiện cho phép: 你今天能来吗？",
                    example_zh: "我一分钟能打三十个汉字。",
                    example_vi: "Một phút tôi có thể gõ 30 chữ Hán.",
                },
                ConfusableItem {
                    hanzi: "可以",
                    pinyin: "kěyǐ",
                    han_viet: "Khả dĩ",
                    meaning_vi: "có thể, được phép",
                    usage_tip: "Dùng để xin phép hoặc cho phép: 这里可以拍照吗？",
                    example_zh: "请问我可以坐这里吗？",
                    example_vi: "Xin hỏi tôi có thể ngồi đây không?",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "老师，请问我______进来吗？",
                question_vi: "Thưa thầy, cho em hỏi em có thể vào không ạ?",
                options: vec!["会", "可以"],
                correct_answer: "可以",
                explanation_vi: "Xin phép làm gì dùng 可以.",
            }],
        },
        SeedPair {
            hsk_level: "2-3",
            pair_type: "near_synonym",
            title: "或者 vs 还是",
            items: vec![
                ConfusableItem {
                    hanzi: "或者",
                    pinyin: "huòzhě",
                    han_viet: "Hoặc giả",
                    meaning_vi: "hoặc là (dùng trong CÂU TRẦN THUẬT)",
                    usage_tip: "Chỉ dùng trong câu kể bình thường, không dùng để hỏi lựa chọn.",
                    example_zh: "周末我喜欢看书或者听音乐。",
                    example_vi: "Cuối tuần tôi thích đọc sách hoặc nghe nhạc.",
                },
                ConfusableItem {
                    hanzi: "还是",
                    pinyin: "háishi",
                    han_viet: "Hoàn thị",
                    meaning_vi: "hay là (dùng trong CÂU HỎI)",
                    usage_tip: "Dùng trong câu hỏi lựa chọn A hay B: 你喝茶还是喝咖啡？",
                    example_zh: "你今天去还是明天去？",
                    example_vi: "Bạn hôm nay đi hay ngày mai đi?",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "你喜欢猫______喜欢狗？",
                question_vi: "Bạn thích mèo hay thích chó?",
                options: vec!["或者", "还是"],
                correct_answer: "还是",
                explanation_vi: "Đây là câu hỏi lựa chọn (dấu ?) nên phải dùng 还是.",
            }],
        },
        SeedPair {
            hsk_level: "3-4",
            pair_type: "near_synonym",
            title: "以为 vs 认为",
            items: vec![
                ConfusableItem {
                    hanzi: "以为",
                    pinyin: "yǐwéi",
                    han_viet: "Dĩ vi",
                    meaning_vi: "tưởng rằng (thực tế thường KHÁC)",
                    usage_tip: "Người nói tưởng nhầm hoặc kết quả thực tế khác với suy đoán ban đầu.",
                    example_zh: "我以为今天不下雨，没想到下雨了。",
                    example_vi: "Tôi tưởng hôm nay không mưa, không ngờ lại mưa rồi.",
                },
                ConfusableItem {
                    hanzi: "认为",
                    pinyin: "rènwéi",
                    han_viet: "Nhận vi",
                    meaning_vi: "cho rằng, nhận định (quan điểm)",
                    usage_tip: "Đưa ra ý kiến, đánh giá nghiêm túc của bản thân (không hàm ý sai).",
                    example_zh: "我认为学好汉语非常重要。",
                    example_vi: "Tôi cho rằng học tốt tiếng Trung rất quan trọng.",
                },
            ],
            quizzes: vec![QuickQuiz {
                question_zh: "我______他是中国人，其实他是越南人。",
                question_vi: "Tôi cứ tưởng anh ấy là người Trung Quốc, thực ra là người Việt.",
                options: vec!["以为", "认为"],
                correct_answer: "以为",
                explanation_vi: "Suy nghĩ ban đầu khác với thực tế (其实...) nên dùng 以为.",
            }],
        },
    ];

    for p in pairs {
        let items_json =
            serde_json::to_string(&p.items).map_err(|e| format!("Serialize items: {e}"))?;
        let quiz_json =
            serde_json::to_string(&p.quizzes).map_err(|e| format!("Serialize quiz: {e}"))?;
        conn.execute(
            "INSERT INTO confusable_pairs (hsk_level, pair_type, title, items_json, quick_quiz_json)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![p.hsk_level, p.pair_type, p.title, items_json, quiz_json],
        )
        .map_err(|e| format!("Insert confusable_pairs: {e}"))?;
    }

    Ok(())
}
