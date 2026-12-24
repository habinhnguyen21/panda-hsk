use flate2::read::GzDecoder;
use rusqlite::{params, Connection};
use std::io::{BufRead, BufReader};

const COMPACT_HSK3_GZ: &[u8] = include_bytes!("../../data/hsk3_compact.tsv.gz");
const MEASURE_WORDS_GZ: &[u8] = include_bytes!("../../data/measure_words.tsv.gz");

pub fn seed_initial_data(conn: &Connection) -> Result<(), String> {
    let word_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM words", [], |row| row.get(0))
        .map_err(|e| format!("Failed to count words: {e}"))?;

    if word_count != 11000 {
        let decoder = GzDecoder::new(COMPACT_HSK3_GZ);
        let reader = BufReader::new(decoder);
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| format!("Failed to start compact HSK3 tx: {e}"))?;

        tx.execute("DELETE FROM words", [])
            .map_err(|e| format!("Failed to reset words table: {e}"))?;

        {
            let mut stmt = tx
                .prepare_cached(
                    "INSERT INTO words (
                        hsk_level, hanzi, pinyin, pinyin_plain, pinyin_tone_num,
                        part_of_speech, meaning_vi
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                )
                .map_err(|e| format!("Failed to prepare compact HSK3 insert: {e}"))?;

            for line_res in reader.lines() {
                let line =
                    line_res.map_err(|e| format!("Failed to read compact HSK3 line: {e}"))?;
                let mut cols = line.split('\t');
                let (
                    Some(lvl),
                    Some(hanzi),
                    Some(pinyin),
                    Some(plain),
                    Some(tone_num),
                    Some(pos),
                    Some(meaning_vi),
                ) = (
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                )
                else {
                    continue;
                };
                stmt.execute(params![lvl, hanzi, pinyin, plain, tone_num, pos, meaning_vi])
                    .map_err(|e| format!("Failed to insert compact word {hanzi}: {e}"))?;
            }
        }

        tx.execute("INSERT INTO words_fts(words_fts) VALUES('rebuild')", [])
            .map_err(|e| format!("Failed to rebuild FTS5 index: {e}"))?;

        tx.commit()
            .map_err(|e| format!("Failed to commit compact HSK3 tx: {e}"))?;
    }

    let mw_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM measure_words", [], |row| row.get(0))
        .map_err(|e| format!("Failed to count measure_words: {e}"))?;

    if mw_count != 149 {
        let decoder = GzDecoder::new(MEASURE_WORDS_GZ);
        let reader = BufReader::new(decoder);
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| format!("Failed to start mw seed tx: {e}"))?;

        tx.execute("DELETE FROM measure_words", [])
            .map_err(|e| format!("Failed to clear measure_words: {e}"))?;

        {
            let mut stmt = tx
                .prepare_cached(
                    "INSERT INTO measure_words (mw, pinyin, stage, usage_note, example_zh, example_vi)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                )
                .map_err(|e| format!("Failed to prepare mw insert: {e}"))?;

            for line_res in reader.lines() {
                let line = line_res.map_err(|e| format!("Failed to read mw line: {e}"))?;
                let mut cols = line.split('\t');
                let (Some(mw), Some(pinyin), Some(stage), Some(usage), Some(ex_zh), Some(ex_vi)) = (
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                ) else {
                    continue;
                };
                stmt.execute(params![mw, pinyin, stage, usage, ex_zh, ex_vi])
                    .map_err(|e| format!("Failed to insert mw {mw}: {e}"))?;
            }
        }

        tx.commit()
            .map_err(|e| format!("Failed to commit mw seed: {e}"))?;
    }

    Ok(())
}
