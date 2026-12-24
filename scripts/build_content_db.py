#!/usr/bin/env python3
"""
Build standalone content.db for Panda HSK 3.0 (words + words_fts + VACUUM).
Usage:
  python scripts/build_content_db.py
  python scripts/build_content_db.py --input path/to/hsk.json --output src-tauri/resources/content.db
"""

import argparse
import csv
import json
import os
import sqlite3
from pathlib import Path


SCHEMA_SQL = """
DROP TABLE IF EXISTS words_fts;
DROP TRIGGER IF EXISTS words_ai;
DROP TRIGGER IF EXISTS words_ad;
DROP TRIGGER IF EXISTS words_au;
DROP TABLE IF EXISTS words;

CREATE TABLE words (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hsk_level TEXT NOT NULL,
    hanzi TEXT NOT NULL,
    pinyin TEXT NOT NULL,
    pinyin_plain TEXT NOT NULL,
    pinyin_tone_num TEXT NOT NULL,
    han_viet TEXT NOT NULL DEFAULT '',
    part_of_speech TEXT NOT NULL DEFAULT '',
    meaning_vi TEXT NOT NULL,
    measure_word TEXT NOT NULL DEFAULT '',
    usage_note TEXT NOT NULL DEFAULT '',
    example_zh TEXT NOT NULL DEFAULT '',
    example_pinyin TEXT NOT NULL DEFAULT '',
    example_vi TEXT NOT NULL DEFAULT '',
    audio_word TEXT NOT NULL DEFAULT '',
    audio_example TEXT NOT NULL DEFAULT ''
);

CREATE VIRTUAL TABLE words_fts USING fts5(
    hanzi,
    pinyin_plain,
    han_viet,
    meaning_vi,
    content='words',
    content_rowid='id'
);

CREATE TRIGGER words_ai AFTER INSERT ON words BEGIN
    INSERT INTO words_fts(rowid, hanzi, pinyin_plain, han_viet, meaning_vi)
    VALUES (new.id, new.hanzi, new.pinyin_plain, new.han_viet, new.meaning_vi);
END;

CREATE TRIGGER words_ad AFTER DELETE ON words BEGIN
    INSERT INTO words_fts(words_fts, rowid, hanzi, pinyin_plain, han_viet, meaning_vi)
    VALUES ('delete', old.id, old.hanzi, old.pinyin_plain, old.han_viet, old.meaning_vi);
END;

CREATE TRIGGER words_au AFTER UPDATE ON words BEGIN
    INSERT INTO words_fts(words_fts, rowid, hanzi, pinyin_plain, han_viet, meaning_vi)
    VALUES ('delete', old.id, old.hanzi, old.pinyin_plain, old.han_viet, old.meaning_vi);
    INSERT INTO words_fts(rowid, hanzi, pinyin_plain, han_viet, meaning_vi)
    VALUES (new.id, new.hanzi, new.pinyin_plain, new.han_viet, new.meaning_vi);
END;
"""


def load_words_from_json(path: Path) -> list[dict]:
    with path.open("r", encoding="utf-8") as f:
        data = json.load(f)
    if isinstance(data, dict) and "words" in data:
        return data["words"]
    if isinstance(data, list):
        return data
    raise ValueError(f"Unsupported JSON format in {path}")


def load_words_from_csv(path: Path) -> list[dict]:
    with path.open("r", encoding="utf-8-sig", newline="") as f:
        return list(csv.DictReader(f))


def resolve_default_input(repo_root: Path) -> Path:
    candidates = [
        repo_root / "src-tauri" / "data" / "hsk3_11000.json",
        repo_root / "src-tauri" / "src" / "db" / "hsk3_11000.json",
        Path(r"C:\Users\Admin\Desktop\Data Tiếng Trung"),
    ]
    for c in candidates:
        if c.exists():
            return c
    return candidates[0]


def main() -> None:
    repo_root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description="Build compressed content.db for Panda HSK 3.0")
    parser.add_argument("--input", type=str, default="", help="Path to JSON/CSV file or folder")
    parser.add_argument(
        "--output",
        type=str,
        default=str(repo_root / "src-tauri" / "resources" / "content.db"),
        help="Output SQLite content.db path",
    )
    args = parser.parse_args()

    input_path = Path(args.input) if args.input else resolve_default_input(repo_root)
    if not input_path.exists():
        raise FileNotFoundError(f"Input path not found: {input_path}")

    rows: list[dict] = []
    if input_path.is_dir():
        for file in sorted(input_path.rglob("*")):
            if file.suffix.lower() == ".json":
                rows.extend(load_words_from_json(file))
            elif file.suffix.lower() == ".csv":
                rows.extend(load_words_from_csv(file))
    elif input_path.suffix.lower() == ".json":
        rows = load_words_from_json(input_path)
    elif input_path.suffix.lower() == ".csv":
        rows = load_words_from_csv(input_path)
    else:
        raise ValueError(f"Unsupported input file extension: {input_path.suffix}")

    out_path = Path(args.output)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    if out_path.exists():
        os.remove(out_path)

    conn = sqlite3.connect(str(out_path))
    try:
        conn.executescript(SCHEMA_SQL)
        insert_sql = """
            INSERT INTO words (
                hsk_level, hanzi, pinyin, pinyin_plain, pinyin_tone_num,
                han_viet, part_of_speech, meaning_vi, measure_word, usage_note,
                example_zh, example_pinyin, example_vi, audio_word, audio_example
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        """
        payload = [
            (
                str(r.get("hsk_level", "1")).strip(),
                str(r.get("hanzi", "")).strip(),
                str(r.get("pinyin", "")).strip(),
                str(r.get("pinyin_plain", "")).strip(),
                str(r.get("pinyin_tone_num", "")).strip(),
                str(r.get("han_viet", "")).strip(),
                str(r.get("part_of_speech", "")).strip(),
                str(r.get("meaning_vi", "")).strip(),
                str(r.get("measure_word", "")).strip(),
                str(r.get("usage_note", "")).strip(),
                str(r.get("example_zh", "")).strip(),
                str(r.get("example_pinyin", "")).strip(),
                str(r.get("example_vi", "")).strip(),
                str(r.get("audio_word", "")).strip(),
                str(r.get("audio_example", "")).strip(),
            )
            for r in rows
            if str(r.get("hanzi", "")).strip() and str(r.get("meaning_vi", "")).strip()
        ]
        conn.executemany(insert_sql, payload)
        conn.execute("INSERT INTO words_fts(words_fts) VALUES('rebuild')")
        conn.commit()
        conn.execute("VACUUM")
        conn.commit()

        total = conn.execute("SELECT COUNT(*) FROM words").fetchone()[0]
        print(f"Built {out_path} successfully with {total} words ({out_path.stat().st_size / 1024:.1f} KB).")
    finally:
        conn.close()


if __name__ == "__main__":
    main()
