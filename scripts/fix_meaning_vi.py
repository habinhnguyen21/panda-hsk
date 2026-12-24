# -*- coding: utf-8 -*-
"""
Chuẩn hóa nghĩa tiếng Việt trực tiếp Trung -> Việt cho Panda HSK 3.0:
- Sửa các lỗi dịch máy bắc cầu từ tiếng Anh (包子, 饺子, 馒头, 油条, 粉丝, 酒吧, 表, 杯子, 习惯, 吧, ...)
- Làm sạch lặp từ ("bố; bố" -> "bố"), bỏ POS tiếng Anh bị dính (" n.", " prep."), chuẩn hóa "lượng từ"
- Cập nhật `src-tauri/data/hsk3_compact.tsv.gz` và DB SQLite đang chạy (rebuild words_fts + VACUUM)
"""

import gzip
import os
import re
import sqlite3
from pathlib import Path

GZ_PATH = Path(__file__).resolve().parent.parent / "src-tauri" / "data" / "hsk3_compact.tsv.gz"

# Khóa: (hanzi, hsk_level) hoặc hanzi -> nghĩa tiếng Việt chuẩn, tự nhiên
CURATED_BY_LEVEL: dict[tuple[str, str], str] = {
    ("包子", "1"): "bánh bao",
    ("饺子", "1"): "bánh chẻo; sủi cảo",
    ("馒头", "4"): "màn thầu; bánh bao chay",
    ("油条", "5"): "quẩy; bánh quẩy",
    ("杯子", "1"): "cốc; ly",
    ("吧", "1"): "nhé; đi (trợ từ ngữ khí)",
    ("本", "1"): "quyển; cuốn (lượng từ cho sách)",
    ("本", "5"): "vốn; gốc; này; của mình",
    ("病", "1"): "bệnh; ốm",
    ("爸爸", "1"): "bố; ba",
    ("不", "1"): "không",
    ("店", "1"): "cửa hàng; tiệm",
    ("对不起", "1"): "xin lỗi",
    ("多", "1"): "nhiều; hơn; biết bao",
    ("多少", "1"): "bao nhiêu",
    ("号", "1"): "số; ngày (trong tháng)",
    ("件", "1"): "chiếc; cái; bộ (lượng từ quần áo, sự việc)",
    ("块", "1"): "miếng; cục; đồng (tiền tệ)",
    ("点", "1"): "giờ; điểm; chút",
    ("点", "2"): "gọi món",
    ("打", "2"): "đánh; chơi (bóng); gọi (điện thoại)",
    ("打", "7-9"): "từ; kể từ (giới từ)",
    ("条", "1"): "chiếc; con; dải (lượng từ vật dài)",
    ("条", "2"): "chiếc; con; dải (lượng từ vật dài)",
    ("习惯", "3"): "thói quen; quen với",
    ("封", "3"): "bức (lượng từ thư từ); niêm phong",
    ("辆", "3"): "chiếc (lượng từ xe cộ)",
    ("毛", "3"): "hào (1/10 tệ); lông; tóc",
    ("双", "3"): "đôi; cặp (lượng từ)",
    ("张", "3"): "tờ; tấm; chiếc (lượng từ vật phẳng); mở",
    ("表", "4"): "đồng hồ (đeo tay); bảng biểu",
    ("场", "4"): "trận; buổi; cơn (lượng từ)",
    ("顿", "4"): "bữa (ăn); trận (mắng, đòn)",
    ("亮", "4"): "sáng; tỏa sáng; vang rõ",
    ("篇", "4"): "bài; thiên (lượng từ bài viết)",
    ("轻", "4"): "nhẹ; khẽ; không nghiêm trọng",
    ("座", "4"): "ngọn; tòa (lượng từ núi, công trình); chỗ ngồi",
    ("豆腐", "5"): "đậu phụ",
    ("酒吧", "5"): "quán bar; quán rượu",
    ("火柴", "6"): "diêm; que diêm",
    ("粉丝", "7-9"): "miến; bún tàu; người hâm mộ (fan)",
    ("吗", "1"): "không?; à? (trợ từ nghi vấn)",
    ("啊", "2"): "a; à; ôi (trợ từ ngữ khí)",
    ("给", "1"): "cho; tặng; đưa cho",
    ("家", "1"): "nhà; gia đình; lượng từ cho cửa hàng, công ty",
    ("请客", "3"): "mời khách; khao; chiêu đãi",
    ("感动", "4"): "cảm động; làm cảm động",
}

