use crate::models::ExamBundleInput;
use rusqlite::{params, Connection};
use std::collections::HashMap;

const HSK3_EXAM_JSON: &str = include_str!("../../../src/data/exam_hsk3_sample.json");

pub fn insert_exam_bundle(conn: &Connection, bundle: &ExamBundleInput) -> Result<usize, String> {
    let lvl = bundle.hsk_level.trim();
    if lvl.is_empty() {
        return Err("hsk_level không được để trống".to_string());
    }

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Failed to start exam tx: {e}"))?;

    // Replace existing exam data for this HSK level cleanly
    tx.execute("DELETE FROM exam_questions WHERE hsk_level = ?1", params![lvl])
        .map_err(|e| format!("Failed to clear old exam_questions: {e}"))?;
    tx.execute("DELETE FROM exam_passages WHERE hsk_level = ?1", params![lvl])
        .map_err(|e| format!("Failed to clear old exam_passages: {e}"))?;
    tx.execute("DELETE FROM exam_word_banks WHERE hsk_level = ?1", params![lvl])
        .map_err(|e| format!("Failed to clear old exam_word_banks: {e}"))?;

    let mut passage_ids: HashMap<String, i64> = HashMap::new();
    for p in &bundle.passages {
        tx.execute(
            "INSERT INTO exam_passages (hsk_level, title, content_zh, content_vi)
             VALUES (?1, ?2, ?3, ?4)",
            params![lvl, p.title, p.content_zh, p.content_vi],
        )
        .map_err(|e| format!("Failed to insert exam_passage: {e}"))?;
        passage_ids.insert(p.key.clone(), tx.last_insert_rowid());
    }

    let mut wb_ids: HashMap<String, i64> = HashMap::new();
    for wb in &bundle.word_banks {
        let words_json = serde_json::to_string(&wb.words)
            .map_err(|e| format!("Serialize word_bank error: {e}"))?;
        tx.execute(
            "INSERT INTO exam_word_banks (hsk_level, words_json) VALUES (?1, ?2)",
            params![lvl, words_json],
        )
        .map_err(|e| format!("Failed to insert exam_word_bank: {e}"))?;
        wb_ids.insert(wb.key.clone(), tx.last_insert_rowid());
    }

    let mut inserted = 0usize;
    for q in &bundle.questions {
        let passage_id = q
            .passage_key
            .as_ref()
            .and_then(|k| passage_ids.get(k).copied());
        let word_bank_id = q
            .word_bank_key
            .as_ref()
            .and_then(|k| wb_ids.get(k).copied());
        let options_json = serde_json::to_string(&q.options)
            .map_err(|e| format!("Serialize options error: {e}"))?;
        let req_kw_json = serde_json::to_string(&q.required_keywords)
            .map_err(|e| format!("Serialize keywords error: {e}"))?;

        tx.execute(
            "INSERT INTO exam_questions (
                hsk_level, test_number, part_code, order_index,
                passage_id, word_bank_id, image_path,
                prompt_zh, prompt_vi, options_json, correct_answer,
                required_keywords_json, sample_answer_zh, explanation_vi
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                lvl,
                q.test_number,
                q.part_code,
                q.order_index,
                passage_id,
                word_bank_id,
                q.image_path,
                q.prompt_zh,
                q.prompt_vi,
                options_json,
                q.correct_answer,
                req_kw_json,
                q.sample_answer_zh,
                q.explanation_vi,
            ],
        )
        .map_err(|e| format!("Failed to insert exam_question: {e}"))?;
        inserted += 1;
    }

    tx.commit()
        .map_err(|e| format!("Failed to commit exam bundle: {e}"))?;
    Ok(inserted)
}

pub fn seed_hsk3_exam(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM exam_questions WHERE hsk_level = '3'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    if count < 60 {
        let bundle: ExamBundleInput = serde_json::from_str(HSK3_EXAM_JSON)
            .map_err(|e| format!("Invalid embedded HSK3 exam JSON: {e}"))?;
        insert_exam_bundle(conn, &bundle)?;
    }

    Ok(())
}
