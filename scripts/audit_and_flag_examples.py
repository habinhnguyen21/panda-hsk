#!/usr/bin/env python3
"""Audit words.example_zh / words.example_vi in content.db and flag example_quality."""

import argparse
import csv
import os
import re
import sqlite3
import sys

sys.stdout.reconfigure(encoding="utf-8")

MECHANICAL_FRAMES = [
    "我每天都会认真",
    "老师今天给我介绍了",
    "在老师的帮助下，我学会了",
    "为了做好准备，我提前了解了",
    "小张今天去买了",
    "小张在家里有",
    "今天天气很好玩儿",
    "老师今天给我们看了",
    "我今天学习了",
    "为了做好准备，他提前了解了",
    "在老师的帮助下，他学会了",
]

BLIND_QUOTE_RE = re.compile(
    r"(喜欢|想|一起|每天都|买了|介绍|了解|学习)\s*[“\"']([^”\"']{1,12})[”\"']"
)
DANGLING_NUMERAL_RE = re.compile(r"[一二两三四五六七八九十几半][。！？!?]?$")
ENDING_PUNCT_RE = re.compile(r"[。！？!?]$")
ENGLISH_LEAK_RE = re.compile(r"\b(the|and|with|for|that|this|have|from|you|are|is|was|were)\b", re.I)


def count_cjk(text: str) -> int:
    return sum(1 for ch in text if "\u4e00" <= ch <= "\u9fff")


def check_example(hanzi: str, ex_zh: str, ex_vi: str) -> str | None:
    """Return a failure reason string if bad, or None if clean & valid."""
    zh = (ex_zh or "").strip()
    vi = (ex_vi or "").strip()
    if not zh:
        return "empty_example_zh"
    if not vi:
        return "empty_example_vi"

    for frame in MECHANICAL_FRAMES:
        if frame in zh:
            return f"mechanical_frame:{frame}"

    m = BLIND_QUOTE_RE.search(zh)
    if m and m.group(2) == hanzi.strip():
        return "blind_quoted_hanzi"

    if DANGLING_NUMERAL_RE.search(zh):
        return "dangling_numeral"

    if count_cjk(zh) < 4:
        return "too_short_lt_4_cjk"

    if not ENDING_PUNCT_RE.search(zh):
        return "missing_ending_punctuation"

    if "___" in zh or "{" in zh or "}" in zh:
        return "contains_placeholder"

    if ENGLISH_LEAK_RE.search(vi):
        return "english_leak_in_vi"

    return None


def main() -> None:
    default_db = os.path.join(
        os.environ.get("APPDATA", ""), "com.pandahsk.app", "content.db"
    )
    parser = argparse.ArgumentParser()
    parser.add_argument("--db", default=default_db, help="Path to content.db")
    parser.add_argument(
        "--csv",
        default="can_sua_cau_luyen_dich.csv",
        help="Output CSV path for flagged non-empty examples",
    )
    args = parser.parse_args()

    if not os.path.exists(args.db):
        raise SystemExit(f"Database not found: {args.db}")

    conn = sqlite3.connect(args.db)
    cols = [r[1] for r in conn.execute("PRAGMA table_info(words)").fetchall()]
    if "example_quality" not in cols:
        conn.execute("ALTER TABLE words ADD COLUMN example_quality INTEGER DEFAULT 1")

    rows = conn.execute(
        "SELECT id, hsk_level, hanzi, pinyin, meaning_vi, example_zh, example_pinyin, example_vi FROM words"
    ).fetchall()

    bad_non_empty = []
    stats_by_lvl: dict[str, dict[str, int]] = {}
    updates: list[tuple[int, int]] = []

    for wid, lvl, hz, py, m_vi, ex_zh, ex_py, ex_vi in rows:
        bucket = stats_by_lvl.setdefault(
            lvl, {"total": 0, "valid": 0, "bad_non_empty": 0, "empty": 0}
        )
        bucket["total"] += 1
        reason = check_example(hz, ex_zh, ex_vi)
        if reason is None:
            bucket["valid"] += 1
            updates.append((1, wid))
        else:
            updates.append((0, wid))
            if reason in ("empty_example_zh", "empty_example_vi") and not (ex_zh or "").strip():
                bucket["empty"] += 1
            else:
                bucket["bad_non_empty"] += 1
                bad_non_empty.append(
                    (wid, lvl, hz, ex_zh or "", ex_vi or "", reason)
                )

    conn.executemany("UPDATE words SET example_quality = ? WHERE id = ?", updates)
    conn.commit()
    conn.close()

    with open(args.csv, "w", newline="", encoding="utf-8-sig") as f:
        writer = csv.writer(f)
        writer.writerow(["id", "hsk_level", "hanzi", "example_zh", "example_vi", "reason"])
        writer.writerows(bad_non_empty)

    print("=== THONG KE EXAMPLE_QUALITY THEO CAP ===")
    for lvl in ["1", "2", "3", "4", "5", "6", "7-9"]:
        st = stats_by_lvl.get(lvl, {"total": 0, "valid": 0, "bad_non_empty": 0, "empty": 0})
        flagged = st["bad_non_empty"] + st["empty"]
        print(
            f"HSK {lvl:<3}: total={st['total']:<5} | valid(1)={st['valid']:<4} | flagged(0)={flagged:<5} (cau_xau={st['bad_non_empty']}, rong={st['empty']})"
        )

    print(f"\nDa xuat {len(bad_non_empty)} cau nghi template/toi nghia ra: {args.csv}")
    print("\n=== 10 MAU CAU LOI DIEN HINH ===")
    for sample in bad_non_empty[:10]:
        wid, lvl, hz, ez, ev, rsn = sample
        print(f"- [HSK {lvl} | {hz}] ({rsn}) ZH: {ez} | VI: {ev}")


if __name__ == "__main__":
    main()