# Fix bổ sung cho các cặp đặc thù phân biệt theo từ loại/nghĩa
def clean_meaning(hanzi: str, lvl: str, meaning: str) -> str:
    if hanzi == "粉丝" and "quạt" in meaning:
        return "người hâm mộ; fan"
    if hanzi == "粉丝" and ("bún" in meaning or "miến" in meaning):
        return "miến; bún tàu"
    if (hanzi, lvl) in CURATED_BY_LEVEL:
        return CURATED_BY_LEVEL[(hanzi, lvl)]

    m = meaning.strip()
    # Bỏ tag POS tiếng Anh bị dính ở cuối
    m = re.sub(r"\s+(n|v|adj|adv|prep|conj|pron|num|part)\.$", "", m).strip()
    # Đổi "đo từ cho" -> "lượng từ cho"
    m = m.replace("đo từ cho", "lượng từ cho")

    # Tách theo ';' và loại bỏ phần trùng lặp (không phân biệt hoa thường)
    parts = [p.strip() for p in m.split(";") if p.strip()]
    seen = set()
    deduped = []
    for p in parts:
        key = p.lower()
        if key not in seen:
            seen.add(key)
            deduped.append(p)
    out = "; ".join(deduped)
    if out.startswith("KHÔNG;"):
        out = "không" + out[6:]
    return out


def main():
    if not GZ_PATH.exists():
        raise SystemExit(f"Không tìm thấy {GZ_PATH}")

    rows = []
    changes = []
    with gzip.open(GZ_PATH, "rt", encoding="utf-8") as f:
        for line in f:
            cols = line.rstrip("\n").split("\t")
            if len(cols) < 7:
                continue
            lvl, hanzi, pinyin, plain, tone_num, pos, old_meaning = cols[:7]
            new_meaning = clean_meaning(hanzi, lvl, old_meaning)
            if new_meaning != old_meaning:
                changes.append((lvl, hanzi, old_meaning, new_meaning))
            rows.append("\t".join([lvl, hanzi, pinyin, plain, tone_num, pos, new_meaning]))

    with gzip.open(GZ_PATH, "wt", encoding="utf-8", compresslevel=9) as gz:
        gz.write("\n".join(rows) + "\n")

    print(f"Đã chuẩn hóa {len(changes)} mục trong {GZ_PATH.name}")
    for lvl, hz, old_m, new_m in changes[:35]:
        print(f"  [HSK {lvl}] {hz} | {old_m} -> {new_m}")

    # Cập nhật luôn DB SQLite hiện có nếu tồn tại
    appdata = os.environ.get("APPDATA", "")
    db_path = Path(appdata) / "com.pandahsk.app" / "panda_hsk.db"
    if db_path.exists():
        conn = sqlite3.connect(str(db_path))
        cur = conn.cursor()
        for lvl, hz, old_m, new_m in changes:
            cur.execute(
                "UPDATE words SET meaning_vi = ? WHERE hsk_level = ? AND hanzi = ? AND meaning_vi = ?",
                (new_m, lvl, hz, old_m),
            )
        cur.execute("INSERT INTO words_fts(words_fts) VALUES('rebuild')")
        conn.commit()
        conn.execute("VACUUM;")
        conn.close()
        print(f"Đã cập nhật SQLite + rebuild words_fts + VACUUM tại: {db_path}")


if __name__ == "__main__":
    main()
