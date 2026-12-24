#!/usr/bin/env python3
"""
Audit example_zh, example_pinyin, example_vi in Panda HSK 3.0 SQLite content.db.
Outputs suspect rows to can_sua_cau_vi_du.csv and prints per-level summary.
"""

import argparse
import csv
import os
import re
import sqlite3
from collections import Counter
from pathlib import Path

NUMERAL_END_RE = re.compile(r"(一|二|两|三|四|五|六|七|八|九|十|几|多少|半)\s*[。！？!?]?$")
CONNECTOR_END_RE = re.compile(
    r"(地|得|把|被|给|在|从|对|为|为了|因为|所以|但是|如果|虽然|很|非常|越来越)\s*[。！？!?]?$"
)
CJK_RE = re.compile(r"[\u4e00-\u9fff]")
LATIN_PLACEHOLDER_RE = re.compile(r"(___|TODO|\b[A-Za-z]{4,}\b)")


def default_db_path() -> Path:
    appdata = os.environ.get("APPDATA", "")
    cand = Path(appdata) / "com.pandahsk.app" / "content.db"
    if cand.exists():
        return cand
    repo_root = Path(__file__).resolve().parent.parent
    res = repo_root / "src-tauri" / "resources" / "content.db"
    if res.exists():
        return res
    return cand


def audit_row(
    hsk_level: str,
    hanzi: str,
    pos: str,
    ex_zh: str,
    ex_py: str,
    ex_vi: str,
) -> list[str]:
    reasons: list[str] = []
    zh = (ex_zh or "").strip()
    py = (ex_py or "").strip()
    vi = (ex_vi or "").strip()

    if not zh:
        return []  # Empty examples are handled separately as missing

    if NUMERAL_END_RE.search(zh):
        reasons.append("Cụt sau số từ")
    if CONNECTOR_END_RE.search(zh):
        reasons.append("Cụt sau từ nối/trợ từ/giới từ")

    cjk_chars = CJK_RE.findall(zh)
    if len(cjk_chars) < 4:
        reasons.append(f"Quá ngắn ({len(cjk_chars)} chữ Hán)")

    if hanzi and hanzi not in zh and "（" not in hanzi and "…" not in hanzi:
        # Allow separable verbs like 吃饭 -> 吃过饭
        chars = CJK_RE.findall(hanzi)
        if not (len(chars) == 2 and "动" in (pos or "") and all(c in zh for c in chars)):
            reasons.append("Không chứa từ mục tiêu")

    if not vi:
        reasons.append("Thiếu example_vi")
    if not py:
        reasons.append("Thiếu example_pinyin")
    if LATIN_PLACEHOLDER_RE.search(zh):
        reasons.append("Chứa placeholder/chữ Latinh lạ")

    return reasons


def main() -> None:
    parser = argparse.ArgumentParser(description="Audit example sentences in content.db")
    parser.add_argument("--db", type=str, default="", help="Path to content.db")
    parser.add_argument(
        "--out",
        type=str,
        default="can_sua_cau_vi_du.csv",
        help="Output CSV path",
    )
    args = parser.parse_args()

    db_path = Path(args.db) if args.db else default_db_path()
    if not db_path.exists():
        raise FileNotFoundError(f"Database not found: {db_path}")

    conn = sqlite3.connect(str(db_path))
    rows = conn.execute(
        "SELECT id, hsk_level, hanzi, part_of_speech, example_zh, example_pinyin, example_vi FROM words ORDER BY id ASC"
    ).fetchall()
    conn.close()

    suspects = []
    by_level: Counter[str] = Counter()
    truncated_by_level: Counter[str] = Counter()
    empty_by_level: Counter[str] = Counter()

    for wid, lvl, hanzi, pos, ex_zh, ex_py, ex_vi in rows:
        if not (ex_zh or "").strip():
            empty_by_level[lvl] += 1
            continue
        reasons = audit_row(lvl, hanzi, pos, ex_zh, ex_py, ex_vi)
        if reasons:
            by_level[lvl] += 1
            if any("Cụt" in r or "Quá ngắn" in r for r in reasons):
                truncated_by_level[lvl] += 1
            suspects.append(
                {
                    "id": wid,
                    "hsk_level": lvl,
                    "hanzi": hanzi,
                    "example_zh": ex_zh,
                    "example_pinyin": ex_py,
                    "example_vi": ex_vi,
                    "ly_do_nghi_ngo": "; ".join(reasons),
                }
            )

    out_path = Path(args.out)
    with out_path.open("w", encoding="utf-8-sig", newline="") as f:
        writer = csv.DictWriter(
            f,
            fieldnames=[
                "id",
                "hsk_level",
                "hanzi",
                "example_zh",
                "example_pinyin",
                "example_vi",
                "ly_do_nghi_ngo",
            ],
        )
        writer.writeheader()
        writer.writerows(suspects)

    print(f"Scanned {len(rows)} words in {db_path}")
    print(f"Total suspect non-empty examples: {len(suspects)} -> saved to {out_path}")
    print("Suspects (cụt/ngắn) by HSK level:", dict(sorted(truncated_by_level.items())))
    print("All suspects by HSK level:", dict(sorted(by_level.items())))
    print("Empty example_zh by HSK level:", dict(sorted(empty_by_level.items())))


if __name__ == "__main__":
    main()
