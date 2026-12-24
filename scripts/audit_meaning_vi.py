# -*- coding: utf-8 -*-
"""
Kiểm tra & lọc các mục có dấu hiệu dịch máy bắc cầu từ tiếng Anh sang tiếng Việt
trong kho từ Panda HSK 3.0 -> xuất ra `can_sua_nghia.csv` để rà soát.
"""

import csv
import gzip
import re
from pathlib import Path

GZ_PATH = Path(__file__).resolve().parent.parent / "src-tauri" / "data" / "hsk3_compact.tsv.gz"
OUT_CSV = Path(__file__).resolve().parent.parent / "can_sua_nghia.csv"

SUSPICIOUS_PHRASES = [
    "bún nhồi",
    "đậu phụ thối",
    "gậy mùa xuân",
    "ngân hàng sông",
    "quạt hâm mộ",
    "bàn thời gian",
    "đo từ cho",
    "hạt gợi ý",
    "hạt câu",
    "hạt ngữ khí",
    "tách; kính",
    "sự ốm yếu",
    "làm cho",
    "một cái gì đó",
    "ai đó",
]

RE_ENGLISH_CALQUE = re.compile(
    r"\b(?:the|and|with|from|into|about|something|someone|person|people|object|particle|measure|verb|noun|adjective|adverb|prep|steamed|stuffed)\b",
    re.IGNORECASE,
)


def check_row(hanzi: str, meaning_vi: str) -> list[str]:
    reasons = []
    lower = meaning_vi.lower()

    for phrase in SUSPICIOUS_PHRASES:
        if phrase.lower() in lower:
            reasons.append(f"Cụm nghi dịch máy: '{phrase}'")

    # Lặp từ (VD: "bố; bố", "KHÔNG; không")
    parts = [p.strip().lower() for p in re.split(r"[;,]", meaning_vi) if p.strip()]
    if len(parts) != len(set(parts)):
        reasons.append("Lặp nghĩa giống nhau")

    # Còn sót từ tiếng Anh rõ ràng
    if RE_ENGLISH_CALQUE.search(meaning_vi):
        reasons.append("Sót từ tiếng Anh")

    # Nghĩa quá dài kiểu định nghĩa bách khoa
    if len(meaning_vi) > 65:
        reasons.append(f"Nghĩa dài bất thường ({len(meaning_vi)} ký tự)")

    return reasons


def main():
    if not GZ_PATH.exists():
        raise SystemExit(f"Không tìm thấy {GZ_PATH}")

    flagged = []
    with gzip.open(GZ_PATH, "rt", encoding="utf-8") as f:
        for line in f:
            cols = line.rstrip("\n").split("\t")
            if len(cols) < 7:
                continue
            lvl, hanzi, pinyin, _plain, _tone, pos, meaning_vi = cols[:7]
            reasons = check_row(hanzi, meaning_vi)
            if reasons:
                flagged.append({
                    "hsk_level": lvl,
                    "hanzi": hanzi,
                    "pinyin": pinyin,
                    "part_of_speech": pos,
                    "meaning_vi": meaning_vi,
                    "ly_do_nghi_ngo": "; ".join(reasons),
                })

    with open(OUT_CSV, "w", encoding="utf-8-sig", newline="") as out:
        writer = csv.DictWriter(
            out,
            fieldnames=["hsk_level", "hanzi", "pinyin", "part_of_speech", "meaning_vi", "ly_do_nghi_ngo"],
        )
        writer.writeheader()
        writer.writerows(flagged)

    print(f"Đã quét xong -> Phát hiện {len(flagged)} mục nghi ngờ -> {OUT_CSV}")
    for row in flagged[:20]:
        print(f"  [HSK {row['hsk_level']}] {row['hanzi']} ({row['pinyin']}): {row['meaning_vi']} -> {row['ly_do_nghi_ngo']}")


if __name__ == "__main__":
    main()
