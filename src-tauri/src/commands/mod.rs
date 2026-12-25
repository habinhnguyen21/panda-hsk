use crate::db::seed_exam;
use crate::db::DbState;
use crate::models::{
    AdaptiveBatchPayload, AdaptiveWordItem, AudioCacheInfo, AudioImportResult, AudioLevelStat,
    AudioPayload, CharacterFamilyResponse, ConfusableItem, ConfusablePair, ConfusableQuickQuiz,
    DailyQuestState, DialogueItem, DialogueLine, ExamAnswerInput, ExamAttemptDetail,
    ExamAttemptQuestionSnapshot, ExamBundleInput, ExamImportResult, ExamPassage, ExamQuestion,
    ExamQuestionResult, ExamRubric, ExamSubmitResponse, ExamTestPayload, ExamWordBank,
    Hsk30MockExamPayload, Hsk30MockQuestion, ImportResult, ImportWordInput, LeaderboardSyncPayload, LessonSummary, LevelProgressState, LevelRoadmap, MarkModeCompletedResponse, MeasureQuizQuestion, MeasureWord, PandaProfile,
    PlacementSubmitResponse, QuickReviewCompleteResponse, QuickReviewSession, ReminderSettings,
    ReminderTriggerResult, RoadmapSummary, SprintBestRecord, SprintSaveResponse,
    StudyHeatmapResponse, StudyStats, HeatmapDay,
    SubmitTestResponse, TestQuestion, TranslationItem, UserProfile, VocabHubCounts, WeakWord,
    WeeklyLeaderboardEntry, WeeklyLeaderboardResponse, WeeklyPopupCheck, RecentExamAttempt, WordWithSrs,
};
use chrono::{Datelike, Duration, Local, NaiveDate, Utc, Weekday};
use rusqlite::{params, Connection, Row};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use tauri::{AppHandle, Manager, State};

const HSK_SPEC: &[(&str, &str, i64, i64, i64)] = &[
    ("1", "HSK 1", 300, 246, 100),
    ("2", "HSK 2", 500, 371, 100),
    ("3", "HSK 3", 1000, 655, 250),
    ("4", "HSK 4", 2000, 1096, 400),
    ("5", "HSK 5", 3600, 1527, 550),
    ("6", "HSK 6", 5400, 1940, 700),
    ("7-9", "HSK 7–9", 11000, 3088, 1200),
];

fn today_str() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn map_word_row(row: &Row<'_>) -> rusqlite::Result<WordWithSrs> {
    Ok(WordWithSrs {
        id: row.get(0)?,
        hsk_level: row.get(1)?,
        hanzi: row.get(2)?,
        pinyin: row.get(3)?,
        pinyin_plain: row.get(4)?,
        pinyin_tone_num: row.get(5)?,
        han_viet: row.get(6)?,
        part_of_speech: row.get(7)?,
        meaning_vi: row.get(8)?,
        measure_word: row.get(9)?,
        usage_note: row.get(10)?,
        example_zh: row.get(11)?,
        example_pinyin: row.get(12)?,
        example_vi: row.get(13)?,
        audio_word: row.get(14)?,
        audio_example: row.get(15)?,
        status: row.get(16)?,
        reps: row.get(17)?,
        lapses: row.get(18)?,
        read_due: row.get(19)?,
        accepted_answers: Vec::new(),
    })
}

fn ensure_today_stats(conn: &Connection, date: &str) -> Result<StudyStats, String> {
    conn.execute(
        "INSERT OR IGNORE INTO study_stats (date, reviewed_count, typing_attempts, typing_correct, streak)
         VALUES (?1, 0, 0, 0, 0)",
        params![date],
    )
    .map_err(|e| format!("Failed to ensure today stats: {e}"))?;

    conn.query_row(
        "SELECT date, reviewed_count, typing_attempts, typing_correct, streak
         FROM study_stats WHERE date = ?1",
        params![date],
        |row| {
            Ok(StudyStats {
                date: row.get(0)?,
                reviewed_count: row.get(1)?,
                typing_attempts: row.get(2)?,
                typing_correct: row.get(3)?,
                streak: row.get(4)?,
            })
        },
    )
    .map_err(|e| format!("Failed to read today stats: {e}"))
}

fn build_fts_query(raw: &str) -> String {
    let tokens: Vec<String> = raw
        .split_whitespace()
        .filter_map(|tok| {
            let cleaned: String = tok
                .chars()
                .filter(|c| !matches!(c, '"' | '\'' | '*' | '(' | ')' | ':' | '^' | '-'))
                .collect();
            if cleaned.is_empty() {
                None
            } else if cleaned.chars().any(|c| !c.is_ascii()) {
                // CJK or Vietnamese diacritics: wrap as phrase or token
                Some(format!("\"{cleaned}\""))
            } else {
                Some(format!("{cleaned}*"))
            }
        })
        .collect();
    tokens.join(" ")
}

#[tauri::command]
pub fn get_roadmap_summary(state: State<'_, DbState>) -> Result<RoadmapSummary, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let today = today_str();
    let now_iso = Utc::now().to_rfc3339();
    let stats = ensure_today_stats(&conn, &today)?;

    let total_words: i64 = conn
        .query_row("SELECT COUNT(*) FROM words", [], |r| r.get(0))
        .map_err(|e| format!("Count words error: {e}"))?;

    let mastered_words: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM srs_progress WHERE status = 'mastered'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| format!("Count mastered error: {e}"))?;

    let due_today: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM words w
             LEFT JOIN srs_progress s ON w.id = s.word_id
             WHERE s.word_id IS NULL OR s.read_due IS NULL OR s.read_due <= ?1",
            params![now_iso],
            |r| r.get(0),
        )
        .map_err(|e| format!("Count due error: {e}"))?;

    let mut levels = Vec::with_capacity(HSK_SPEC.len());
    for &(lvl, label, cum_words, rec_chars, hw_chars) in HSK_SPEC {
        let loaded: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM words WHERE hsk_level = ?1",
                params![lvl],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let mastered: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM words w
                 JOIN srs_progress s ON w.id = s.word_id
                 WHERE w.hsk_level = ?1 AND s.status = 'mastered'",
                params![lvl],
                |r| r.get(0),
            )
            .unwrap_or(0);

        levels.push(LevelRoadmap {
            level: lvl.to_string(),
            label: label.to_string(),
            cumulative_words: cum_words,
            recognition_chars: rec_chars,
            handwriting_chars: hw_chars,
            loaded_words: loaded,
            mastered_words: mastered,
        });
    }

    let typing_accuracy = if stats.typing_attempts > 0 {
        (stats.typing_correct as f64 / stats.typing_attempts as f64) * 100.0
    } else {
        100.0
    };

    Ok(RoadmapSummary {
        total_words,
        mastered_words,
        due_today,
        reviewed_today: stats.reviewed_count,
        typing_accuracy,
        typing_attempts: stats.typing_attempts,
        typing_correct: stats.typing_correct,
        streak: stats.streak,
        levels,
    })
}

#[tauri::command]
pub fn get_words_by_level(
    state: State<'_, DbState>,
    level: String,
) -> Result<Vec<WordWithSrs>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let trimmed = level.trim();

    let base_select = "
        SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
               w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
               w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
               COALESCE(s.status, 'new') AS status,
               COALESCE(s.reps, 0) AS reps,
               COALESCE(s.lapses, 0) AS lapses,
               s.read_due
        FROM words w
        LEFT JOIN srs_progress s ON w.id = s.word_id
    ";

    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
        let sql = format!("{base_select} ORDER BY w.id ASC");
        let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare error: {e}"))?;
        let rows = stmt
            .query_map([], map_word_row)
            .map_err(|e| format!("Query error: {e}"))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("Row error: {e}"))?);
        }
        Ok(out)
    } else {
        let sql = format!("{base_select} WHERE w.hsk_level = ?1 ORDER BY w.id ASC");
        let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare error: {e}"))?;
        let rows = stmt
            .query_map(params![trimmed], map_word_row)
            .map_err(|e| format!("Query error: {e}"))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("Row error: {e}"))?);
        }
        Ok(out)
    }
}

#[tauri::command]
pub fn search_words_fts(
    state: State<'_, DbState>,
    query: String,
    level: Option<String>,
    category: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<WordWithSrs>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let trimmed_q = query.trim();
    let lvl_filter = level
        .as_deref()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.eq_ignore_ascii_case("all"));
    let cat_filter = category
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty() && !c.eq_ignore_ascii_case("all"));
    let lim = limit.unwrap_or(60).clamp(1, 200);
    let off = offset.unwrap_or(0).max(0);

    if trimmed_q.is_empty() {
        let mut conds: Vec<String> = Vec::new();
        let mut vals: Vec<rusqlite::types::Value> = Vec::new();
        if let Some(lvl) = lvl_filter {
            conds.push(format!("w.hsk_level = ?{}", vals.len() + 1));
            vals.push(lvl.to_string().into());
        }
        if let Some(cat) = cat_filter {
            conds.push(format!("COALESCE(w.category, 'chung') = ?{}", vals.len() + 1));
            vals.push(cat.to_string().into());
        }
        let where_sql = if conds.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conds.join(" AND "))
        };
        let lim_idx = vals.len() + 1;
        let off_idx = vals.len() + 2;
        vals.push(lim.into());
        vals.push(off.into());

        let sql = format!(
            "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                    w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                    w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                    COALESCE(s.status, 'new') AS status,
                    COALESCE(s.reps, 0) AS reps,
                    COALESCE(s.lapses, 0) AS lapses,
                    s.read_due
             FROM words w
             LEFT JOIN srs_progress s ON w.id = s.word_id
             {where_sql}
             ORDER BY w.id ASC
             LIMIT ?{lim_idx} OFFSET ?{off_idx}"
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare error: {e}"))?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(vals), map_word_row)
            .map_err(|e| format!("Query error: {e}"))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("Row error: {e}"))?);
        }
        return Ok(out);
    }

    let fts_expr = build_fts_query(trimmed_q);
    if fts_expr.is_empty() {
        return Ok(Vec::new());
    }

    let mut conds = vec!["words_fts MATCH ?1".to_string()];
    let mut vals: Vec<rusqlite::types::Value> = vec![fts_expr.into()];
    if let Some(lvl) = lvl_filter {
        conds.push(format!("w.hsk_level = ?{}", vals.len() + 1));
        vals.push(lvl.to_string().into());
    }
    if let Some(cat) = cat_filter {
        conds.push(format!("COALESCE(w.category, 'chung') = ?{}", vals.len() + 1));
        vals.push(cat.to_string().into());
    }

    let sql = format!(
        "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                COALESCE(s.status, 'new') AS status,
                COALESCE(s.reps, 0) AS reps,
                COALESCE(s.lapses, 0) AS lapses,
                s.read_due
         FROM words_fts f
         JOIN words w ON w.id = f.rowid
         LEFT JOIN srs_progress s ON w.id = s.word_id
         WHERE {}
         ORDER BY bm25(words_fts), w.id ASC
         LIMIT 200",
        conds.join(" AND ")
    );

    let mut stmt = conn.prepare(&sql).map_err(|e| format!("FTS prepare error: {e}"))?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(vals), map_word_row)
        .map_err(|e| format!("FTS query error: {e}"))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| format!("Row error: {e}"))?);
    }

    // Fallback LIKE match for partial CJK substrings if FTS returns empty
    if out.is_empty() {
        let like_pattern = format!("%{trimmed_q}%");
        let fallback_sql = if lvl_filter.is_some() {
            "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                    w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                    w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                    COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
             FROM words w
             LEFT JOIN srs_progress s ON w.id = s.word_id
             WHERE w.hsk_level = ?2 AND (w.hanzi LIKE ?1 OR w.pinyin_plain LIKE ?1 OR w.han_viet LIKE ?1 OR w.meaning_vi LIKE ?1)
             LIMIT 200"
        } else {
            "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                    w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                    w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                    COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
             FROM words w
             LEFT JOIN srs_progress s ON w.id = s.word_id
             WHERE (w.hanzi LIKE ?1 OR w.pinyin_plain LIKE ?1 OR w.han_viet LIKE ?1 OR w.meaning_vi LIKE ?1)
             LIMIT 200"
        };

        let mut stmt = conn
            .prepare(fallback_sql)
            .map_err(|e| format!("Fallback prepare error: {e}"))?;
        if let Some(lvl) = lvl_filter {
            let rows = stmt
                .query_map(params![like_pattern, lvl], map_word_row)
                .map_err(|e| format!("Fallback query error: {e}"))?;
            for r in rows {
                out.push(r.map_err(|e| format!("Row error: {e}"))?);
            }
        } else {
            let rows = stmt
                .query_map(params![like_pattern], map_word_row)
                .map_err(|e| format!("Fallback query error: {e}"))?;
            for r in rows {
                out.push(r.map_err(|e| format!("Row error: {e}"))?);
            }
        }
    }

    Ok(out)
}

#[tauri::command]
pub fn get_measure_words(
    state: State<'_, DbState>,
    stage: Option<String>,
    query: Option<String>,
) -> Result<Vec<MeasureWord>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let stage_clean = stage
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"));
    let q_clean = query
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let mut sql = String::from(
        "SELECT id, mw, pinyin, stage, usage_note, example_zh, example_vi FROM measure_words WHERE 1=1",
    );
    let mut params_vec: Vec<String> = Vec::new();

    if let Some(st) = stage_clean {
        params_vec.push(st.to_string());
        sql.push_str(&format!(" AND stage = ?{}", params_vec.len()));
    }

    if let Some(q) = q_clean {
        let like = format!("%{q}%");
        params_vec.push(like);
        let idx = params_vec.len();
        sql.push_str(&format!(
            " AND (mw LIKE ?{idx} OR pinyin LIKE ?{idx} OR usage_note LIKE ?{idx} OR example_zh LIKE ?{idx} OR example_vi LIKE ?{idx})"
        ));
    }

    sql.push_str(" ORDER BY id ASC");

    let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare MW error: {e}"))?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(params_vec.iter()), |row| {
            Ok(MeasureWord {
                id: row.get(0)?,
                mw: row.get(1)?,
                pinyin: row.get(2)?,
                stage: row.get(3)?,
                usage_note: row.get(4)?,
                example_zh: row.get(5)?,
                example_vi: row.get(6)?,
            })
        })
        .map_err(|e| format!("Query MW error: {e}"))?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| format!("MW row error: {e}"))?);
    }
    Ok(out)
}

fn award_bamboo_leaves(_conn: &Connection, _amount: i64) {
    // Hệ thống điểm lá tre đã được gỡ bỏ theo yêu cầu thiết kế mới.
}

fn record_word_error(conn: &Connection, word_id: i64, source: &str) {
    let now_iso = Utc::now().to_rfc3339();
    let _ = conn.execute(
        "INSERT INTO srs_progress (word_id, error_count, last_error_at, last_error_source, updated_at)
         VALUES (?1, 1, ?2, ?3, ?2)
         ON CONFLICT(word_id) DO UPDATE SET
             error_count = COALESCE(srs_progress.error_count, 0) + 1,
             last_error_at = excluded.last_error_at,
             last_error_source = excluded.last_error_source,
             updated_at = excluded.updated_at",
        params![word_id, now_iso, source],
    );
}

#[tauri::command]
pub fn rate_word(
    state: State<'_, DbState>,
    word_id: i64,
    rating: String,
) -> Result<StudyStats, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let now = Utc::now();
    let now_iso = now.to_rfc3339();
    let today = today_str();

    let (mut stability, mut difficulty, mut reps, mut lapses, _status): (
        f64,
        f64,
        i64,
        i64,
        String,
    ) = conn
        .query_row(
            "SELECT read_stability, read_difficulty, reps, lapses, status
             FROM srs_progress WHERE word_id = ?1",
            params![word_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .unwrap_or((1.0, 5.0, 0, 0, "new".to_string()));

    let r_lower = rating.trim().to_lowercase();
    let (next_status, days_offset): (&str, i64) = match r_lower.as_str() {
        "again" => {
            lapses += 1;
            stability = (stability * 0.5).max(0.5);
            difficulty = (difficulty + 1.0).min(10.0);
            ("learning", 0)
        }
        "hard" => {
            reps += 1;
            stability = (stability * 1.2).max(1.0);
            difficulty = (difficulty + 0.3).min(10.0);
            ("learning", 1)
        }
        "good" => {
            reps += 1;
            let interval = match reps {
                1 => 4,
                2 => 9,
                3 => 21,
                _ => 45,
            };
            stability = interval as f64;
            let next_st = if reps >= 3 { "mastered" } else { "review" };
            (next_st, interval)
        }
        "easy" => {
            reps += 1;
            let interval = match reps {
                1 => 9,
                2 => 21,
                _ => 45,
            };
            stability = interval as f64;
            difficulty = (difficulty - 0.5).max(1.0);
            ("mastered", interval)
        }
        _ => return Err(format!("Invalid rating: {rating}")),
    };

    let due_iso = (now + Duration::days(days_offset)).to_rfc3339();

    conn.execute(
        "INSERT INTO srs_progress (
            word_id, read_stability, read_difficulty, read_due,
            reps, lapses, last_rating, status, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        ON CONFLICT(word_id) DO UPDATE SET
            read_stability = excluded.read_stability,
            read_difficulty = excluded.read_difficulty,
            read_due = excluded.read_due,
            reps = excluded.reps,
            lapses = excluded.lapses,
            last_rating = excluded.last_rating,
            status = excluded.status,
            updated_at = excluded.updated_at",
        params![
            word_id,
            stability,
            difficulty,
            due_iso,
            reps,
            lapses,
            r_lower,
            next_status,
            now_iso
        ],
    )
    .map_err(|e| format!("Failed to update srs_progress: {e}"))?;

    ensure_today_stats(&conn, &today)?;
    if r_lower == "again" {
        record_word_error(&conn, word_id, "flashcard");
    }
    conn.execute(
        "UPDATE study_stats SET reviewed_count = reviewed_count + 1 WHERE date = ?1",
        params![today],
    )
    .map_err(|e| format!("Failed to increment reviewed_count: {e}"))?;

    crate::points::award_srs_word_point(&conn, &today, word_id);
    award_bamboo_leaves(&conn, 2);
    let stats = ensure_today_stats(&conn, &today)?;
    if stats.reviewed_count >= 10 {
        let already_bonused: String = conn
            .query_row(
                "SELECT COALESCE(daily_bonus_date, '') FROM panda_profile WHERE id = 1",
                [],
                |r| r.get(0),
            )
            .unwrap_or_default();
        if already_bonused != today {
            award_bamboo_leaves(&conn, 15);
            let _ = conn.execute(
                "UPDATE panda_profile SET daily_bonus_date = ?1 WHERE id = 1",
                params![today],
            );
        }
    }

    Ok(stats)
}


#[tauri::command]
pub fn record_typing_result(
    state: State<'_, DbState>,
    word_id: i64,
    is_correct: bool,
) -> Result<StudyStats, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let now = Utc::now();
    let now_iso = now.to_rfc3339();
    let today = today_str();

    let (mut type_stab, mut type_diff): (f64, f64) = conn
        .query_row(
            "SELECT type_stability, type_difficulty FROM srs_progress WHERE word_id = ?1",
            params![word_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap_or((1.0, 5.0));

    if is_correct {
        type_stab = (type_stab * 2.0).max(2.0);
        type_diff = (type_diff - 0.2).max(1.0);
    } else {
        type_stab = (type_stab * 0.6).max(0.5);
        type_diff = (type_diff + 0.5).min(10.0);
    }
    let type_due = (now + Duration::days(type_stab.round() as i64)).to_rfc3339();

    conn.execute(
        "INSERT INTO srs_progress (
            word_id, type_stability, type_difficulty, type_due, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5)
        ON CONFLICT(word_id) DO UPDATE SET
            type_stability = excluded.type_stability,
            type_difficulty = excluded.type_difficulty,
            type_due = excluded.type_due,
            updated_at = excluded.updated_at",
        params![word_id, type_stab, type_diff, type_due, now_iso],
    )
    .map_err(|e| format!("Failed to update typing SRS: {e}"))?;

    ensure_today_stats(&conn, &today)?;
    if !is_correct {
        record_word_error(&conn, word_id, "typing");
    }
    if is_correct {
        conn.execute(
            "UPDATE study_stats
             SET typing_attempts = typing_attempts + 1,
                 typing_correct = typing_correct + 1,
                 streak = streak + 1
             WHERE date = ?1",
            params![today],
        )
    } else {
        conn.execute(
            "UPDATE study_stats
             SET typing_attempts = typing_attempts + 1,
                 streak = 0
             WHERE date = ?1",
            params![today],
        )
    }
    .map_err(|e| format!("Failed to update typing stats: {e}"))?;

    let stats = ensure_today_stats(&conn, &today)?;
    if is_correct {
        crate::points::award_srs_word_point(&conn, &today, word_id);
        award_bamboo_leaves(&conn, 2);
        if stats.streak > 0 && stats.streak % 5 == 0 {
            award_bamboo_leaves(&conn, 5);
        }
    }
    Ok(stats)
}


#[tauri::command]
pub fn import_words_json(state: State<'_, DbState>, path: String) -> Result<ImportResult, String> {
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("Cannot read JSON file: {e}"))?;

    let items: Vec<ImportWordInput> = if let Ok(arr) = serde_json::from_str::<Vec<ImportWordInput>>(&raw) {
        arr
    } else {
        #[derive(serde::Deserialize)]
        struct Wrapper {
            words: Vec<ImportWordInput>,
        }
        let w: Wrapper = serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid JSON format (expected array or {{words: [...]}}): {e}"))?;
        w.words
    };

    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Failed to start import tx: {e}"))?;

    let mut imported = 0usize;
    let mut skipped = 0usize;

    for item in items {
        if item.hanzi.trim().is_empty() || item.meaning_vi.trim().is_empty() {
            skipped += 1;
            continue;
        }
        let pinyin_plain = if item.pinyin_plain.trim().is_empty() {
            item.pinyin.clone()
        } else {
            item.pinyin_plain.clone()
        };

        let affected = tx
            .execute(
                "INSERT OR IGNORE INTO words (
                    hsk_level, hanzi, pinyin, pinyin_plain, pinyin_tone_num,
                    han_viet, part_of_speech, meaning_vi, measure_word,
                    usage_note, example_zh, example_pinyin, example_vi,
                    audio_word, audio_example
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                params![
                    item.hsk_level,
                    item.hanzi,
                    item.pinyin,
                    pinyin_plain,
                    item.pinyin_tone_num,
                    item.han_viet,
                    item.part_of_speech,
                    item.meaning_vi,
                    item.measure_word,
                    item.usage_note,
                    item.example_zh,
                    item.example_pinyin,
                    item.example_vi,
                    item.audio_word,
                    item.audio_example,
                ],
            )
            .map_err(|e| format!("Import insert error: {e}"))?;

        if affected > 0 {
            imported += 1;
        } else {
            skipped += 1;
        }
    }

    tx.commit()
        .map_err(|e| format!("Failed to commit import tx: {e}"))?;

    Ok(ImportResult { imported, skipped })
}

fn resolve_audio_cache_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Unable to resolve app data dir: {e}"))?
        .join("audio_cache");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Unable to create audio_cache dir: {e}"))?;
    Ok(dir)
}

fn is_audio_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("mp3" | "opus" | "ogg" | "wav")
    )
}

fn mime_for_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("opus") => "audio/ogg; codecs=opus",
        Some("ogg") => "audio/ogg",
        Some("wav") => "audio/wav",
        _ => "audio/mpeg",
    }
}

fn sanitize_rel_path(rel: &str) -> Result<PathBuf, String> {
    let trimmed = rel.trim().trim_start_matches(['/', '\\']);
    if trimmed.is_empty() {
        return Err("Empty audio path".to_string());
    }
    let mut out = PathBuf::new();
    for comp in Path::new(trimmed).components() {
        match comp {
            Component::Normal(p) => out.push(p),
            _ => return Err("Invalid relative audio path".to_string()),
        }
    }
    Ok(out)
}

fn scan_audio_dir(root: &Path, prefix: &str, map: &mut BTreeMap<String, (usize, u64)>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let folder_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("other")
                .to_string();
            let next_prefix = if prefix.is_empty() {
                folder_name
            } else {
                prefix.to_string()
            };
            scan_audio_dir(&path, &next_prefix, map);
        } else if is_audio_file(&path) {
            if let Ok(meta) = entry.metadata() {
                let key = if prefix.is_empty() {
                    "khac".to_string()
                } else {
                    prefix.to_string()
                };
                let entry_stat = map.entry(key).or_insert((0, 0));
                entry_stat.0 += 1;
                entry_stat.1 += meta.len();
            }
        }
    }
}

#[tauri::command]
pub fn get_audio_cache_info(app: AppHandle) -> Result<AudioCacheInfo, String> {
    let cache_dir = resolve_audio_cache_dir(&app)?;
    let mut map = BTreeMap::new();
    scan_audio_dir(&cache_dir, "", &mut map);

    let mut total_bytes = 0u64;
    let mut file_count = 0usize;
    let levels = map
        .into_iter()
        .map(|(level, (cnt, bytes))| {
            file_count += cnt;
            total_bytes += bytes;
            AudioLevelStat {
                level,
                file_count: cnt,
                total_bytes: bytes,
            }
        })
        .collect();

    Ok(AudioCacheInfo {
        cache_dir: cache_dir.to_string_lossy().to_string(),
        total_bytes,
        file_count,
        levels,
    })
}

#[tauri::command]
pub fn read_cached_audio(
    app: AppHandle,
    relative_path: String,
) -> Result<Option<AudioPayload>, String> {
    let cache_dir = resolve_audio_cache_dir(&app)?;
    let rel = sanitize_rel_path(&relative_path)?;
    let candidate = cache_dir.join(&rel);

    // Prefer exact path; if .mp3 missing, also check .opus (from nen_opus.py)
    let resolved = if candidate.exists() && candidate.metadata().map(|m| m.len() > 100).unwrap_or(false) {
        Some(candidate)
    } else {
        let opus_alt = candidate.with_extension("opus");
        if opus_alt.exists() && opus_alt.metadata().map(|m| m.len() > 80).unwrap_or(false) {
            Some(opus_alt)
        } else {
            None
        }
    };

    let Some(file_path) = resolved else {
        return Ok(None);
    };

    let bytes = std::fs::read(&file_path).map_err(|e| format!("Failed to read audio: {e}"))?;
    Ok(Some(AudioPayload {
        mime: mime_for_path(&file_path).to_string(),
        bytes,
    }))
}

fn copy_audio_recursive(src: &Path, dst_root: &Path, copied: &mut usize, bytes: &mut u64) -> Result<(), String> {
    let entries = std::fs::read_dir(src).map_err(|e| format!("Cannot read folder {}: {e}", src.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().unwrap_or_default();
            copy_audio_recursive(&path, &dst_root.join(name), copied, bytes)?;
        } else if is_audio_file(&path) {
            std::fs::create_dir_all(dst_root)
                .map_err(|e| format!("Cannot create cache folder {}: {e}", dst_root.display()))?;
            let fname = path.file_name().unwrap_or_default();
            let target = dst_root.join(fname);
            let len = std::fs::copy(&path, &target)
                .map_err(|e| format!("Failed to copy {}: {e}", path.display()))?;
            *copied += 1;
            *bytes += len;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn import_audio_pack(
    app: AppHandle,
    source_dir: String,
    level: Option<String>,
) -> Result<AudioImportResult, String> {
    let src = PathBuf::from(source_dir.trim());
    if !src.exists() || !src.is_dir() {
        return Err("Thư mục gói audio không tồn tại.".to_string());
    }
    let cache_dir = resolve_audio_cache_dir(&app)?;
    let lvl_clean = level
        .as_deref()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.eq_ignore_ascii_case("all"));

    let target_dir = if let Some(lvl) = lvl_clean {
        let folder_name = if lvl.starts_with("hsk_") {
            lvl.to_string()
        } else {
            format!("hsk_{lvl}")
        };
        cache_dir.join(folder_name)
    } else {
        cache_dir
    };

    let mut copied_files = 0usize;
    let mut total_bytes = 0u64;
    copy_audio_recursive(&src, &target_dir, &mut copied_files, &mut total_bytes)?;

    Ok(AudioImportResult {
        copied_files,
        total_bytes,
        level: lvl_clean.unwrap_or("all").to_string(),
    })
}

#[tauri::command]
pub fn clear_audio_cache(
    app: AppHandle,
    level: Option<String>,
) -> Result<AudioCacheInfo, String> {
    let cache_dir = resolve_audio_cache_dir(&app)?;
    let lvl_clean = level
        .as_deref()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.eq_ignore_ascii_case("all"));

    if let Some(lvl) = lvl_clean {
        let folder_name = if lvl.starts_with("hsk_") {
            lvl.to_string()
        } else {
            format!("hsk_{lvl}")
        };
        let target = cache_dir.join(folder_name);
        if target.exists() {
            std::fs::remove_dir_all(&target)
                .map_err(|e| format!("Failed to clear audio level cache: {e}"))?;
        }
    } else {
        if cache_dir.exists() {
            std::fs::remove_dir_all(&cache_dir)
                .map_err(|e| format!("Failed to clear audio cache: {e}"))?;
        }
        std::fs::create_dir_all(&cache_dir)
            .map_err(|e| format!("Failed to recreate audio cache: {e}"))?;
    }

    get_audio_cache_info(app)
}

fn fnv1a_hex(input: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in input.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn url_encode_utf8(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 3);
    for b in input.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[tauri::command]
pub fn get_or_fetch_tts(app: AppHandle, text: String) -> Result<Option<AudioPayload>, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    let tts_dir = resolve_audio_cache_dir(&app)?.join("tts");
    std::fs::create_dir_all(&tts_dir).map_err(|e| format!("Failed to create tts cache dir: {e}"))?;

    let file_name = format!("{}.mp3", fnv1a_hex(trimmed));
    let target = tts_dir.join(&file_name);

    if target.exists() {
        if target.metadata().map(|m| m.len() > 100).unwrap_or(false) {
            if let Ok(bytes) = std::fs::read(&target) {
                if !bytes.starts_with(b"<") {
                    return Ok(Some(AudioPayload {
                        mime: "audio/mpeg".to_string(),
                        bytes,
                    }));
                }
            }
        }
        let _ = std::fs::remove_file(&target);
    }

    let tmp = tts_dir.join(format!("{file_name}.tmp"));
    let encoded = url_encode_utf8(trimmed);
    let urls = [
        format!(
            "https://translate.google.com/translate_tts?ie=UTF-8&tl=zh-CN&client=tw-ob&q={encoded}"
        ),
        format!("https://dict.youdao.com/dictvoice?audio={encoded}&le=zh"),
    ];

    for url in &urls {
        let _ = std::fs::remove_file(&tmp);
        let mut cmd = std::process::Command::new("curl.exe");
        cmd.args([
            "-s",
            "-L",
            "--max-time",
            "8",
            "-A",
            "Mozilla/5.0",
            "-o",
            &tmp.to_string_lossy(),
            url,
        ]);

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        match cmd.status() {
            Ok(st) if st.success() && tmp.exists() => {
                if tmp.metadata().map(|m| m.len() > 100).unwrap_or(false) {
                    if let Ok(bytes) = std::fs::read(&tmp) {
                        if !bytes.starts_with(b"<") {
                            let _ = std::fs::remove_file(&target);
                            let _ = std::fs::rename(&tmp, &target);
                            return Ok(Some(AudioPayload {
                                mime: "audio/mpeg".to_string(),
                                bytes,
                            }));
                        }
                    }
                }
            }
            Ok(st) => {
                eprintln!("[TTS] curl exited with {st} for {url}");
            }
            Err(e) => {
                eprintln!("[TTS] failed to spawn curl.exe: {e}");
            }
        }
    }

    let _ = std::fs::remove_file(&tmp);
    Ok(None)
}

const LEVEL_ORDER: &[&str] = &["1", "2", "3", "4", "5", "6", "7-9"];

fn next_hsk_level(cur: &str) -> Option<String> {
    let idx = LEVEL_ORDER.iter().position(|&l| l == cur)?;
    LEVEL_ORDER.get(idx + 1).map(|s| s.to_string())
}

fn read_all_progress(conn: &Connection) -> Result<Vec<LevelProgressState>, String> {
    let mut out = Vec::with_capacity(LEVEL_ORDER.len());
    for &lvl in LEVEL_ORDER {
        let exam_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM exam_questions WHERE hsk_level = ?1",
                params![lvl],
                |r| r.get(0),
            )
            .unwrap_or(0);

        let total_words_in_level: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM words WHERE hsk_level = ?1",
                params![lvl],
                |r| r.get(0),
            )
            .unwrap_or(0);

        let studied_words_in_level: i64 = conn
            .query_row(
                "SELECT COUNT(*)
                 FROM words w
                 JOIN srs_progress s ON s.word_id = w.id
                 WHERE w.hsk_level = ?1
                   AND (COALESCE(s.reps, 0) >= 1 OR COALESCE(s.status, 'new') != 'new')",
                params![lvl],
                |r| r.get(0),
            )
            .unwrap_or(0);

        let studied_percent = if total_words_in_level > 0 {
            ((studied_words_in_level as f64 / total_words_in_level as f64) * 1000.0).round() / 10.0
        } else {
            0.0
        };
        let test3_vocab_threshold: i64 = match lvl {
            "4" | "5" | "6" | "7-9" => 70,
            _ => 0,
        };
        let test3_unlocked_by_vocab =
            test3_vocab_threshold == 0 || studied_percent >= test3_vocab_threshold as f64;
        let test3_sprint_threshold: i64 = match lvl {
            "1" | "2" => 10,
            _ => 12,
        };

        let row = conn
            .query_row(
                "SELECT hsk_level, is_unlocked, test1_best_score, test1_passed,
                        test2_best_score, test2_passed, test3_best_score, test3_passed,
                        unlocked_at, COALESCE(sprint_best, 0), COALESCE(sprint_passed, 0),
                        COALESCE(dictation_passed, 0), COALESCE(measure_quiz_passed, 0),
                        COALESCE(picture_quiz_passed, 0), COALESCE(test3_ready_notified, 0)
                 FROM level_progress WHERE hsk_level = ?1",
                params![lvl],
                |r| {
                    Ok(LevelProgressState {
                        hsk_level: r.get(0)?,
                        is_unlocked: r.get::<_, i64>(1)? != 0,
                        test1_best_score: r.get(2)?,
                        test1_passed: r.get::<_, i64>(3)? != 0,
                        test2_best_score: r.get(4)?,
                        test2_passed: r.get::<_, i64>(5)? != 0,
                        test3_best_score: r.get(6)?,
                        test3_passed: r.get::<_, i64>(7)? != 0,
                        unlocked_at: r.get(8)?,
                        exam_question_count: exam_count,
                        total_words_in_level,
                        studied_words_in_level,
                        studied_percent,
                        test3_vocab_threshold,
                        test3_unlocked_by_vocab,
                        sprint_best: r.get(9)?,
                        sprint_passed: r.get::<_, i64>(10)? != 0,
                        test3_sprint_threshold,
                        dictation_passed: r.get::<_, i64>(11)? != 0,
                        measure_quiz_passed: r.get::<_, i64>(12)? != 0,
                        picture_quiz_passed: r.get::<_, i64>(13)? != 0,
                        test3_ready_notified: r.get::<_, i64>(14)? != 0,
                    })
                },
            )
            .unwrap_or(LevelProgressState {
                hsk_level: lvl.to_string(),
                is_unlocked: lvl == "1",
                test1_best_score: 0.0,
                test1_passed: false,
                test2_best_score: 0.0,
                test2_passed: false,
                test3_best_score: 0.0,
                test3_passed: false,
                unlocked_at: None,
                exam_question_count: exam_count,
                total_words_in_level,
                studied_words_in_level,
                studied_percent,
                test3_vocab_threshold,
                test3_unlocked_by_vocab,
                sprint_best: 0,
                sprint_passed: false,
                test3_sprint_threshold,
                dictation_passed: false,
                measure_quiz_passed: false,
                picture_quiz_passed: false,
                test3_ready_notified: false,
            });
        out.push(row);
    }
    Ok(out)
}

fn shuffle_vec<T>(items: &mut [T], seed_extra: u64) {
    let mut state = (Utc::now().timestamp_micros() as u64) ^ seed_extra ^ 0x9e3779b97f4a7c15;
    for i in (1..items.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let j = (state as usize) % (i + 1);
        items.swap(i, j);
    }
}

#[tauri::command]
pub fn get_progression_state(state: State<'_, DbState>) -> Result<Vec<LevelProgressState>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    read_all_progress(&conn)
}

#[tauri::command]
pub fn generate_level_test(
    state: State<'_, DbState>,
    hsk_level: String,
    test_number: i32,
) -> Result<Vec<TestQuestion>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();

    let query_words = |target_lvl: &str, lim: i64| -> Result<Vec<WordWithSrs>, String> {
        let mut stmt = conn
            .prepare(
                "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                        w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                        w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                        COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
                 FROM words w
                 LEFT JOIN srs_progress s ON w.id = s.word_id
                 WHERE w.hsk_level = ?1
                 ORDER BY RANDOM()
                 LIMIT ?2",
            )
            .map_err(|e| format!("Prepare test words error: {e}"))?;
        let rows = stmt
            .query_map(params![target_lvl, lim], map_word_row)
            .map_err(|e| format!("Query test words error: {e}"))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("Row error: {e}"))?);
        }
        Ok(out)
    };

    let pool = query_words(lvl, 60)?;
    if pool.len() < 4 {
        return Err(format!("Không đủ từ ở cấp HSK {lvl} để tạo bài test."));
    }

    let mut questions = Vec::new();

    match test_number {
        1 => {
            // Bài test 1: Nhận diện & Thanh điệu (10 câu: meaning_mc, audio_mc, pinyin_mc)
            let target_count = 10.min(pool.len());
            for (idx, w) in pool.iter().take(target_count).enumerate() {
                let mut distractors: Vec<&WordWithSrs> = pool
                    .iter()
                    .filter(|o| o.id != w.id && o.hanzi != w.hanzi)
                    .collect();
                shuffle_vec(&mut distractors, idx as u64 + 11);
                let d3: Vec<&WordWithSrs> = distractors.into_iter().take(3).collect();

                let mode_idx = idx % 3;
                if mode_idx == 0 {
                    let mut opts = vec![w.meaning_vi.clone()];
                    for d in d3 {
                        if !opts.contains(&d.meaning_vi) {
                            opts.push(d.meaning_vi.clone());
                        }
                    }
                    shuffle_vec(&mut opts, idx as u64 + 101);
                    questions.push(TestQuestion {
                        id: w.id,
                        kind: "meaning_mc".to_string(),
                        prompt: "Chọn nghĩa tiếng Việt đúng của từ sau:".to_string(),
                        prompt_sub: w.part_of_speech.clone(),
                        hanzi: w.hanzi.clone(),
                        pinyin: w.pinyin.clone(),
                        pinyin_tone_num: w.pinyin_tone_num.clone(),
                        audio_word: w.audio_word.clone(),
                        options: opts,
                        correct_answer: w.meaning_vi.clone(),
                        explanation: format!("{} ({}) = {}", w.hanzi, w.pinyin, w.meaning_vi),
                    });
                } else if mode_idx == 1 {
                    let mut opts = vec![w.hanzi.clone()];
                    for d in d3 {
                        if !opts.contains(&d.hanzi) {
                            opts.push(d.hanzi.clone());
                        }
                    }
                    shuffle_vec(&mut opts, idx as u64 + 202);
                    questions.push(TestQuestion {
                        id: w.id,
                        kind: "audio_mc".to_string(),
                        prompt: "Nghe phát âm và chọn đúng chữ Hán:".to_string(),
                        prompt_sub: format!("Nghĩa: {}", w.meaning_vi),
                        hanzi: w.hanzi.clone(),
                        pinyin: w.pinyin.clone(),
                        pinyin_tone_num: w.pinyin_tone_num.clone(),
                        audio_word: w.audio_word.clone(),
                        options: opts,
                        correct_answer: w.hanzi.clone(),
                        explanation: format!("{} ({}) = {}", w.hanzi, w.pinyin, w.meaning_vi),
                    });
                } else {
                    let mut opts = vec![w.pinyin.clone()];
                    for d in d3 {
                        if !opts.contains(&d.pinyin) {
                            opts.push(d.pinyin.clone());
                        }
                    }
                    shuffle_vec(&mut opts, idx as u64 + 303);
                    questions.push(TestQuestion {
                        id: w.id,
                        kind: "pinyin_mc".to_string(),
                        prompt: "Chọn Pinyin & thanh điệu đúng cho chữ Hán sau:".to_string(),
                        prompt_sub: format!("Nghĩa: {}", w.meaning_vi),
                        hanzi: w.hanzi.clone(),
                        pinyin: w.pinyin.clone(),
                        pinyin_tone_num: w.pinyin_tone_num.clone(),
                        audio_word: w.audio_word.clone(),
                        options: opts,
                        correct_answer: w.pinyin.clone(),
                        explanation: format!("{} đọc là {}", w.hanzi, w.pinyin),
                    });
                }
            }
        }
        2 => {
            // Bài test 2: Lượng từ & Ngữ cảnh (10 câu: trộn 75% cấp hiện tại + 25% cấp trước)
            let mut combined = pool.iter().take(8).cloned().collect::<Vec<_>>();
            if let Some(cur_pos) = LEVEL_ORDER.iter().position(|&l| l == lvl) {
                if cur_pos > 0 {
                    let prev_lvl = LEVEL_ORDER[cur_pos - 1];
                    let prev_words = query_words(prev_lvl, 3)?;
                    combined.extend(prev_words.into_iter().take(2));
                }
            }
            shuffle_vec(&mut combined, 777);

            // Lấy thêm lượng từ để sinh câu hỏi lượng từ
            let mut mw_stmt = conn
                .prepare("SELECT mw, pinyin, usage_note, example_zh, example_vi FROM measure_words ORDER BY RANDOM() LIMIT 12")
                .map_err(|e| format!("MW prepare error: {e}"))?;
            let mw_rows: Vec<(String, String, String, String, String)> = mw_stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
                .map_err(|e| format!("MW query error: {e}"))?
                .filter_map(Result::ok)
                .collect();

            for (idx, w) in combined.iter().take(10).enumerate() {
                if idx < 3 && idx < mw_rows.len() {
                    let (mw, mw_py, mw_note, mw_ex_zh, mw_ex_vi) = &mw_rows[idx];
                    let mut opts = vec![mw.clone()];
                    for (other_mw, _, _, _, _) in &mw_rows {
                        if other_mw != mw && !opts.contains(other_mw) && opts.len() < 4 {
                            opts.push(other_mw.clone());
                        }
                    }
                    shuffle_vec(&mut opts, idx as u64 + 404);
                    questions.push(TestQuestion {
                        id: 90000 + idx as i64,
                        kind: "cloze_mc".to_string(),
                        prompt: format!("Chọn lượng từ phù hợp với mô tả: {mw_note}"),
                        prompt_sub: format!("Ví dụ: {} ({})", mw_ex_zh.replace(mw, "___"), mw_ex_vi),
                        hanzi: mw.clone(),
                        pinyin: mw_py.clone(),
                        pinyin_tone_num: String::new(),
                        audio_word: String::new(),
                        options: opts,
                        correct_answer: mw.clone(),
                        explanation: format!("Lượng từ {} ({}): {}", mw, mw_py, mw_ex_zh),
                    });
                } else {
                    let mut distractors: Vec<&WordWithSrs> = pool
                        .iter()
                        .filter(|o| o.id != w.id && o.hanzi != w.hanzi)
                        .collect();
                    shuffle_vec(&mut distractors, idx as u64 + 505);
                    let mut opts = vec![w.hanzi.clone()];
                    for d in distractors.into_iter().take(3) {
                        if !opts.contains(&d.hanzi) {
                            opts.push(d.hanzi.clone());
                        }
                    }
                    shuffle_vec(&mut opts, idx as u64 + 606);

                    let pos_label = if w.part_of_speech.is_empty() {
                        "Từ vựng".to_string()
                    } else {
                        w.part_of_speech.clone()
                    };
                    let prompt = if !w.example_zh.is_empty() && w.example_zh.contains(&w.hanzi) {
                        format!("Điền từ đúng vào chỗ trống: {}", w.example_zh.replace(&w.hanzi, "（ ____ ）"))
                    } else {
                        format!("Chọn từ tiếng Trung ({pos_label}) mang nghĩa: \"{}\"", w.meaning_vi)
                    };

                    questions.push(TestQuestion {
                        id: w.id,
                        kind: "usage_mc".to_string(),
                        prompt,
                        prompt_sub: format!("HSK {} • Pinyin gợi ý: {}", w.hsk_level, w.pinyin),
                        hanzi: w.hanzi.clone(),
                        pinyin: w.pinyin.clone(),
                        pinyin_tone_num: w.pinyin_tone_num.clone(),
                        audio_word: w.audio_word.clone(),
                        options: opts,
                        correct_answer: w.hanzi.clone(),
                        explanation: format!("{} ({}) — {}", w.hanzi, w.pinyin, w.meaning_vi),
                    });
                }
            }
        }
        3 => {
            // Bài test 3: Thực chiến gõ bàn phím (8 câu IME)
            let target_count = 8.min(pool.len());
            for w in pool.iter().take(target_count) {
                let prompt = if !w.example_zh.is_empty() && w.example_zh.contains(&w.hanzi) {
                    format!("Gõ chữ Hán điền vào câu: {}", w.example_zh.replace(&w.hanzi, "（ ____ ）"))
                } else {
                    format!("Gõ chữ Hán có nghĩa: \"{}\"", w.meaning_vi)
                };
                questions.push(TestQuestion {
                    id: w.id,
                    kind: "ime_type".to_string(),
                    prompt,
                    prompt_sub: if w.part_of_speech.is_empty() {
                        w.usage_note.clone()
                    } else {
                        format!("[{}] {}", w.part_of_speech, w.usage_note)
                    },
                    hanzi: w.hanzi.clone(),
                    pinyin: w.pinyin.clone(),
                    pinyin_tone_num: w.pinyin_tone_num.clone(),
                    audio_word: w.audio_word.clone(),
                    options: Vec::new(),
                    correct_answer: w.hanzi.clone(),
                    explanation: format!("{} ({}) = {}", w.hanzi, w.pinyin, w.meaning_vi),
                });
            }
        }
        _ => return Err(format!("Invalid test_number: {test_number}")),
    }

    Ok(questions)
}

#[tauri::command]
pub fn submit_test_result(
    state: State<'_, DbState>,
    hsk_level: String,
    test_number: i32,
    correct_count: i32,
    total_questions: i32,
    duration_sec: i32,
) -> Result<SubmitTestResponse, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();
    let total = total_questions.max(1);
    let score_percent = ((correct_count as f64 / total as f64) * 1000.0).round() / 10.0;

    let threshold = match test_number {
        1 => 80.0,
        2 | 3 => 85.0,
        _ => return Err(format!("Invalid test_number: {test_number}")),
    };
    let passed = score_percent >= threshold;
    let now_iso = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO test_attempts (hsk_level, test_number, score_percent, total_questions, correct_count, duration_sec, passed, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![lvl, test_number, score_percent, total, correct_count, duration_sec, if passed { 1 } else { 0 }, now_iso],
    )
    .map_err(|e| format!("Failed to insert test attempt: {e}"))?;

    let col_score = match test_number {
        1 => "test1_best_score",
        2 => "test2_best_score",
        3 => "test3_best_score",
        _ => unreachable!(),
    };
    let col_passed = match test_number {
        1 => "test1_passed",
        2 => "test2_passed",
        3 => "test3_passed",
        _ => unreachable!(),
    };

    let update_sql = format!(
        "UPDATE level_progress
         SET {col_score} = MAX({col_score}, ?1),
             {col_passed} = MAX({col_passed}, ?2)
         WHERE hsk_level = ?3"
    );
    conn.execute(&update_sql, params![score_percent, if passed { 1 } else { 0 }, lvl])
        .map_err(|e| format!("Failed to update level_progress: {e}"))?;

    if passed {
        let leaf_reward = match test_number {
            1 => 30,
            2 => 40,
            3 => 80,
            _ => 0,
        };
        award_bamboo_leaves(&conn, leaf_reward);
    }

    let mut unlocked_next_level: Option<String> = None;
    if test_number == 3 && passed {
        if let Some(next_lvl) = next_hsk_level(lvl) {
            let was_unlocked: i64 = conn
                .query_row(
                    "SELECT is_unlocked FROM level_progress WHERE hsk_level = ?1",
                    params![next_lvl],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            if was_unlocked == 0 {
                conn.execute(
                    "UPDATE level_progress SET is_unlocked = 1, unlocked_at = ?1 WHERE hsk_level = ?2",
                    params![now_iso, next_lvl],
                )
                .map_err(|e| format!("Failed to unlock next level: {e}"))?;
                let _ = conn.execute(
                    "INSERT INTO app_settings (key, value) VALUES ('active_level', ?1)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    params![next_lvl],
                );
                unlocked_next_level = Some(next_lvl);
            }
        }
    }

    let progress = read_all_progress(&conn)?;
    Ok(SubmitTestResponse {
        score_percent,
        passed,
        unlocked_next_level,
        progress,
    })
}

#[tauri::command]
pub fn generate_exam_test(
    state: State<'_, DbState>,
    hsk_level: String,
    test_number: u8,
    seed: Option<u64>,
    previous_prompts: Option<Vec<String>>,
) -> Result<ExamTestPayload, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    crate::exam_generator::generate_dynamic_exam(
        &conn,
        &hsk_level,
        test_number as i32,
        seed,
        previous_prompts,
    )
}

#[tauri::command]
pub fn get_exam_test(
    state: State<'_, DbState>,
    hsk_level: String,
    test_number: i32,
) -> Result<ExamTestPayload, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();

    let mut p_stmt = conn
        .prepare("SELECT id, title, content_zh, content_pinyin, content_vi FROM exam_passages WHERE hsk_level = ?1 ORDER BY id ASC")
        .map_err(|e| format!("Prepare passages error: {e}"))?;
    let passages: Vec<ExamPassage> = p_stmt
        .query_map(params![lvl], |r| {
            Ok(ExamPassage {
                id: r.get(0)?,
                title: r.get(1)?,
                content_zh: r.get(2)?,
                content_pinyin: r.get(3)?,
                content_vi: r.get(4)?,
            })
        })
        .map_err(|e| format!("Query passages error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    let word_bank: Option<ExamWordBank> = conn
        .query_row(
            "SELECT id, words_json, words_pinyin_json FROM exam_word_banks WHERE hsk_level = ?1 ORDER BY id ASC LIMIT 1",
            params![lvl],
            |r| {
                let id: i64 = r.get(0)?;
                let json_str: String = r.get(1)?;
                let py_str: String = r.get(2)?;
                let words: Vec<String> = serde_json::from_str(&json_str).unwrap_or_default();
                let words_pinyin: Vec<String> = serde_json::from_str(&py_str).unwrap_or_default();
                Ok(ExamWordBank { id, words, words_pinyin })
            },
        )
        .ok();

    let mut q_stmt = conn
        .prepare(
            "SELECT id, hsk_level, test_number, part_code, order_index,
                    passage_id, word_bank_id, image_path,
                    prompt_zh, prompt_pinyin, prompt_vi, options_json, options_pinyin_json,
                    required_keywords_json, sample_answer_zh, explanation_vi,
                    translation_vi, error_highlight, corrected_zh, corrected_pinyin, grammar_tip
             FROM exam_questions
             WHERE hsk_level = ?1 AND test_number = ?2
             ORDER BY order_index ASC, id ASC",
        )
        .map_err(|e| format!("Prepare exam_questions error: {e}"))?;

    let questions: Vec<ExamQuestion> = q_stmt
        .query_map(params![lvl, test_number], |r| {
            let options_str: String = r.get(11)?;
            let options_py_str: String = r.get(12)?;
            let req_kw_str: String = r.get(13)?;
            Ok(ExamQuestion {
                id: r.get(0)?,
                hsk_level: r.get(1)?,
                test_number: r.get(2)?,
                part_code: r.get(3)?,
                order_index: r.get(4)?,
                passage_id: r.get(5)?,
                word_bank_id: r.get(6)?,
                image_path: r.get(7)?,
                prompt_zh: r.get(8)?,
                prompt_pinyin: r.get(9)?,
                prompt_vi: r.get(10)?,
                options: serde_json::from_str(&options_str).unwrap_or_default(),
                options_pinyin: serde_json::from_str(&options_py_str).unwrap_or_default(),
                required_keywords: serde_json::from_str(&req_kw_str).unwrap_or_default(),
                sample_answer_zh: r.get(14)?,
                explanation_vi: r.get(15)?,
                translation_vi: r.get(16).unwrap_or_default(),
                error_highlight: r.get(17).unwrap_or_default(),
                corrected_zh: r.get(18).unwrap_or_default(),
                corrected_pinyin: r.get(19).unwrap_or_default(),
                grammar_tip: r.get(20).unwrap_or_default(),
            })
        })
        .map_err(|e| format!("Query exam_questions error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    Ok(ExamTestPayload {
        hsk_level: lvl.to_string(),
        test_number,
        passages,
        word_bank,
        questions,
    })
}

fn grade_open_sentence(answer: &str, required_keywords: &[String]) -> (bool, String) {
    let clean = answer.trim();
    if clean.chars().count() < 4 {
        return (
            false,
            "Câu quá ngắn (tối thiểu 4 ký tự tiếng Trung).".to_string(),
        );
    }
    let kw_total_chars: usize = required_keywords
        .iter()
        .map(|k| {
            k.split('|')
                .map(|alt| alt.trim().chars().count())
                .filter(|&c| c > 0)
                .min()
                .unwrap_or(0)
        })
        .sum();
    if clean.chars().count() <= kw_total_chars + 1 {
        return (
            false,
            "Hãy viết thành câu hoàn chỉnh, không lặp y nguyên từ khóa.".to_string(),
        );
    }
    let has_punct = clean.ends_with('。')
        || clean.ends_with('？')
        || clean.ends_with('！')
        || clean.ends_with('.')
        || clean.ends_with('?')
        || clean.ends_with('!');
    let missing: Vec<&str> = required_keywords
        .iter()
        .filter(|kw| {
            !kw.split('|').any(|alt| {
                let a = alt.trim();
                !a.is_empty() && clean.contains(a)
            })
        })
        .map(|s| s.as_str())
        .collect();

    if !missing.is_empty() {
        return (
            false,
            format!("Thiếu từ khóa/cấu trúc bắt buộc: {}", missing.join(", ")),
        );
    }
    if !has_punct {
        return (
            true,
            "Đủ từ khóa (gợi ý thêm dấu câu cuối câu: 。 / ？ / ！).".to_string(),
        );
    }
    (true, "Đạt yêu cầu từ khóa & cấu trúc câu.".to_string())
}

#[tauri::command]
pub fn submit_exam_attempt(
    state: State<'_, DbState>,
    hsk_level: String,
    test_number: i32,
    answers: Vec<ExamAnswerInput>,
    duration_sec: i32,
) -> Result<ExamSubmitResponse, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();

    let answer_map: std::collections::HashMap<i64, String> = answers
        .into_iter()
        .map(|a| (a.question_id, a.answer))
        .collect();

    let mut stmt = conn
        .prepare(
            "SELECT id, part_code, order_index, prompt_zh, prompt_pinyin, prompt_vi,
                    correct_answer, required_keywords_json,
                    sample_answer_zh, explanation_vi, translation_vi, error_highlight,
                    corrected_zh, corrected_pinyin, grammar_tip
             FROM exam_questions
             WHERE hsk_level = ?1 AND test_number = ?2
             ORDER BY order_index ASC, id ASC",
        )
        .map_err(|e| format!("Prepare grade error: {e}"))?;

    let rows: Vec<(
        i64,
        String,
        i32,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
    )> = stmt
        .query_map(params![lvl, test_number], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4).unwrap_or_default(),
                r.get(5).unwrap_or_default(),
                r.get(6)?,
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
                r.get(10).unwrap_or_default(),
                r.get(11).unwrap_or_default(),
                r.get(12).unwrap_or_default(),
                r.get(13).unwrap_or_default(),
                r.get(14).unwrap_or_default(),
            ))
        })
        .map_err(|e| format!("Query grade error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    let total_questions = rows.len() as i32;
    let mut correct_count = 0i32;
    let mut results = Vec::with_capacity(rows.len());
    let mut snapshots = Vec::with_capacity(rows.len());

    for (
        qid,
        part_code,
        order_index,
        prompt_zh,
        prompt_pinyin,
        prompt_vi,
        correct_answer,
        req_kw_json,
        sample_answer_zh,
        explanation_vi,
        translation_vi,
        error_highlight,
        corrected_zh,
        corrected_pinyin,
        grammar_tip,
    ) in rows
    {
        let user_ans = answer_map.get(&qid).cloned().unwrap_or_default();
        let req_kw: Vec<String> = serde_json::from_str(&req_kw_json).unwrap_or_default();

        let (is_correct, feedback) = if part_code == "picture_sentence" || part_code == "open_qa" {
            grade_open_sentence(&user_ans, &req_kw)
        } else {
            let norm_user = user_ans.trim();
            let norm_corr = correct_answer.trim();
            let ok = !norm_user.is_empty() && norm_user == norm_corr;
            let fb = if ok {
                "Chính xác".to_string()
            } else if norm_user.is_empty() {
                format!("Bạn chưa trả lời câu này. Đáp án đúng: {norm_corr}")
            } else {
                match part_code.as_str() {
                    "reading_tf" => format!(
                        "Bạn chọn \"{norm_user}\", nhưng đối chiếu đoạn văn thì đáp án đúng là \"{norm_corr}\"."
                    ),
                    "grammar_error" => format!(
                        "Bạn chọn \"{norm_user}\" (câu này đúng ngữ pháp). Câu sai ngữ pháp thực sự là \"{norm_corr}\"."
                    ),
                    "fill_blank" => {
                        let user_word_info = conn
                            .query_row(
                                "SELECT pinyin, meaning_vi FROM words WHERE hanzi = ?1 LIMIT 1",
                                params![norm_user],
                                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
                            )
                            .ok();
                        if let Some((u_py, u_vi)) = user_word_info {
                            format!(
                                "Bạn điền \"{norm_user}\" ({u_py} — {u_vi}), nhưng ngữ cảnh câu cần từ \"{norm_corr}\"."
                            )
                        } else {
                            format!(
                                "Bạn điền \"{norm_user}\", nhưng ngữ cảnh câu cần từ \"{norm_corr}\"."
                            )
                        }
                    }
                    "sentence_order" => format!(
                        "Thứ tự bạn xếp ({norm_user}) chưa đúng trật tự ngữ pháp tiếng Trung. Thứ tự đúng: {norm_corr}."
                    ),
                    _ => format!("Đáp án đúng: {norm_corr}"),
                }
            };
            (ok, fb)
        };

        if is_correct {
            correct_count += 1;
        } else {
            let mut matched_ids: Vec<i64> = Vec::new();
            for kw in &req_kw {
                if let Ok(wid) = conn.query_row(
                    "SELECT id FROM words WHERE hsk_level = ?1 AND hanzi = ?2 LIMIT 1",
                    params![lvl, kw],
                    |r| r.get::<_, i64>(0),
                ) {
                    matched_ids.push(wid);
                }
            }
            if matched_ids.is_empty() && !correct_answer.trim().is_empty() {
                if let Ok(wid) = conn.query_row(
                    "SELECT id FROM words WHERE hsk_level = ?1 AND hanzi = ?2 LIMIT 1",
                    params![lvl, correct_answer.trim()],
                    |r| r.get::<_, i64>(0),
                ) {
                    matched_ids.push(wid);
                }
            }
            if matched_ids.is_empty() && !prompt_zh.trim().is_empty() {
                if let Ok(mut w_stmt) = conn.prepare(
                    "SELECT id FROM words WHERE hsk_level = ?1 AND instr(?2, hanzi) > 0 ORDER BY length(hanzi) DESC LIMIT 2",
                ) {
                    if let Ok(iter) = w_stmt.query_map(params![lvl, prompt_zh], |r| r.get::<_, i64>(0)) {
                        for wid in iter.filter_map(Result::ok) {
                            matched_ids.push(wid);
                        }
                    }
                }
            }
            for wid in matched_ids {
                record_word_error(&conn, wid, "exam");
            }
        }

        snapshots.push(ExamAttemptQuestionSnapshot {
            question_id: qid,
            order_index,
            part_code: part_code.clone(),
            prompt_zh: prompt_zh.clone(),
            prompt_pinyin,
            prompt_vi,
            user_answer: user_ans.clone(),
            correct_answer: correct_answer.clone(),
            sample_answer_zh: sample_answer_zh.clone(),
            is_correct,
            feedback: feedback.clone(),
            explanation_vi: explanation_vi.clone(),
            translation_vi: translation_vi.clone(),
            error_highlight: error_highlight.clone(),
            corrected_zh: corrected_zh.clone(),
            corrected_pinyin: corrected_pinyin.clone(),
            grammar_tip: grammar_tip.clone(),
        });

        results.push(ExamQuestionResult {
            question_id: qid,
            order_index,
            user_answer: user_ans,
            correct_answer,
            sample_answer_zh,
            explanation_vi,
            translation_vi,
            error_highlight,
            corrected_zh,
            corrected_pinyin,
            grammar_tip,
            is_correct,
            feedback,
        });
    }

    let denom = total_questions.max(1) as f64;
    let score_percent = ((correct_count as f64 / denom) * 1000.0).round() / 10.0;
    let threshold = match test_number {
        1 => 80.0,
        2 | 3 => 85.0,
        _ => return Err(format!("Invalid test_number: {test_number}")),
    };
    let passed = score_percent >= threshold;
    let now_iso = Utc::now().to_rfc3339();
    let detail_json = serde_json::to_string(&snapshots).ok();

    conn.execute(
        "INSERT INTO exam_attempts (hsk_level, test_number, score_percent, correct_count, total_questions, duration_sec, passed, created_at, detail_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![lvl, test_number, score_percent, correct_count, total_questions, duration_sec, if passed { 1 } else { 0 }, now_iso, detail_json],
    )
    .map_err(|e| format!("Failed to save exam_attempts: {e}"))?;

    let _ = conn.execute(
        "UPDATE exam_attempts
         SET detail_json = NULL
         WHERE detail_json IS NOT NULL
           AND id NOT IN (SELECT id FROM exam_attempts ORDER BY id DESC LIMIT 10)",
        [],
    );

    let col_score = match test_number {
        1 => "test1_best_score",
        2 => "test2_best_score",
        3 => "test3_best_score",
        _ => unreachable!(),
    };
    let col_passed = match test_number {
        1 => "test1_passed",
        2 => "test2_passed",
        3 => "test3_passed",
        _ => unreachable!(),
    };
    let update_sql = format!(
        "UPDATE level_progress
         SET {col_score} = MAX({col_score}, ?1),
             {col_passed} = MAX({col_passed}, ?2)
         WHERE hsk_level = ?3"
    );
    conn.execute(&update_sql, params![score_percent, if passed { 1 } else { 0 }, lvl])
        .map_err(|e| format!("Failed to update level_progress: {e}"))?;

    if passed {
        let leaf_reward = match test_number {
            1 => 30,
            2 => 40,
            3 => 80,
            _ => 0,
        };
        award_bamboo_leaves(&conn, leaf_reward);
    }

    let unanswered_count = results
        .iter()
        .filter(|r| r.user_answer.trim().is_empty())
        .count() as i32;
    let verified_level: String = conn
        .query_row(
            "SELECT COALESCE(verified_level, '1') FROM user_profile WHERE id = 1",
            [],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "1".to_string());
    let local_today = Local::now().format("%Y-%m-%d").to_string();
    crate::points::award_exam_points(
        &conn,
        &local_today,
        lvl,
        test_number,
        duration_sec,
        unanswered_count,
        total_questions,
        passed,
        score_percent,
        &verified_level,
    );

    let mut unlocked_next_level: Option<String> = None;
    if test_number == 3 && passed {
        if let Some(next_lvl) = next_hsk_level(lvl) {
            let was_unlocked: i64 = conn
                .query_row(
                    "SELECT is_unlocked FROM level_progress WHERE hsk_level = ?1",
                    params![next_lvl],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            if was_unlocked == 0 {
                conn.execute(
                    "UPDATE level_progress SET is_unlocked = 1, unlocked_at = ?1 WHERE hsk_level = ?2",
                    params![now_iso, next_lvl],
                )
                .map_err(|e| format!("Failed to unlock next level: {e}"))?;
                let _ = conn.execute(
                    "INSERT INTO app_settings (key, value) VALUES ('active_level', ?1)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    params![next_lvl],
                );
                unlocked_next_level = Some(next_lvl);
            }
        }
    }

    let progress = read_all_progress(&conn)?;
    Ok(ExamSubmitResponse {
        score_percent,
        correct_count,
        total_questions,
        passed,
        unlocked_next_level,
        results,
        progress,
    })
}

fn ensure_leaderboard_device_id(conn: &Connection) -> String {
    if let Ok(existing) = conn.query_row(
        "SELECT value FROM app_settings WHERE key = 'leaderboard_device_id'",
        [],
        |r| r.get::<_, String>(0),
    ) {
        if !existing.trim().is_empty() {
            return existing;
        }
    }
    let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(123456789) as u64;
    let pid = std::process::id() as u64;
    let mixed = nanos ^ (pid << 21) ^ 0x517cc1b727220a95;
    let new_id = format!("panda-{:016x}", mixed);
    let _ = conn.execute(
        "INSERT INTO app_settings (key, value) VALUES ('leaderboard_device_id', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![new_id],
    );
    new_id
}

#[tauri::command]
pub fn get_leaderboard_sync_payload(
    state: State<'_, DbState>,
    week_key: Option<String>,
) -> Result<LeaderboardSyncPayload, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let today = Local::now().date_naive();
    let current_week_key = iso_week_key_for_date(today);
    let target_week = match week_key.as_deref().map(str::trim) {
        Some("current") => iso_week_key_for_date(today),
        Some(s) if !s.is_empty() => s.to_string(),
        _ => iso_week_key_for_date(today - Duration::days(7)),
    };

    let user_id = ensure_leaderboard_device_id(&conn);
    let api_url: String = conn
        .query_row(
            "SELECT value FROM app_settings WHERE key = 'leaderboard_api_url'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_default();
    let group_code: String = conn
        .query_row(
            "SELECT value FROM app_settings WHERE key = 'leaderboard_group_code'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "global".to_string());

    let (member_name, words_reviewed, lessons_completed, typing_accuracy, streak_days, score, hsk_level) =
        compute_self_week_stats(&conn, &target_week)?;

    Ok(LeaderboardSyncPayload {
        api_url: api_url.trim().to_string(),
        group_code: if group_code.trim().is_empty() {
            "global".to_string()
        } else {
            group_code.trim().to_string()
        },
        user_id,
        week_key: target_week,
        current_week_key,
        member_name,
        words_reviewed,
        lessons_completed,
        typing_accuracy,
        streak_days,
        score,
        hsk_level,
    })
}

#[tauri::command]
pub fn set_leaderboard_cloud_config(
    state: State<'_, DbState>,
    api_url: String,
    group_code: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let clean_url = api_url.trim().trim_end_matches('/').to_string();
    let clean_group = {
        let g = group_code.trim();
        if g.is_empty() {
            "global".to_string()
        } else {
            g.to_string()
        }
    };
    conn.execute(
        "INSERT INTO app_settings (key, value) VALUES ('leaderboard_api_url', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![clean_url],
    )
    .map_err(|e| format!("Failed to save leaderboard_api_url: {e}"))?;
    conn.execute(
        "INSERT INTO app_settings (key, value) VALUES ('leaderboard_group_code', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![clean_group],
    )
    .map_err(|e| format!("Failed to save leaderboard_group_code: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn import_exam_json(
    state: State<'_, DbState>,
    file_path: String,
) -> Result<ExamImportResult, String> {
    let raw = std::fs::read_to_string(&file_path)
        .map_err(|e| format!("Không đọc được file JSON: {e}"))?;
    let bundle: ExamBundleInput = serde_json::from_str(&raw)
        .map_err(|e| format!("File JSON không đúng định dạng đề thi HSK: {e}"))?;
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let imported_questions = seed_exam::insert_exam_bundle(&conn, &bundle)?;
    Ok(ExamImportResult {
        hsk_level: bundle.hsk_level,
        imported_questions,
    })
}

#[tauri::command]
pub fn get_character_family(
    state: State<'_, DbState>,
    character: String,
    exclude_word_id: Option<i64>,
    only_unlocked: bool,
    limit: Option<usize>,
) -> Result<CharacterFamilyResponse, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let ch = character.trim().to_string();
    if ch.is_empty() {
        return Ok(CharacterFamilyResponse {
            character: ch,
            root_word: None,
            related_words: Vec::new(),
        });
    }

    let lim = limit.unwrap_or(20).clamp(1, 50) as i64;

    let root_word: Option<WordWithSrs> = conn
        .query_row(
            "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                    w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                    w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                    COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
             FROM words w
             LEFT JOIN srs_progress s ON w.id = s.word_id
             WHERE w.hanzi = ?1
             ORDER BY CASE w.hsk_level
                        WHEN '1' THEN 1 WHEN '2' THEN 2 WHEN '3' THEN 3
                        WHEN '4' THEN 4 WHEN '5' THEN 5 WHEN '6' THEN 6 ELSE 7 END ASC,
                      w.id ASC
             LIMIT 1",
            params![ch],
            map_word_row,
        )
        .ok();

    let unlocked_clause = if only_unlocked {
        "AND w.hsk_level IN (SELECT hsk_level FROM level_progress WHERE is_unlocked = 1)"
    } else {
        ""
    };

    let sql = format!(
        "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
         FROM words w
         LEFT JOIN srs_progress s ON w.id = s.word_id
         WHERE w.hanzi LIKE '%' || ?1 || '%'
           AND (?2 IS NULL OR w.id != ?2)
           AND w.hanzi != ?1
           {unlocked_clause}
         ORDER BY CASE w.hsk_level
                    WHEN '1' THEN 1 WHEN '2' THEN 2 WHEN '3' THEN 3
                    WHEN '4' THEN 4 WHEN '5' THEN 5 WHEN '6' THEN 6 ELSE 7 END ASC,
                  length(w.hanzi) ASC,
                  w.id ASC
         LIMIT ?3"
    );

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Prepare character family error: {e}"))?;
    let rows = stmt
        .query_map(params![ch, exclude_word_id, lim], map_word_row)
        .map_err(|e| format!("Query character family error: {e}"))?;

    let mut related_words = Vec::new();
    for r in rows {
        if let Ok(w) = r {
            related_words.push(w);
        }
    }

    Ok(CharacterFamilyResponse {
        character: ch,
        root_word,
        related_words,
    })
}

fn collect_verified_translation_items(
    conn: &Connection,
    target_lvl: &str,
    lim: usize,
) -> Result<Vec<TranslationItem>, String> {
    let lvl = target_lvl.trim();
    let is_all = lvl.is_empty() || lvl.eq_ignore_ascii_case("all");
    let max_rank = if is_all {
        9
    } else {
        crate::exam_generator::hsk_level_rank(lvl)
    };

    let mut out: Vec<TranslationItem> = Vec::new();
    let mut seen_zh: std::collections::HashSet<String> = std::collections::HashSet::new();

    // Ưu tiên 1: Rút câu giao tiếp thật từ bảng dialogues (<= activeLevel)
    let mut d_stmt = conn
        .prepare(
            "SELECT id, hsk_level, topic, lines_json
             FROM dialogues
             WHERE CAST(CASE WHEN hsk_level = '7-9' THEN '7' ELSE hsk_level END AS INTEGER) <= ?1
               AND COALESCE(status, 'approved') = 'approved'
             ORDER BY CASE WHEN hsk_level = ?2 THEN 0 ELSE 1 END, RANDOM()",
        )
        .map_err(|e| format!("Prepare dialogues trans error: {e}"))?;

    let d_rows = d_stmt
        .query_map(params![max_rank, lvl], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
        .map_err(|e| format!("Query dialogues trans error: {e}"))?;

    let mut dialogue_candidates: Vec<TranslationItem> = Vec::new();
    for row in d_rows.flatten() {
        let (did, d_lvl, topic, lines_json) = row;
        if let Ok(lines) = serde_json::from_str::<Vec<DialogueLine>>(&lines_json) {
            for (line_idx, line) in lines.into_iter().enumerate() {
                let zh = line.zh.trim().to_string();
                let py = line.pinyin.trim().to_string();
                let vi = line.vi.trim().to_string();
                if zh.is_empty()
                    || py.is_empty()
                    || vi.is_empty()
                    || !crate::exam_generator::is_valid_example_sentence(&zh)
                {
                    continue;
                }
                let kw = line
                    .tokens
                    .into_iter()
                    .find(|t| t.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)))
                    .unwrap_or_default();
                dialogue_candidates.push(TranslationItem {
                    id: 200_000 + did * 100 + (line_idx as i64),
                    word_id: None,
                    hsk_level: d_lvl.clone(),
                    target_keyword: kw,
                    sentence_zh: zh,
                    sentence_pinyin: py,
                    sentence_vi: vi,
                    grammar_point: if topic.trim().is_empty() {
                        "Hội thoại thực tế".to_string()
                    } else {
                        format!("Hội thoại: {topic}")
                    },
                    audio_example: String::new(),
                    is_review_from_lower_level: !is_all && d_lvl != lvl,
                });
            }
        }
    }
    shuffle_vec(&mut dialogue_candidates, 101);
    for item in dialogue_candidates {
        if out.len() >= lim {
            break;
        }
        if seen_zh.insert(item.sentence_zh.clone()) {
            out.push(item);
        }
    }

    // Bổ sung từ translation_exercises nếu còn thiếu
    if out.len() < lim {
        let mut t_stmt = conn
            .prepare(
                "SELECT id, hsk_level, target_keyword, sentence_zh, sentence_pinyin, sentence_vi, grammar_point
                 FROM translation_exercises
                 WHERE CAST(CASE WHEN hsk_level = '7-9' THEN '7' ELSE hsk_level END AS INTEGER) <= ?1
                 ORDER BY CASE WHEN hsk_level = ?2 THEN 0 ELSE 1 END, RANDOM()
                 LIMIT ?3",
            )
            .map_err(|e| format!("Prepare translation_exercises error: {e}"))?;
        let t_rows = t_stmt
            .query_map(params![max_rank, lvl, (lim - out.len()) as i64], |r| {
                let r_lvl: String = r.get(1)?;
                Ok(TranslationItem {
                    id: r.get(0)?,
                    word_id: None,
                    hsk_level: r_lvl.clone(),
                    target_keyword: r.get(2)?,
                    sentence_zh: r.get(3)?,
                    sentence_pinyin: r.get(4)?,
                    sentence_vi: r.get(5)?,
                    grammar_point: r.get(6)?,
                    audio_example: String::new(),
                    is_review_from_lower_level: !is_all && r_lvl != lvl,
                })
            })
            .map_err(|e| format!("Query translation_exercises error: {e}"))?;
        for item in t_rows.flatten() {
            if out.len() >= lim {
                break;
            }
            if seen_zh.insert(item.sentence_zh.clone()) {
                out.push(item);
            }
        }
    }

    // Ưu tiên 2: Rút các câu từ bảng words có example_quality = 1 (tuyệt đối KHÔNG ghép câu mù)
    if out.len() < lim {
        let remain = (lim - out.len()) as i64;
        let sql = "
            SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                   w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                   w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                   COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
            FROM words w
            LEFT JOIN srs_progress s ON w.id = s.word_id
            WHERE COALESCE(w.example_quality, 1) = 1
              AND TRIM(COALESCE(w.example_zh, '')) != ''
              AND TRIM(COALESCE(w.example_pinyin, '')) != ''
              AND TRIM(COALESCE(w.example_vi, '')) != ''
              AND CAST(CASE WHEN w.hsk_level = '7-9' THEN '7' ELSE w.hsk_level END AS INTEGER) <= ?1
            ORDER BY CASE WHEN w.hsk_level = ?2 THEN 0 ELSE 1 END,
                     COALESCE(s.lapses, 0) DESC,
                     RANDOM()
            LIMIT ?3
        ";
        let mut w_stmt = conn
            .prepare(sql)
            .map_err(|e| format!("Prepare verified words trans error: {e}"))?;
        let w_rows = w_stmt
            .query_map(params![max_rank, lvl, remain + 15], map_word_row)
            .map_err(|e| format!("Query verified words trans error: {e}"))?;
        for w in w_rows.flatten() {
            if out.len() >= lim {
                break;
            }
            let zh = w.example_zh.trim().to_string();
            let py = w.example_pinyin.trim().to_string();
            let vi = w.example_vi.trim().to_string();
            if !crate::exam_generator::is_valid_example_sentence(&zh) {
                continue;
            }
            if seen_zh.insert(zh.clone()) {
                out.push(TranslationItem {
                    id: 100_000 + w.id,
                    word_id: Some(w.id),
                    hsk_level: w.hsk_level.clone(),
                    target_keyword: w.hanzi.clone(),
                    sentence_zh: zh,
                    sentence_pinyin: py,
                    sentence_vi: vi,
                    grammar_point: if w.usage_note.trim().is_empty() {
                        format!("Từ khóa: {}", w.hanzi)
                    } else {
                        w.usage_note.clone()
                    },
                    audio_example: w.audio_example.clone(),
                    is_review_from_lower_level: !is_all && w.hsk_level != lvl,
                });
            }
        }
    }

    shuffle_vec(&mut out, 888);
    Ok(out)
}

#[tauri::command]
pub fn get_translation_batch(
    state: State<'_, DbState>,
    hsk_level: String,
    direction: String,
    limit: Option<usize>,
) -> Result<Vec<TranslationItem>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let _dir = direction.trim();
    let lim = limit.unwrap_or(20).clamp(1, 50);
    collect_verified_translation_items(&conn, &hsk_level, lim)
}

#[tauri::command]
pub fn record_translation_result(
    state: State<'_, DbState>,
    word_id: Option<i64>,
    is_correct: bool,
) -> Result<StudyStats, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let now = Utc::now();
    let now_iso = now.to_rfc3339();
    let today = today_str();

    if let Some(wid) = word_id {
        let (mut stability, mut difficulty, mut reps, mut lapses): (f64, f64, i64, i64) = conn
            .query_row(
                "SELECT read_stability, read_difficulty, reps, lapses FROM srs_progress WHERE word_id = ?1",
                params![wid],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .unwrap_or((1.0, 5.0, 0, 0));

        let next_status = if is_correct {
            reps += 1;
            stability = (stability * 1.8).max(2.0);
            if reps >= 3 && stability >= 6.0 {
                "mastered"
            } else {
                "review"
            }
        } else {
            lapses += 1;
            stability = (stability * 0.6).max(0.5);
            difficulty = (difficulty + 0.5).min(10.0);
            "learning"
        };

        let due_iso = (now + Duration::days(stability.round() as i64)).to_rfc3339();

        conn.execute(
            "INSERT INTO srs_progress (
                word_id, read_stability, read_difficulty, read_due,
                reps, lapses, status, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            ON CONFLICT(word_id) DO UPDATE SET
                read_stability = excluded.read_stability,
                read_difficulty = excluded.read_difficulty,
                read_due = excluded.read_due,
                reps = excluded.reps,
                lapses = excluded.lapses,
                status = excluded.status,
                updated_at = excluded.updated_at",
            params![wid, stability, difficulty, due_iso, reps, lapses, next_status, now_iso],
        )
        .map_err(|e| format!("Failed to update translation srs: {e}"))?;
    }

    crate::points::award_translation_points(&conn, &today, is_correct);

    ensure_today_stats(&conn, &today)?;
    if !is_correct {
        if let Some(wid) = word_id {
            record_word_error(&conn, wid, "translation");
        }
    }
    if is_correct {
        conn.execute(
            "UPDATE study_stats
             SET reviewed_count = reviewed_count + 1,
                 typing_attempts = typing_attempts + 1,
                 typing_correct = typing_correct + 1,
                 streak = streak + 1
             WHERE date = ?1",
            params![today],
        )
    } else {
        conn.execute(
            "UPDATE study_stats
             SET reviewed_count = reviewed_count + 1,
                 typing_attempts = typing_attempts + 1,
                 streak = 0
             WHERE date = ?1",
            params![today],
        )
    }
    .map_err(|e| format!("Failed to update translation stats: {e}"))?;

    ensure_today_stats(&conn, &today)
}

fn lesson_size_for_level(lvl: &str) -> usize {
    match lvl.trim() {
        "1" | "2" => 15,
        "7-9" => 25,
        _ => 20,
    }
}

#[tauri::command]
pub fn get_lessons_for_level(
    state: State<'_, DbState>,
    hsk_level: String,
) -> Result<Vec<LessonSummary>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();
    let page_size = lesson_size_for_level(lvl);

    let mut stmt = conn
        .prepare(
            "SELECT w.id, COALESCE(s.status, 'new'), COALESCE(s.error_count, 0)
             FROM words w
             LEFT JOIN srs_progress s ON s.word_id = w.id
             WHERE w.hsk_level = ?1
             ORDER BY COALESCE(w.category, 'chung') ASC, w.id ASC",
        )
        .map_err(|e| format!("Prepare lessons error: {e}"))?;

    let rows: Vec<(i64, String, i64)> = stmt
        .query_map(params![lvl], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(|e| format!("Query lessons error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let mut stage_map: std::collections::HashMap<i64, (i64, bool)> = std::collections::HashMap::new();
    if let Ok(mut st_stmt) = conn.prepare(
        "SELECT stage_index, best_correct, passed FROM stage_sprint_progress WHERE hsk_level = ?1",
    ) {
        if let Ok(iter) = st_stmt.query_map(params![lvl], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)? != 0))
        }) {
            for (s_idx, best_c, passed) in iter.filter_map(Result::ok) {
                stage_map.insert(s_idx, (best_c, passed));
            }
        }
    }

    let stage_target: i64 = match lvl {
        "1" | "2" => 8,
        _ => 10,
    };

    let mut out = Vec::new();
    let chunks: Vec<&[(i64, String, i64)]> = rows.chunks(page_size).collect();
    let total_chunks = chunks.len();
    for (idx, chunk) in chunks.iter().enumerate() {
        let lesson_num = (idx + 1) as i64;
        let current_stage = ((idx / 5) + 1) as i64;
        let prev_stage_passed = if current_stage <= 1 {
            true
        } else {
            stage_map
                .get(&(current_stage - 1))
                .map(|(_, p)| *p)
                .unwrap_or(false)
        };

        let new_words_count = chunk.len() as i64;
        let mastered_count = chunk
            .iter()
            .filter(|(_, st, _)| st == "mastered" || st == "review")
            .count() as i64;
        let weak_count = chunk.iter().filter(|(_, _, err)| *err > 0).count() as i64;
        let is_completed = new_words_count > 0 && mastered_count >= new_words_count;

        out.push(LessonSummary {
            lesson_number: lesson_num,
            title: format!("Bài {lesson_num}"),
            is_stage_review: false,
            stage_index: Some(current_stage),
            stage_start_lesson: None,
            stage_end_lesson: None,
            stage_sprint_target: None,
            stage_sprint_best: None,
            stage_sprint_passed: false,
            is_locked: !prev_stage_passed,
            new_words_count,
            mastered_count,
            weak_count,
            is_completed,
        });

        let is_end_of_five = lesson_num % 5 == 0;
        let is_last_lesson = (idx + 1) == total_chunks;
        if is_end_of_five || is_last_lesson {
            let start_l = ((current_stage - 1) * 5) + 1;
            let stage_slice_start = (start_l as usize - 1) * page_size;
            let stage_slice_end = ((lesson_num as usize) * page_size).min(rows.len());
            let stage_weak = rows[stage_slice_start..stage_slice_end]
                .iter()
                .filter(|(_, st, err)| *err > 0 || st == "learning")
                .count() as i64;
            let (s_best, s_passed) = stage_map.get(&current_stage).copied().unwrap_or((0, false));

            out.push(LessonSummary {
                lesson_number: lesson_num,
                title: format!("Chốt chặng 60s (Bài {start_l}–{lesson_num})"),
                is_stage_review: true,
                stage_index: Some(current_stage),
                stage_start_lesson: Some(start_l),
                stage_end_lesson: Some(lesson_num),
                stage_sprint_target: Some(stage_target),
                stage_sprint_best: Some(s_best),
                stage_sprint_passed: s_passed,
                is_locked: !prev_stage_passed,
                new_words_count: stage_weak.max(10).min(20),
                mastered_count: 0,
                weak_count: stage_weak,
                is_completed: s_passed,
            });
        }
    }

    Ok(out)
}

#[tauri::command]
pub fn get_sprint_words_for_stage(
    state: State<'_, DbState>,
    hsk_level: String,
    stage_index: i64,
) -> Result<Vec<WordWithSrs>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();
    let page_size = lesson_size_for_level(lvl);
    let s_idx = stage_index.max(1) as usize;
    let offset = (s_idx - 1) * 5 * page_size;
    let span = 5 * page_size;

    let mut id_stmt = conn
        .prepare(
            "SELECT w.id
             FROM words w
             WHERE w.hsk_level = ?1
             ORDER BY COALESCE(w.category, 'chung') ASC, w.id ASC
             LIMIT ?2 OFFSET ?3",
        )
        .map_err(|e| format!("Prepare stage sprint ids error: {e}"))?;
    let ids: Vec<i64> = id_stmt
        .query_map(params![lvl, span as i64, offset as i64], |r| r.get(0))
        .map_err(|e| format!("Query stage sprint ids error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let ph: String = ids
        .iter()
        .enumerate()
        .map(|(i, _)| format!("?{}", i + 1))
        .collect::<Vec<_>>()
        .join(", ");

    let sql = format!(
        "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
         FROM words w
         LEFT JOIN srs_progress s ON w.id = s.word_id
         WHERE w.id IN ({ph})
         ORDER BY COALESCE(s.error_count, 0) DESC, RANDOM()
         LIMIT 60"
    );
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Prepare stage sprint words error: {e}"))?;
    let vals: Vec<rusqlite::types::Value> = ids.into_iter().map(Into::into).collect();
    let mut rows: Vec<WordWithSrs> = stmt
        .query_map(rusqlite::params_from_iter(vals), map_word_row)
        .map_err(|e| format!("Query stage sprint words error: {e}"))?
        .filter_map(Result::ok)
        .collect();
    populate_sprint_accepted_answers(&conn, &mut rows);
    Ok(rows)
}

fn normalize_vi_meaning_tokens(raw: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cleaned = String::with_capacity(raw.len());
    let mut depth = 0usize;
    for ch in raw.chars() {
        if ch == '(' || ch == '（' {
            depth += 1;
        } else if ch == ')' || ch == '）' {
            depth = depth.saturating_sub(1);
        } else if depth == 0 {
            cleaned.push(ch);
        }
    }
    let prefixes = [
        "cái ", "con ", "quả ", "chiếc ", "bức ", "tờ ", "quyển ", "cuốn ", "bộ ", "viên ",
    ];
    for part in cleaned.split([';', '/', ',']) {
        let mut s = part
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        for p in prefixes {
            if let Some(rest) = s.strip_prefix(p) {
                s = rest.trim().to_string();
                break;
            }
        }
        if s.chars().count() >= 2 && !tokens.contains(&s) {
            tokens.push(s);
        }
    }
    tokens
}

pub fn populate_sprint_accepted_answers(conn: &Connection, words: &mut [WordWithSrs]) {
    if words.is_empty() {
        return;
    }
    let mut by_meaning: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    let mut all_hanzi: std::collections::HashSet<String> = std::collections::HashSet::new();

    if let Ok(mut stmt) = conn.prepare("SELECT hanzi, meaning_vi FROM words") {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        }) {
            for (hz, m_vi) in rows.flatten() {
                all_hanzi.insert(hz.clone());
                for tok in normalize_vi_meaning_tokens(&m_vi) {
                    by_meaning.entry(tok).or_default().push(hz.clone());
                }
            }
        }
    }

    for w in words.iter_mut() {
        let mut accepted = vec![w.hanzi.clone()];
        for tok in normalize_vi_meaning_tokens(&w.meaning_vi) {
            if let Some(matches) = by_meaning.get(&tok) {
                for cand in matches {
                    if !accepted.contains(cand) {
                        accepted.push(cand.clone());
                    }
                }
            }
        }
        // Biến thể thêm/bỏ 子 hoặc 儿 nếu có thật trong kho từ
        for suffix in ["子", "儿"] {
            let with_suf = format!("{}{}", w.hanzi, suffix);
            if all_hanzi.contains(&with_suf) && !accepted.contains(&with_suf) {
                accepted.push(with_suf);
            }
            if let Some(stripped) = w.hanzi.strip_suffix(suffix) {
                if !stripped.is_empty()
                    && all_hanzi.contains(stripped)
                    && !accepted.contains(&stripped.to_string())
                {
                    accepted.push(stripped.to_string());
                }
            }
        }
        w.accepted_answers = accepted;
    }
}

#[tauri::command]
pub fn get_lesson_batch(
    state: State<'_, DbState>,
    hsk_level: String,
    lesson_number: i64,
    is_stage_review: Option<bool>,
) -> Result<AdaptiveBatchPayload, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();
    let page_size = lesson_size_for_level(lvl);
    let now_iso = Utc::now().to_rfc3339();
    let stage_rev = is_stage_review.unwrap_or(false);

    let base_select = "
        SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
               w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
               w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
               COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
        FROM words w
        LEFT JOIN srs_progress s ON w.id = s.word_id
    ";

    if stage_rev {
        let start_l = (lesson_number - 4).max(1) as usize;
        let offset = (start_l - 1) * page_size;
        let stage_span = page_size * 5;
        let sql = format!(
            "SELECT * FROM (
                {base_select}
                WHERE w.hsk_level = ?1
                ORDER BY COALESCE(w.category, 'chung') ASC, w.id ASC
                LIMIT ?2 OFFSET ?3
            ) sub
            LIMIT 20"
        );
        // Query stage slice sorted by weakness via direct join on ids
        let mut id_stmt = conn
            .prepare(
                "SELECT w.id
                 FROM words w
                 WHERE w.hsk_level = ?1
                 ORDER BY COALESCE(w.category, 'chung') ASC, w.id ASC
                 LIMIT ?2 OFFSET ?3",
            )
            .map_err(|e| format!("Prepare stage ids error: {e}"))?;
        let ids: Vec<i64> = id_stmt
            .query_map(params![lvl, stage_span as i64, offset as i64], |r| r.get(0))
            .map_err(|e| format!("Query stage ids error: {e}"))?
            .filter_map(Result::ok)
            .collect();
        let _ = sql;

        let mut words: Vec<AdaptiveWordItem> = Vec::new();
        if !ids.is_empty() {
            let ph: String = ids
                .iter()
                .enumerate()
                .map(|(i, _)| format!("?{}", i + 2))
                .collect::<Vec<_>>()
                .join(", ");
            let q = format!(
                "{base_select}
                 WHERE w.id IN ({ph})
                 ORDER BY (
                     (COALESCE(s.error_count, 0) * 3)
                     + (CASE WHEN s.read_due IS NOT NULL AND s.read_due <= ?1 THEN 5 ELSE 0 END)
                     + (CASE WHEN COALESCE(s.last_rating, '') = 'hard' THEN 2 ELSE 0 END)
                     + (CASE WHEN s.updated_at IS NOT NULL AND julianday('now') - julianday(s.updated_at) >= 7 THEN 2 ELSE 0 END)
                 ) DESC, RANDOM()
                 LIMIT 20"
            );
            let mut stmt = conn.prepare(&q).map_err(|e| format!("Stage review query: {e}"))?;
            let mut vals: Vec<rusqlite::types::Value> = vec![now_iso.clone().into()];
            for id in ids {
                vals.push(id.into());
            }
            let rows = stmt
                .query_map(rusqlite::params_from_iter(vals), map_word_row)
                .map_err(|e| format!("Stage review rows: {e}"))?;
            for w in rows.flatten() {
                words.push(AdaptiveWordItem {
                    word: w,
                    is_review_from_lower_level: true,
                });
            }
        }

        return Ok(AdaptiveBatchPayload {
            active_level: lvl.to_string(),
            mode: "lesson_stage_review".to_string(),
            words,
            translations: Vec::new(),
        });
    }

    let offset = ((lesson_number.max(1) - 1) as usize) * page_size;
    let lesson_sql = format!(
        "{base_select}
         WHERE w.hsk_level = ?1
         ORDER BY COALESCE(w.category, 'chung') ASC, w.id ASC
         LIMIT ?2 OFFSET ?3"
    );
    let mut stmt = conn
        .prepare(&lesson_sql)
        .map_err(|e| format!("Prepare lesson batch error: {e}"))?;
    let lesson_words: Vec<AdaptiveWordItem> = stmt
        .query_map(params![lvl, page_size as i64, offset as i64], map_word_row)
        .map_err(|e| format!("Query lesson batch error: {e}"))?
        .filter_map(Result::ok)
        .map(|w| AdaptiveWordItem {
            word: w,
            is_review_from_lower_level: false,
        })
        .collect();

    // 25% priority review slots from previously studied words (same level or unlocked lower levels)
    let review_target = ((lesson_words.len() as f64) * 0.25).round().max(2.0) as i64;
    let level_pos = LEVEL_ORDER.iter().position(|&l| l == lvl).unwrap_or(0);
    let eligible_levels: Vec<&str> = LEVEL_ORDER[..=level_pos].to_vec();
    let ph: String = eligible_levels
        .iter()
        .enumerate()
        .map(|(i, _)| format!("?{}", i + 2))
        .collect::<Vec<_>>()
        .join(", ");

    let rev_sql = format!(
        "{base_select}
         WHERE w.hsk_level IN ({ph})
           AND COALESCE(s.reps, 0) >= 1
         ORDER BY (
             (COALESCE(s.error_count, 0) * 3)
             + (CASE WHEN s.read_due IS NOT NULL AND s.read_due <= ?1 THEN 5 ELSE 0 END)
             + (CASE WHEN COALESCE(s.last_rating, '') = 'hard' THEN 2 ELSE 0 END)
             + (CASE WHEN s.updated_at IS NOT NULL AND julianday('now') - julianday(s.updated_at) >= 7 THEN 2 ELSE 0 END)
         ) DESC, RANDOM()
         LIMIT {review_target}"
    );
    let mut rev_vals: Vec<rusqlite::types::Value> = vec![now_iso.into()];
    for l in eligible_levels {
        rev_vals.push(l.to_string().into());
    }
    let mut rev_stmt = conn
        .prepare(&rev_sql)
        .map_err(|e| format!("Prepare lesson review error: {e}"))?;
    let review_words: Vec<AdaptiveWordItem> = rev_stmt
        .query_map(rusqlite::params_from_iter(rev_vals), map_word_row)
        .map_err(|e| format!("Query lesson review error: {e}"))?
        .filter_map(Result::ok)
        .filter(|rw| !lesson_words.iter().any(|lw| lw.word.id == rw.id))
        .map(|w| AdaptiveWordItem {
            word: w,
            is_review_from_lower_level: true,
        })
        .collect();

    // Interleave review words naturally (~every 4 new words)
    let mut combined: Vec<AdaptiveWordItem> =
        Vec::with_capacity(lesson_words.len() + review_words.len());
    let mut r_iter = review_words.into_iter();
    for (idx, lw) in lesson_words.into_iter().enumerate() {
        combined.push(lw);
        if (idx + 1) % 4 == 0 {
            if let Some(rw) = r_iter.next() {
                combined.push(rw);
            }
        }
    }
    combined.extend(r_iter);

    Ok(AdaptiveBatchPayload {
        active_level: lvl.to_string(),
        mode: "lesson".to_string(),
        words: combined,
        translations: Vec::new(),
    })
}

#[tauri::command]
pub fn get_active_level(state: State<'_, DbState>) -> Result<String, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl: String = conn
        .query_row(
            "SELECT value FROM app_settings WHERE key = 'active_level'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "1".to_string());
    Ok(lvl)
}

#[tauri::command]
pub fn set_active_level(state: State<'_, DbState>, level: String) -> Result<String, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let clean = level.trim().to_string();
    let valid = if LEVEL_ORDER.contains(&clean.as_str()) || clean == "all" {
        clean
    } else {
        "1".to_string()
    };
    conn.execute(
        "INSERT INTO app_settings (key, value) VALUES ('active_level', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![valid],
    )
    .map_err(|e| format!("Failed to save active_level: {e}"))?;
    Ok(valid)
}

pub fn build_adaptive_batch_internal(
    conn: &Connection,
    active_level: &str,
    mode: &str,
    limit: usize,
) -> Result<AdaptiveBatchPayload, String> {
    let lvl = active_level.trim();
    let lim = limit.clamp(1, 50);
    let now_iso = Utc::now().to_rfc3339();

    let level_pos = LEVEL_ORDER.iter().position(|&l| l == lvl);
    let has_lower_levels = matches!(level_pos, Some(p) if p > 0);

    let (current_target, lower_target) = if has_lower_levels {
        let lower_cnt = ((lim as f64) * 0.25).round() as usize;
        let cur_cnt = lim.saturating_sub(lower_cnt);
        (cur_cnt, lower_cnt)
    } else {
        (lim, 0)
    };

    let base_select = "
        SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
               w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
               w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
               COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
        FROM words w
        LEFT JOIN srs_progress s ON w.id = s.word_id
    ";

    let dictation_filter = if mode == "dictation" {
        " AND TRIM(w.example_zh) != '' AND TRIM(w.example_vi) != '' "
    } else {
        ""
    };

    let mut current_words: Vec<AdaptiveWordItem> = Vec::new();
    if lvl.is_empty() || lvl.eq_ignore_ascii_case("all") {
        let sql = format!(
            "{base_select} WHERE 1=1 {dictation_filter} ORDER BY CASE COALESCE(s.status, 'new') WHEN 'new' THEN 0 WHEN 'learning' THEN 1 WHEN 'review' THEN 2 ELSE 3 END, RANDOM() LIMIT ?1"
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare all adaptive error: {e}"))?;
        let rows = stmt
            .query_map(params![lim as i64], map_word_row)
            .map_err(|e| format!("Query all adaptive error: {e}"))?;
        for r in rows.flatten() {
            current_words.push(AdaptiveWordItem {
                word: r,
                is_review_from_lower_level: false,
            });
        }
    } else {
        let sql = format!(
            "{base_select} WHERE w.hsk_level = ?1 {dictation_filter} ORDER BY CASE COALESCE(s.status, 'new') WHEN 'new' THEN 0 WHEN 'learning' THEN 1 WHEN 'review' THEN 2 ELSE 3 END, RANDOM() LIMIT ?2"
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare cur adaptive error: {e}"))?;
        let rows = stmt
            .query_map(params![lvl, current_target as i64], map_word_row)
            .map_err(|e| format!("Query cur adaptive error: {e}"))?;
        for r in rows.flatten() {
            current_words.push(AdaptiveWordItem {
                word: r,
                is_review_from_lower_level: false,
            });
        }
    }

    let mut lower_words: Vec<AdaptiveWordItem> = Vec::new();
    if lower_target > 0 {
        if let Some(pos) = level_pos {
            let lower_levels = &LEVEL_ORDER[..pos];
            let placeholders: String = lower_levels
                .iter()
                .enumerate()
                .map(|(i, _)| format!("?{}", i + 3))
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!(
                "{base_select}
                 WHERE w.hsk_level IN ({placeholders}) {dictation_filter}
                 ORDER BY (
                     (COALESCE(s.error_count, 0) * 3)
                     + (CASE WHEN s.read_due IS NOT NULL AND s.read_due <= ?1 THEN 5 ELSE 0 END)
                     + (CASE WHEN COALESCE(s.last_rating, '') = 'hard' THEN 2 ELSE 0 END)
                     + (CASE WHEN s.updated_at IS NOT NULL AND julianday('now') - julianday(s.updated_at) >= 7 THEN 2 ELSE 0 END)
                 ) DESC,
                 COALESCE(s.lapses, 0) DESC,
                 RANDOM()
                 LIMIT ?2"
            );
            let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare lower adaptive error: {e}"))?;
            let mut dyn_params: Vec<&dyn rusqlite::ToSql> = Vec::new();
            let lim_i64 = lower_target as i64;
            dyn_params.push(&now_iso);
            dyn_params.push(&lim_i64);
            for l in lower_levels {
                dyn_params.push(l);
            }
            let rows = stmt
                .query_map(rusqlite::params_from_iter(dyn_params), map_word_row)
                .map_err(|e| format!("Query lower adaptive error: {e}"))?;
            for r in rows.flatten() {
                lower_words.push(AdaptiveWordItem {
                    word: r,
                    is_review_from_lower_level: true,
                });
            }
        }
    }

    // Xáo trộn xen kẽ 75% mới + 25% ôn cũ rải đều trong phiên học
    let mut combined_words = Vec::with_capacity(current_words.len() + lower_words.len());
    combined_words.extend(current_words);
    combined_words.extend(lower_words);
    shuffle_vec(&mut combined_words, 2026);

    let translations = if mode == "translation" {
        collect_verified_translation_items(&conn, lvl, lim)?
    } else {
        Vec::new()
    };

    Ok(AdaptiveBatchPayload {
        active_level: lvl.to_string(),
        mode: mode.to_string(),
        words: combined_words,
        translations,
    })
}

#[tauri::command]
pub fn get_adaptive_batch(
    state: State<'_, DbState>,
    active_level: String,
    mode: String,
    limit: Option<usize>,
) -> Result<AdaptiveBatchPayload, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let mut payload = build_adaptive_batch_internal(&conn, &active_level, &mode, limit.unwrap_or(20))?;
    if mode.trim() == "typing" {
        let mut word_list: Vec<WordWithSrs> = payload.words.iter().map(|item| item.word.clone()).collect();
        populate_sprint_accepted_answers(&conn, &mut word_list);
        for (item, updated) in payload.words.iter_mut().zip(word_list.into_iter()) {
            item.word = updated;
        }
    }
    Ok(payload)
}

#[tauri::command]
pub fn get_weak_words(
    state: State<'_, DbState>,
    hsk_level: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<WeakWord>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let max_rows = limit.unwrap_or(20).clamp(1, 200) as i64;
    let level_filter = hsk_level
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s != "all");

    let sql_base = "
        SELECT
            w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
            w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
            w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
            COALESCE(s.error_count, 0) AS error_count,
            s.last_error_at,
            s.last_error_source
        FROM srs_progress s
        JOIN words w ON w.id = s.word_id
        WHERE COALESCE(s.error_count, 0) > 0
    ";

    let map_row = |r: &rusqlite::Row| -> rusqlite::Result<WeakWord> {
        Ok(WeakWord {
            id: r.get(0)?,
            hsk_level: r.get(1)?,
            hanzi: r.get(2)?,
            pinyin: r.get(3)?,
            pinyin_plain: r.get(4)?,
            pinyin_tone_num: r.get(5)?,
            han_viet: r.get(6)?,
            part_of_speech: r.get(7)?,
            meaning_vi: r.get(8)?,
            measure_word: r.get(9)?,
            usage_note: r.get(10)?,
            example_zh: r.get(11)?,
            example_pinyin: r.get(12)?,
            example_vi: r.get(13)?,
            audio_word: r.get(14)?,
            audio_example: r.get(15)?,
            error_count: r.get(16)?,
            last_error_at: r.get(17)?,
            last_error_source: r.get(18)?,
        })
    };

    if let Some(lvl) = level_filter {
        let sql = format!(
            "{sql_base} AND w.hsk_level = ?1 ORDER BY s.error_count DESC, s.last_error_at DESC LIMIT ?2"
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare weak words error: {e}"))?;
        let items: Vec<WeakWord> = stmt
            .query_map(params![lvl, max_rows], map_row)
            .map_err(|e| format!("Query weak words error: {e}"))?
            .filter_map(Result::ok)
            .collect();
        Ok(items)
    } else {
        let sql = format!(
            "{sql_base}
             AND EXISTS (
                 SELECT 1 FROM level_progress lp
                 WHERE lp.hsk_level = w.hsk_level AND lp.is_unlocked = 1
             )
             ORDER BY s.error_count DESC, s.last_error_at DESC
             LIMIT ?1"
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| format!("Prepare weak words error: {e}"))?;
        let items: Vec<WeakWord> = stmt
            .query_map(params![max_rows], map_row)
            .map_err(|e| format!("Query weak words error: {e}"))?
            .filter_map(Result::ok)
            .collect();
        Ok(items)
    }
}

#[tauri::command]
pub fn get_weak_words_count(state: State<'_, DbState>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let cnt: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM srs_progress WHERE COALESCE(error_count, 0) > 0",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    Ok(cnt)
}

#[tauri::command]
pub fn get_due_count_for_level(
    state: State<'_, DbState>,
    hsk_level: String,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();
    let now_iso = Utc::now().to_rfc3339();
    let cnt: i64 = if lvl.is_empty() || lvl.eq_ignore_ascii_case("all") {
        conn.query_row(
            "SELECT COUNT(*) FROM srs_progress WHERE read_due IS NOT NULL AND read_due <= ?1",
            params![now_iso],
            |r| r.get(0),
        )
        .unwrap_or(0)
    } else {
        conn.query_row(
            "SELECT COUNT(*)
             FROM srs_progress s
             JOIN words w ON w.id = s.word_id
             WHERE w.hsk_level = ?1
               AND s.read_due IS NOT NULL
               AND s.read_due <= ?2",
            params![lvl, now_iso],
            |r| r.get(0),
        )
        .unwrap_or(0)
    };
    Ok(cnt)
}

#[tauri::command]
pub fn resolve_weak_word(state: State<'_, DbState>, word_id: i64) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let now_iso = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE srs_progress
         SET error_count = MAX(0, COALESCE(error_count, 0) - 1),
             updated_at = ?2
         WHERE word_id = ?1",
        params![word_id, now_iso],
    )
    .map_err(|e| format!("Failed to resolve weak word: {e}"))?;

    let remaining: i64 = conn
        .query_row(
            "SELECT COALESCE(error_count, 0) FROM srs_progress WHERE word_id = ?1",
            params![word_id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    award_bamboo_leaves(&conn, 2);
    Ok(remaining)
}

#[tauri::command]
pub fn record_sprint_wrong(state: State<'_, DbState>, word_id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    record_word_error(&conn, word_id, "sprint");
    Ok(())
}

fn read_sprint_best_internal(conn: &Connection, hsk_level: &str) -> SprintBestRecord {
    conn.query_row(
        "SELECT
            COALESCE(MAX(score), 0),
            COALESCE(MAX(wpm), 0),
            COALESCE(MAX(combo_max), 0),
            COUNT(*)
         FROM sprint_records
         WHERE hsk_level = ?1",
        params![hsk_level],
        |r| {
            Ok(SprintBestRecord {
                hsk_level: hsk_level.to_string(),
                best_score: r.get(0)?,
                best_wpm: r.get(1)?,
                best_combo: r.get(2)?,
                total_runs: r.get(3)?,
            })
        },
    )
    .unwrap_or(SprintBestRecord {
        hsk_level: hsk_level.to_string(),
        best_score: 0,
        best_wpm: 0,
        best_combo: 0,
        total_runs: 0,
    })
}

#[tauri::command]
pub fn get_sprint_best(
    state: State<'_, DbState>,
    hsk_level: String,
) -> Result<SprintBestRecord, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    Ok(read_sprint_best_internal(&conn, hsk_level.trim()))
}

#[tauri::command]
pub fn save_sprint_result(
    state: State<'_, DbState>,
    hsk_level: String,
    stage_index: Option<i64>,
    score: i64,
    correct_count: i64,
    wrong_count: i64,
    combo_max: i64,
) -> Result<SprintSaveResponse, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();
    let prev_best = read_sprint_best_internal(&conn, lvl);
    let wpm = correct_count.max(0);
    let now_iso = Utc::now().to_rfc3339();
    let today = today_str();

    conn.execute(
        "INSERT INTO sprint_records (hsk_level, score, correct_count, wrong_count, combo_max, wpm, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![lvl, score, correct_count, wrong_count, combo_max, wpm, now_iso],
    )
    .map_err(|e| format!("Failed to save sprint_records: {e}"))?;
    let record_id = conn.last_insert_rowid();

    ensure_today_stats(&conn, &today)?;
    let _ = conn.execute(
        "UPDATE study_stats
         SET typing_attempts = typing_attempts + ?2,
             typing_correct = typing_correct + ?3,
             reviewed_count = reviewed_count + ?3
         WHERE date = ?1",
        params![today, correct_count + wrong_count, correct_count],
    );

    let mut stage_passed = false;
    let mut leaves_earned = 0i64;
    if let Some(s_idx) = stage_index.filter(|&x| x > 0) {
        let stage_target: i64 = match lvl {
            "1" | "2" => 8,
            _ => 10,
        };
        let prev_passed: i64 = conn
            .query_row(
                "SELECT passed FROM stage_sprint_progress WHERE hsk_level = ?1 AND stage_index = ?2",
                params![lvl, s_idx],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let met = correct_count >= stage_target;
        stage_passed = met || prev_passed != 0;
        let completed_at = if met { Some(now_iso.clone()) } else { None };
        conn.execute(
            "INSERT INTO stage_sprint_progress (hsk_level, stage_index, best_correct, passed, completed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(hsk_level, stage_index) DO UPDATE SET
                 best_correct = MAX(stage_sprint_progress.best_correct, excluded.best_correct),
                 passed = MAX(stage_sprint_progress.passed, excluded.passed),
                 completed_at = COALESCE(stage_sprint_progress.completed_at, excluded.completed_at)",
            params![lvl, s_idx, correct_count, if met { 1 } else { 0 }, completed_at],
        )
        .map_err(|e| format!("Failed to update stage_sprint_progress: {e}"))?;

        if met && prev_passed == 0 {
            award_bamboo_leaves(&conn, 25);
            leaves_earned = 25;
        }
    }

    let level_target: i64 = match lvl {
        "1" | "2" => 10,
        _ => 12,
    };
    let met_level = correct_count >= level_target;
    let _ = conn.execute(
        "UPDATE level_progress
         SET sprint_best = MAX(COALESCE(sprint_best, 0), ?1),
             sprint_passed = MAX(COALESCE(sprint_passed, 0), ?2)
         WHERE hsk_level = ?3",
        params![correct_count, if met_level { 1 } else { 0 }, lvl],
    );
    let level_sprint_passed: bool = conn
        .query_row(
            "SELECT COALESCE(sprint_passed, 0) FROM level_progress WHERE hsk_level = ?1",
            params![lvl],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
        != 0;

    let best = read_sprint_best_internal(&conn, lvl);
    let is_new_best = score > prev_best.best_score && score > 0;

    Ok(SprintSaveResponse {
        record_id,
        wpm,
        is_new_best,
        best,
        stage_passed,
        level_sprint_passed,
        leaves_earned,
    })
}

#[tauri::command]
pub fn get_confusable_pairs(
    state: State<'_, DbState>,
    pair_type: Option<String>,
) -> Result<Vec<ConfusablePair>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let filter = pair_type
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s != "all");

    let map_row = |r: &rusqlite::Row| -> rusqlite::Result<ConfusablePair> {
        let items_str: String = r.get(4)?;
        let quiz_str: String = r.get(5)?;
        let items: Vec<ConfusableItem> = serde_json::from_str(&items_str).unwrap_or_default();
        let quick_quiz: Vec<ConfusableQuickQuiz> =
            serde_json::from_str(&quiz_str).unwrap_or_default();
        Ok(ConfusablePair {
            id: r.get(0)?,
            hsk_level: r.get(1)?,
            pair_type: r.get(2)?,
            title: r.get(3)?,
            items,
            quick_quiz,
        })
    };

    if let Some(pt) = filter {
        let mut stmt = conn
            .prepare(
                "SELECT id, hsk_level, pair_type, title, items_json, quick_quiz_json
                 FROM confusable_pairs
                 WHERE pair_type = ?1
                 ORDER BY id ASC",
            )
            .map_err(|e| format!("Prepare confusable_pairs error: {e}"))?;
        let out = stmt
            .query_map(params![pt], map_row)
            .map_err(|e| format!("Query confusable_pairs error: {e}"))?
            .filter_map(Result::ok)
            .collect();
        Ok(out)
    } else {
        let mut stmt = conn
            .prepare(
                "SELECT id, hsk_level, pair_type, title, items_json, quick_quiz_json
                 FROM confusable_pairs
                 ORDER BY id ASC",
            )
            .map_err(|e| format!("Prepare confusable_pairs error: {e}"))?;
        let out = stmt
            .query_map([], map_row)
            .map_err(|e| format!("Query confusable_pairs error: {e}"))?
            .filter_map(Result::ok)
            .collect();
        Ok(out)
    }
}

fn item_matches_hanzi(item_hanzi: &str, target: &str) -> bool {
    let base = item_hanzi.split('(').next().unwrap_or(item_hanzi).trim();
    if base == target {
        return true;
    }
    base.split('/').any(|part| part.trim() == target)
}

#[tauri::command]
pub fn get_confusable_for_word(
    state: State<'_, DbState>,
    hanzi: String,
) -> Result<Vec<ConfusablePair>, String> {
    let target = hanzi.trim();
    if target.is_empty() {
        return Ok(Vec::new());
    }
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, hsk_level, pair_type, title, items_json, quick_quiz_json
             FROM confusable_pairs
             ORDER BY id ASC",
        )
        .map_err(|e| format!("Prepare confusable_for_word error: {e}"))?;

    let rows: Vec<ConfusablePair> = stmt
        .query_map([], |r| {
            let items_str: String = r.get(4)?;
            let quiz_str: String = r.get(5)?;
            let items: Vec<ConfusableItem> = serde_json::from_str(&items_str).unwrap_or_default();
            let quick_quiz: Vec<ConfusableQuickQuiz> =
                serde_json::from_str(&quiz_str).unwrap_or_default();
            Ok(ConfusablePair {
                id: r.get(0)?,
                hsk_level: r.get(1)?,
                pair_type: r.get(2)?,
                title: r.get(3)?,
                items,
                quick_quiz,
            })
        })
        .map_err(|e| format!("Query confusable_for_word error: {e}"))?
        .filter_map(Result::ok)
        .filter(|p| p.items.iter().any(|it| item_matches_hanzi(&it.hanzi, target)))
        .collect();

    Ok(rows)
}

fn read_panda_profile_internal(conn: &Connection) -> Result<PandaProfile, String> {
    let _ = conn.execute(
        "INSERT OR IGNORE INTO panda_profile (id, bamboo_leaves, total_earned, active_theme, unlocked_themes_json)
         VALUES (1, 0, 0, 'cream', '[\"cream\"]')",
        [],
    );
    conn.query_row(
        "SELECT bamboo_leaves, total_earned, COALESCE(active_theme, 'cream'), COALESCE(unlocked_themes_json, '[\"cream\"]'), COALESCE(streak_freezes, 0)
         FROM panda_profile WHERE id = 1",
        [],
        |r| {
            let unlocked_str: String = r.get(3)?;
            let mut unlocked_themes: Vec<String> = serde_json::from_str(&unlocked_str)
                .unwrap_or_else(|_| vec!["cream".to_string()])
                .into_iter()
                .map(|t| {
                    if t == "night" || t == "starry_night" {
                        "peach_sunset".to_string()
                    } else {
                        t
                    }
                })
                .collect();
            if !unlocked_themes.iter().any(|t| t == "cream") {
                unlocked_themes.insert(0, "cream".to_string());
            }
            let raw_active: String = r.get(2)?;
            let mapped_active = if raw_active == "night" || raw_active == "starry_night" {
                "peach_sunset".to_string()
            } else {
                raw_active
            };
            let active_theme = if theme_cost(&mapped_active).is_some() {
                mapped_active
            } else {
                "cream".to_string()
            };
            let all_themes = vec![
                "cream".to_string(),
                "matcha".to_string(),
                "sakura".to_string(),
                "sky".to_string(),
                "sunny".to_string(),
                "lavender".to_string(),
                "peach_sunset".to_string(),
                "gold".to_string(),
            ];
            Ok(PandaProfile {
                bamboo_leaves: r.get(0)?,
                total_earned: r.get(1)?,
                active_theme,
                unlocked_themes: all_themes,
                streak_freezes: r.get(4)?,
            })
        },
    )
    .map_err(|e| format!("Failed to read panda_profile: {e}"))
}

fn theme_cost(theme_id: &str) -> Option<i64> {
    match theme_id {
        "cream" | "matcha" | "sakura" | "sky" | "sunny" | "lavender" | "peach_sunset" | "gold" => {
            Some(0)
        }
        _ => None,
    }
}

#[tauri::command]
pub fn get_panda_profile(state: State<'_, DbState>) -> Result<PandaProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    read_panda_profile_internal(&conn)
}

#[tauri::command]
pub fn unlock_panda_theme(
    state: State<'_, DbState>,
    theme_id: String,
    _free_preview: Option<bool>,
) -> Result<PandaProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let id = theme_id.trim();
    if theme_cost(id).is_none() {
        return Err(format!("Giao diện không hợp lệ: {id}"));
    }
    let _ = read_panda_profile_internal(&conn)?;
    conn.execute(
        "UPDATE panda_profile SET active_theme = ?1 WHERE id = 1",
        params![id],
    )
    .map_err(|e| format!("Failed to apply theme: {e}"))?;

    read_panda_profile_internal(&conn)
}

#[tauri::command]
pub fn apply_panda_theme(
    state: State<'_, DbState>,
    theme_id: String,
    _free_preview: Option<bool>,
) -> Result<PandaProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let id = theme_id.trim();
    if theme_cost(id).is_none() {
        return Err(format!("Giao diện không hợp lệ: {id}"));
    }
    let _ = read_panda_profile_internal(&conn)?;
    conn.execute(
        "UPDATE panda_profile SET active_theme = ?1 WHERE id = 1",
        params![id],
    )
    .map_err(|e| format!("Failed to apply theme: {e}"))?;

    read_panda_profile_internal(&conn)
}

#[tauri::command]
pub fn dev_add_bamboo_leaves(
    state: State<'_, DbState>,
    amount: i64,
) -> Result<PandaProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let _ = conn.execute("INSERT OR IGNORE INTO panda_profile (id) VALUES (1)", []);
    let added = amount.max(0);
    conn.execute(
        "UPDATE panda_profile
         SET bamboo_leaves = bamboo_leaves + ?1,
             total_earned = total_earned + ?1
         WHERE id = 1",
        params![added],
    )
    .map_err(|e| format!("Failed to add bamboo leaves: {e}"))?;
    read_panda_profile_internal(&conn)
}

#[tauri::command]
pub fn dev_reset_bamboo_leaves(state: State<'_, DbState>) -> Result<PandaProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let _ = conn.execute("INSERT OR IGNORE INTO panda_profile (id) VALUES (1)", []);
    conn.execute(
        "UPDATE panda_profile SET bamboo_leaves = 0 WHERE id = 1",
        [],
    )
    .map_err(|e| format!("Failed to reset bamboo leaves: {e}"))?;
    read_panda_profile_internal(&conn)
}

#[tauri::command]
pub fn export_user_backup(
    state: State<'_, DbState>,
    dest_path: String,
) -> Result<String, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let dest = PathBuf::from(dest_path.trim());
    if dest.exists() {
        let _ = std::fs::remove_file(&dest);
    }
    conn.execute("VACUUM main INTO ?1", params![dest.to_string_lossy().as_ref()])
        .map_err(|e| format!("Không thể xuất file sao lưu: {e}"))?;
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub fn import_user_backup(
    app: AppHandle,
    state: State<'_, DbState>,
    src_path: String,
) -> Result<String, String> {
    let src = PathBuf::from(src_path.trim());
    if !src.exists() {
        return Err("File sao lưu không tồn tại.".to_string());
    }

    // 1. Validate SQLite integrity before touching live user.db
    {
        let check_conn =
            Connection::open(&src).map_err(|e| format!("Không thể mở file sao lưu: {e}"))?;
        let integrity: String = check_conn
            .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
            .map_err(|e| format!("File sao lưu không hợp lệ: {e}"))?;
        if integrity.to_lowercase() != "ok" {
            return Err(format!("Kiểm tra toàn vẹn thất bại: {integrity}"));
        }
        let has_tables: i64 = check_conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('srs_progress', 'level_progress')",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if has_tables < 2 {
            return Err("File sao lưu không đúng định dạng user.db của Panda HSK.".to_string());
        }
    }

    // 2. Create user.db.bak safety copy
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Unable to resolve app data dir: {e}"))?;
    let bak_path = app_data_dir.join("user.db.bak");
    if bak_path.exists() {
        let _ = std::fs::remove_file(&bak_path);
    }

    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    conn.execute("VACUUM main INTO ?1", params![bak_path.to_string_lossy().as_ref()])
        .map_err(|e| format!("Không thể tạo bản dự phòng user.db.bak: {e}"))?;

    // 3. Attach backup and restore all user tables atomically
    conn.execute(
        "ATTACH DATABASE ?1 AS backup_src",
        params![src.to_string_lossy().as_ref()],
    )
    .map_err(|e| format!("Không thể gắn file sao lưu: {e}"))?;

    let restore_res = (|| -> Result<(), String> {
        conn.execute_batch("BEGIN IMMEDIATE;")
            .map_err(|e| format!("Begin restore error: {e}"))?;

        let tables = [
            "srs_progress",
            "study_stats",
            "level_progress",
            "test_attempts",
            "exam_attempts",
            "app_settings",
            "sprint_records",
            "panda_profile",
        ];
        for tbl in tables {
            let exists: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM backup_src.sqlite_master WHERE type='table' AND name=?1",
                    params![tbl],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            if exists == 0 {
                continue;
            }
            conn.execute(&format!("DELETE FROM main.{tbl}"), [])
                .map_err(|e| format!("Clear {tbl} error: {e}"))?;
            if tbl == "srs_progress" {
                conn.execute(
                    "INSERT INTO main.srs_progress (word_id, read_stability, read_difficulty, read_due, type_stability, type_difficulty, type_due, reps, lapses, error_count, last_error_at, last_error_source, status, updated_at)
                     SELECT word_id, read_stability, read_difficulty, read_due, type_stability, type_difficulty, type_due, reps, lapses, COALESCE(error_count, 0), last_error_at, last_error_source, status, updated_at FROM backup_src.srs_progress",
                    [],
                )
                .map_err(|e| format!("Restore srs_progress error: {e}"))?;
            } else {
                conn.execute(
                    &format!("INSERT INTO main.{tbl} SELECT * FROM backup_src.{tbl}"),
                    [],
                )
                .map_err(|e| format!("Restore {tbl} error: {e}"))?;
            }
        }

        conn.execute_batch("COMMIT;")
            .map_err(|e| format!("Commit restore error: {e}"))?;
        Ok(())
    })();

    if restore_res.is_err() {
        let _ = conn.execute_batch("ROLLBACK;");
    }
    let _ = conn.execute("DETACH DATABASE backup_src", []);
    restore_res?;

    Ok(bak_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn record_dictation_result(
    state: State<'_, DbState>,
    word_id: i64,
    accuracy_percent: f64,
) -> Result<StudyStats, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let today = today_str();
    ensure_today_stats(&conn, &today)?;

    if accuracy_percent >= 90.0 {
        award_bamboo_leaves(&conn, 3);
        conn.execute(
            "UPDATE study_stats
             SET reviewed_count = reviewed_count + 1,
                 typing_attempts = typing_attempts + 1,
                 typing_correct = typing_correct + 1,
                 streak = streak + 1
             WHERE date = ?1",
            params![today],
        )
        .map_err(|e| format!("Update dictation stats error: {e}"))?;
    } else if accuracy_percent < 80.0 {
        record_word_error(&conn, word_id, "dictation");
        conn.execute(
            "UPDATE study_stats
             SET reviewed_count = reviewed_count + 1,
                 typing_attempts = typing_attempts + 1,
                 streak = 0
             WHERE date = ?1",
            params![today],
        )
        .map_err(|e| format!("Update dictation stats error: {e}"))?;
    } else {
        conn.execute(
            "UPDATE study_stats
             SET reviewed_count = reviewed_count + 1,
                 typing_attempts = typing_attempts + 1,
                 typing_correct = typing_correct + 1
             WHERE date = ?1",
            params![today],
        )
        .map_err(|e| format!("Update dictation stats error: {e}"))?;
    }

    ensure_today_stats(&conn, &today)
}

fn normalize_vip_name(raw: &str) -> String {
    raw.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn normalize_birth_date(raw: &str) -> String {
    let s = raw.trim();
    let parts: Vec<&str> = s.split(|c| c == '/' || c == '-').collect();
    if parts.len() == 3 {
        if parts[0].len() == 4 {
            return format!("{}-{:0>2}-{:0>2}", parts[0], parts[1], parts[2]);
        }
        if parts[2].len() == 4 {
            return format!("{}-{:0>2}-{:0>2}", parts[2], parts[1], parts[0]);
        }
    }
    s.to_string()
}

fn is_vip_oanh_match(name: &str, birth_date: &str) -> bool {
    let norm = normalize_vip_name(name);
    let bdate = normalize_birth_date(birth_date);
    // Match both NFC 'lâm oanh', NFD 'la\u{0302}m oanh', and unaccented 'lam oanh'
    let name_ok = norm == "lâm oanh" || norm == "la\u{0302}m oanh" || norm == "lam oanh";
    name_ok && bdate == "2003-09-15"
}

fn read_user_profile_internal(conn: &Connection) -> Result<UserProfile, String> {
    let _ = conn.execute("INSERT OR IGNORE INTO user_profile (id) VALUES (1)", []);
    let mut prof = conn
        .query_row(
            "SELECT display_name, birth_date, self_reported_level, verified_level,
                    terms_accepted, terms_accepted_at, onboarding_completed, tour_completed,
                    COALESCE(is_vip_oanh, 0), COALESCE(vip_gift_claimed, 0), COALESCE(birthday_shown_year, 0),
                    COALESCE(shown_unlock_levels_json, '[\"1\"]')
             FROM user_profile WHERE id = 1",
            [],
            |r| {
                let shown_str: String = r.get(11)?;
                let shown_unlock_levels: Vec<String> =
                    serde_json::from_str(&shown_str).unwrap_or_else(|_| vec!["1".to_string()]);
                Ok(UserProfile {
                    display_name: r.get(0)?,
                    birth_date: r.get(1)?,
                    self_reported_level: r.get(2)?,
                    verified_level: r.get(3)?,
                    terms_accepted: r.get::<_, i64>(4)? != 0,
                    terms_accepted_at: r.get(5)?,
                    onboarding_completed: r.get::<_, i64>(6)? != 0,
                    tour_completed: r.get::<_, i64>(7)? != 0,
                    is_vip_oanh: r.get::<_, i64>(8)? != 0,
                    vip_gift_claimed: r.get::<_, i64>(9)? != 0,
                    birthday_shown_year: r.get(10)?,
                    shown_unlock_levels,
                })
            },
        )
        .map_err(|e| format!("Failed to read user_profile: {e}"))?;

    if !prof.is_vip_oanh && is_vip_oanh_match(&prof.display_name, &prof.birth_date) {
        let _ = conn.execute("UPDATE user_profile SET is_vip_oanh = 1 WHERE id = 1", []);
        prof.is_vip_oanh = true;
    }

    Ok(prof)
}

#[tauri::command]
pub fn get_user_profile(state: State<'_, DbState>) -> Result<UserProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    read_user_profile_internal(&conn)
}

#[tauri::command]
pub fn save_onboarding_profile(
    state: State<'_, DbState>,
    display_name: String,
    birth_date: String,
    self_reported_level: String,
) -> Result<UserProfile, String> {
    let name = display_name.trim().to_string();
    if name.chars().count() < 2 {
        return Err("Họ tên / Biệt danh phải có ít nhất 2 ký tự.".to_string());
    }
    let bdate = normalize_birth_date(&birth_date);
    let parsed_date = chrono::NaiveDate::parse_from_str(&bdate, "%Y-%m-%d")
        .map_err(|_| "Ngày sinh không hợp lệ (định dạng YYYY-MM-DD).".to_string())?;
    if parsed_date > Local::now().date_naive() {
        return Err("Ngày sinh không được ở tương lai.".to_string());
    }
    let lvl = self_reported_level.trim().to_string();
    let allowed = ["beginner", "1", "2", "3", "4", "5", "6", "7-9"];
    if !allowed.contains(&lvl.as_str()) {
        return Err(format!("Trình độ không hợp lệ: {lvl}"));
    }

    let is_vip = is_vip_oanh_match(&name, &bdate);

    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let _ = conn.execute("INSERT OR IGNORE INTO user_profile (id) VALUES (1)", []);
    conn.execute(
        "UPDATE user_profile
         SET display_name = ?1,
             birth_date = ?2,
             self_reported_level = ?3,
             is_vip_oanh = ?4
         WHERE id = 1",
        params![name, bdate, lvl, if is_vip { 1 } else { 0 }],
    )
    .map_err(|e| format!("Failed to save user_profile: {e}"))?;

    read_user_profile_internal(&conn)
}

#[tauri::command]
pub fn claim_vip_gift(state: State<'_, DbState>) -> Result<UserProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let prof = read_user_profile_internal(&conn)?;
    if prof.is_vip_oanh && !prof.vip_gift_claimed {
        conn.execute(
            "UPDATE user_profile SET vip_gift_claimed = 1 WHERE id = 1",
            [],
        )
        .map_err(|e| format!("Failed to mark vip_gift_claimed: {e}"))?;
    }
    read_user_profile_internal(&conn)
}

#[tauri::command]
pub fn reset_onboarding_for_rename(state: State<'_, DbState>) -> Result<UserProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let _ = conn.execute("INSERT OR IGNORE INTO user_profile (id) VALUES (1)", []);
    conn.execute(
        "UPDATE user_profile
         SET onboarding_completed = 0,
             terms_accepted = 0,
             terms_accepted_at = NULL,
             is_vip_oanh = 0,
             vip_gift_claimed = 0
         WHERE id = 1",
        [],
    )
    .map_err(|e| format!("Không thể đặt lại hồ sơ để đổi tên: {e}"))?;
    read_user_profile_internal(&conn)
}

#[tauri::command]
pub fn mark_birthday_shown(
    state: State<'_, DbState>,
    year: i32,
) -> Result<UserProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    conn.execute(
        "UPDATE user_profile SET birthday_shown_year = ?1 WHERE id = 1",
        params![year],
    )
    .map_err(|e| format!("Failed to update birthday_shown_year: {e}"))?;
    read_user_profile_internal(&conn)
}

#[tauri::command]
pub fn mark_unlock_celebration_shown(
    state: State<'_, DbState>,
    level: String,
) -> Result<UserProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let mut prof = read_user_profile_internal(&conn)?;
    let lvl = level.trim().to_string();
    if !lvl.is_empty() && !prof.shown_unlock_levels.iter().any(|x| x == &lvl) {
        prof.shown_unlock_levels.push(lvl);
        let json = serde_json::to_string(&prof.shown_unlock_levels)
            .unwrap_or_else(|_| "[\"1\"]".to_string());
        conn.execute(
            "UPDATE user_profile SET shown_unlock_levels_json = ?1 WHERE id = 1",
            params![json],
        )
        .map_err(|e| format!("Failed to update shown_unlock_levels_json: {e}"))?;
    }
    read_user_profile_internal(&conn)
}

#[tauri::command]
pub fn accept_terms_and_finish_onboarding(
    state: State<'_, DbState>,
) -> Result<UserProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let prof = read_user_profile_internal(&conn)?;
    if prof.display_name.trim().chars().count() < 2 || prof.birth_date.trim().is_empty() {
        return Err("Vui lòng hoàn thành Bước ① (Thông tin & Trình độ) trước.".to_string());
    }
    let now_iso = Utc::now().to_rfc3339();
    let is_beginner = prof.self_reported_level == "beginner";
    let verified = if is_beginner {
        "1".to_string()
    } else {
        prof.verified_level.clone()
    };

    conn.execute(
        "UPDATE user_profile
         SET terms_accepted = 1,
             terms_accepted_at = ?1,
             onboarding_completed = 1,
             verified_level = ?2
         WHERE id = 1",
        params![now_iso, verified],
    )
    .map_err(|e| format!("Failed to finish onboarding: {e}"))?;

    if is_beginner {
        let _ = conn.execute(
            "INSERT OR REPLACE INTO app_settings (key, value) VALUES ('active_level', '1')",
            [],
        );
    }

    read_user_profile_internal(&conn)
}

#[tauri::command]
pub fn complete_tour(state: State<'_, DbState>) -> Result<UserProfile, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    conn.execute("UPDATE user_profile SET tour_completed = 1 WHERE id = 1", [])
        .map_err(|e| format!("Failed to update tour_completed: {e}"))?;
    read_user_profile_internal(&conn)
}

#[tauri::command]
pub fn generate_placement_test(
    state: State<'_, DbState>,
    target_level: String,
) -> Result<Vec<TestQuestion>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let tgt = target_level.trim();
    let pos = LEVEL_ORDER
        .iter()
        .position(|&l| l == tgt)
        .ok_or_else(|| format!("Invalid target_level: {tgt}"))?;
    let included = &LEVEL_ORDER[..=pos];

    let ph: String = included
        .iter()
        .enumerate()
        .map(|(i, _)| format!("?{}", i + 1))
        .collect::<Vec<_>>()
        .join(", ");

    let sql = format!(
        "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
         FROM words w
         LEFT JOIN srs_progress s ON w.id = s.word_id
         WHERE w.hsk_level IN ({ph})
         ORDER BY CASE WHEN w.hsk_level = ?{} THEN 0 ELSE 1 END, RANDOM()
         LIMIT 80",
        included.len() + 1
    );

    let mut vals: Vec<rusqlite::types::Value> =
        included.iter().map(|l| l.to_string().into()).collect();
    vals.push(tgt.to_string().into());

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Prepare placement test error: {e}"))?;
    let pool: Vec<WordWithSrs> = stmt
        .query_map(rusqlite::params_from_iter(vals), map_word_row)
        .map_err(|e| format!("Query placement test error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    if pool.len() < 8 {
        return Err("Chưa đủ từ vựng để sinh bài kiểm tra xếp lớp.".to_string());
    }

    let mut questions = Vec::new();
    let mut used_hanzi: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut used_prompts: std::collections::HashSet<String> = std::collections::HashSet::new();
    let total_q = 15.min(pool.len());

    let mut unique_pool: Vec<&WordWithSrs> = Vec::new();
    for w in &pool {
        if used_hanzi.insert(w.hanzi.clone()) {
            unique_pool.push(w);
        }
        if unique_pool.len() >= total_q {
            break;
        }
    }

    for (idx, w) in unique_pool.into_iter().enumerate() {
        let mut distractors: Vec<&WordWithSrs> = pool
            .iter()
            .filter(|o| o.id != w.id && o.hanzi != w.hanzi && o.meaning_vi != w.meaning_vi)
            .collect();
        shuffle_vec(&mut distractors, idx as u64 + 31);
        let d3: Vec<&WordWithSrs> = distractors.into_iter().take(3).collect();

        let has_valid_cloze = crate::exam_generator::is_valid_target_word(w)
            && !w.example_zh.trim().is_empty()
            && !w.example_vi.trim().is_empty()
            && w.example_zh.contains(&w.hanzi)
            && crate::exam_generator::is_valid_example_sentence(&w.example_zh);

        if idx >= 6 && idx < 11 && has_valid_cloze {
            let cloze = w.example_zh.replacen(&w.hanzi, " ______ ", 1);
            if used_prompts.insert(cloze.clone()) {
                let mut opts = vec![w.hanzi.clone()];
                for d in d3 {
                    opts.push(d.hanzi.clone());
                }
                shuffle_vec(&mut opts, idx as u64 + 97);
                questions.push(TestQuestion {
                    id: (idx + 1) as i64,
                    kind: "cloze_mc".to_string(),
                    prompt: cloze,
                    prompt_sub: w.example_vi.clone(),
                    hanzi: w.hanzi.clone(),
                    pinyin: w.pinyin.clone(),
                    pinyin_tone_num: w.pinyin_tone_num.clone(),
                    audio_word: w.audio_word.clone(),
                    options: opts,
                    correct_answer: w.hanzi.clone(),
                    explanation: format!("Đáp án: {} ({}) — {}", w.hanzi, w.pinyin, w.meaning_vi),
                });
                continue;
            }
        }

        if idx < 11 {
            // Meaning / Pinyin MC (no blind cloze templates)
            if used_prompts.insert(w.hanzi.clone()) {
                let mut opts = vec![w.meaning_vi.clone()];
                for d in d3 {
                    if !opts.contains(&d.meaning_vi) {
                        opts.push(d.meaning_vi.clone());
                    }
                }
                shuffle_vec(&mut opts, idx as u64 + 71);
                questions.push(TestQuestion {
                    id: (idx + 1) as i64,
                    kind: "meaning_mc".to_string(),
                    prompt: w.hanzi.clone(),
                    prompt_sub: if tgt == "1" || tgt == "2" {
                        format!("Pinyin: {}", w.pinyin)
                    } else {
                        format!("HSK {} • Chọn nghĩa tiếng Việt đúng", w.hsk_level)
                    },
                    hanzi: w.hanzi.clone(),
                    pinyin: w.pinyin.clone(),
                    pinyin_tone_num: w.pinyin_tone_num.clone(),
                    audio_word: w.audio_word.clone(),
                    options: opts,
                    correct_answer: w.meaning_vi.clone(),
                    explanation: format!("{} ({}) = {}", w.hanzi, w.pinyin, w.meaning_vi),
                });
            }
        } else {
            // IME typing
            if used_prompts.insert(w.meaning_vi.clone()) {
                questions.push(TestQuestion {
                    id: (idx + 1) as i64,
                    kind: "ime_type".to_string(),
                    prompt: w.meaning_vi.clone(),
                    prompt_sub: if !w.han_viet.trim().is_empty() {
                        format!("Hán-Việt: {} • Gõ chữ Hán bằng bộ gõ Pinyin", w.han_viet)
                    } else {
                        "Gõ chữ Hán đúng bằng bộ gõ Pinyin".to_string()
                    },
                    hanzi: w.hanzi.clone(),
                    pinyin: w.pinyin.clone(),
                    pinyin_tone_num: w.pinyin_tone_num.clone(),
                    audio_word: w.audio_word.clone(),
                    options: Vec::new(),
                    correct_answer: w.hanzi.clone(),
                    explanation: format!("{} ({}) — {}", w.hanzi, w.pinyin, w.meaning_vi),
                });
            }
        }
    }

    Ok(questions)
}

#[tauri::command]
pub fn submit_placement_result(
    state: State<'_, DbState>,
    target_level: String,
    correct_count: i32,
    total_questions: i32,
) -> Result<PlacementSubmitResponse, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let tgt = target_level.trim().to_string();
    let pos = LEVEL_ORDER
        .iter()
        .position(|&l| l == tgt)
        .ok_or_else(|| format!("Invalid target_level: {tgt}"))?;

    let denom = total_questions.max(1) as f64;
    let score_percent = ((correct_count as f64 / denom) * 1000.0).round() / 10.0;
    let passed = score_percent >= 80.0;

    let assigned_pos = if passed {
        pos
    } else if score_percent >= 55.0 && pos >= 2 {
        pos - 1
    } else {
        0
    };
    let assigned_level = LEVEL_ORDER[assigned_pos].to_string();
    let now_iso = Utc::now().to_rfc3339();

    for (idx, &lvl) in LEVEL_ORDER.iter().enumerate() {
        if idx <= assigned_pos {
            let _ = conn.execute(
                "UPDATE level_progress
                 SET is_unlocked = 1,
                     unlocked_at = COALESCE(unlocked_at, ?1)
                 WHERE hsk_level = ?2",
                params![now_iso, lvl],
            );
        }
    }

    conn.execute(
        "UPDATE user_profile
         SET verified_level = ?1,
             onboarding_completed = 1
         WHERE id = 1",
        params![assigned_level],
    )
    .map_err(|e| format!("Failed to update verified_level: {e}"))?;

    conn.execute(
        "INSERT OR REPLACE INTO app_settings (key, value) VALUES ('active_level', ?1)",
        params![assigned_level],
    )
    .map_err(|e| format!("Failed to set active_level: {e}"))?;

    let message = if passed {
        format!(
            "Chúc mừng! Bạn đạt {score_percent:.0}% và được công nhận trình độ HSK {assigned_level}. Toàn bộ cấp từ HSK 1 đến HSK {assigned_level} đã mở khóa!"
        )
    } else {
        format!(
            "Bạn đạt {score_percent:.0}% (cần ≥ 80% để mở HSK {tgt}). Hệ thống xếp bạn bắt đầu từ HSK {assigned_level} để củng cố nền tảng vững chắc nhé!"
        )
    };

    let progress = read_all_progress(&conn)?;
    let profile = read_user_profile_internal(&conn)?;

    Ok(PlacementSubmitResponse {
        score_percent,
        passed,
        target_level: tgt,
        assigned_level,
        message,
        progress,
        profile,
    })
}

fn read_setting(conn: &Connection, key: &str, default_val: &str) -> String {
    conn.query_row(
        "SELECT value FROM app_settings WHERE key = ?1",
        params![key],
        |r| r.get::<_, String>(0),
    )
    .unwrap_or_else(|_| default_val.to_string())
}

fn write_setting(conn: &Connection, key: &str, val: &str) {
    let _ = conn.execute(
        "INSERT OR REPLACE INTO app_settings (key, value) VALUES (?1, ?2)",
        params![key, val],
    );
}

fn read_reminder_settings_internal(conn: &Connection) -> ReminderSettings {
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let enabled = read_setting(conn, "reminder_enabled", "1") != "0";
    let time = read_setting(conn, "reminder_time", "08:00");
    let interval_min: i64 = read_setting(conn, "reminder_interval_min", "60")
        .parse()
        .unwrap_or(60)
        .max(1);

    let mut last_date = read_setting(conn, "reminder_last_date", "");
    let mut count_today: i64 = read_setting(conn, "reminder_count_today", "0")
        .parse()
        .unwrap_or(0);
    let mut last_sent_at = {
        let s = read_setting(conn, "reminder_last_sent_at", "");
        if s.is_empty() { None } else { Some(s) }
    };

    if last_date != today {
        last_date = today.clone();
        count_today = 0;
        last_sent_at = None;
        write_setting(conn, "reminder_last_date", &today);
        write_setting(conn, "reminder_count_today", "0");
        write_setting(conn, "reminder_last_sent_at", "");
    }

    let lessons_date = read_setting(conn, "lessons_completed_date", "");
    let mut lessons_completed_today: i64 = if lessons_date == today {
        read_setting(conn, "lessons_completed_today", "0")
            .parse()
            .unwrap_or(0)
    } else {
        0
    };
    let qr_date = read_setting(conn, "quick_review_done_date", "");
    let qr_done = qr_date == today && read_setting(conn, "quick_review_done_today", "0") == "1";
    if qr_done && lessons_completed_today == 0 {
        lessons_completed_today = 1;
    }

    ReminderSettings {
        reminder_enabled: enabled,
        reminder_time: time,
        reminder_interval_min: interval_min,
        reminder_last_date: last_date,
        reminder_count_today: count_today,
        reminder_last_sent_at: last_sent_at,
        lessons_completed_today,
    }
}

fn build_reminder_copy(name: &str, level: i64) -> (String, String) {
    let display = if name.trim().is_empty() {
        "bạn".to_string()
    } else {
        name.trim().to_string()
    };
    match level {
        1 => (
            "Panda HSK 3.0 • 8 giờ rồi đó!".to_string(),
            format!("8 giờ rồi {display} ơi! Ngủ đủ chưa hay định ôm cái gối qua luôn HSK? Vào học đúng 1 bài thôi, đừng làm màu!"),
        ),
        2 => (
            "Panda HSK 3.0 • Lại 1 tiếng trôi qua...".to_string(),
            format!("Hay lắm {display}, 1 tiếng trôi qua rồi mà vẫn 0 bài. Điện thoại cầm trên tay, lướt gì thì lướt nhanh thế, mở app học 10 phút thì nặng tay quá à?"),
        ),
        3 => (
            "Panda HSK 3.0 • Vẫn nằm ườn à?".to_string(),
            format!("Đặt mục tiêu HSK cho oai, xong tới giờ vẫn nằm ườn? Nói thật đi {display}, mấy chữ hôm qua học chắc bay sạch theo gió rồi đúng không?"),
        ),
        4 => (
            "Panda HSK 3.0 • Hết kiên nhẫn rồi nha!".to_string(),
            format!("Người ta thì bận học tiến bộ từng ngày, còn {display} thì bận... trì hoãn! Panda hết kiên nhẫn rồi đấy, vào học 1 bài ngay trước khi bị gọi là \"chúa tể bỏ cuộc\"!"),
        ),
        _ => (
            "Panda HSK 3.0 • Cảnh báo liêm sỉ!".to_string(),
            format!("Sắp hết ngày rồi mà vẫn 0 bài?! Thôi {display} tắt app luôn đi cho đỡ chật máy — trừ khi muốn cứu lại chút liêm sỉ bằng 1 bài học NGAY BÂY GIỜ!"),
        ),
    }
}

#[tauri::command]
pub fn get_reminder_settings(state: State<'_, DbState>) -> Result<ReminderSettings, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    Ok(read_reminder_settings_internal(&conn))
}

#[tauri::command]
pub fn update_reminder_settings(
    state: State<'_, DbState>,
    enabled: bool,
    time: String,
    interval_min: i64,
) -> Result<ReminderSettings, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let clean_time = if time.trim().len() == 5 && time.trim().contains(':') {
        time.trim().to_string()
    } else {
        "08:00".to_string()
    };
    let clean_interval = interval_min.clamp(5, 360);
    write_setting(&conn, "reminder_enabled", if enabled { "1" } else { "0" });
    write_setting(&conn, "reminder_time", &clean_time);
    write_setting(&conn, "reminder_interval_min", &clean_interval.to_string());
    Ok(read_reminder_settings_internal(&conn))
}

#[tauri::command]
pub fn mark_lesson_completed_today(state: State<'_, DbState>) -> Result<ReminderSettings, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let prev_date = read_setting(&conn, "lessons_completed_date", "");
    let cur: i64 = if prev_date == today {
        read_setting(&conn, "lessons_completed_today", "0")
            .parse()
            .unwrap_or(0)
    } else {
        0
    };
    write_setting(&conn, "lessons_completed_date", &today);
    write_setting(&conn, "lessons_completed_today", &(cur + 1).to_string());
    let _ = conn.execute(
        "INSERT OR IGNORE INTO study_stats (date, reviewed_count, typing_attempts, typing_correct, streak, lessons_completed)
         VALUES (?1, 0, 0, 0, 0, 0)",
        params![today],
    );
    let _ = conn.execute(
        "UPDATE study_stats SET lessons_completed = COALESCE(lessons_completed, 0) + 1 WHERE date = ?1",
        params![today],
    );
    crate::points::award_lesson_points(&conn, &today);
    crate::points::award_checkin_points(&conn, &today);
    Ok(read_reminder_settings_internal(&conn))
}

#[tauri::command]
pub fn check_and_trigger_reminder(
    state: State<'_, DbState>,
    force_test: Option<bool>,
) -> Result<ReminderTriggerResult, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let mut settings = read_reminder_settings_internal(&conn);
    let prof = read_user_profile_internal(&conn)?;
    let is_test = force_test.unwrap_or(false);
    let now_local = chrono::Local::now();

    if is_test {
        let next_lvl = if settings.reminder_count_today >= 5 {
            1
        } else {
            settings.reminder_count_today + 1
        };
        let now_str = now_local.to_rfc3339();
        write_setting(&conn, "reminder_count_today", &next_lvl.to_string());
        write_setting(&conn, "reminder_last_sent_at", &now_str);
        settings.reminder_count_today = next_lvl;
        settings.reminder_last_sent_at = Some(now_str);
        let (title, body) = build_reminder_copy(&prof.display_name, next_lvl);
        return Ok(ReminderTriggerResult {
            should_notify: true,
            level: next_lvl,
            title,
            body,
            settings,
        });
    }

    if !settings.reminder_enabled || settings.lessons_completed_today >= 1 || !prof.onboarding_completed {
        return Ok(ReminderTriggerResult {
            should_notify: false,
            level: settings.reminder_count_today,
            title: String::new(),
            body: String::new(),
            settings,
        });
    }

    let now_hhmm = now_local.format("%H:%M").to_string();
    if now_hhmm < settings.reminder_time {
        return Ok(ReminderTriggerResult {
            should_notify: false,
            level: settings.reminder_count_today,
            title: String::new(),
            body: String::new(),
            settings,
        });
    }

    let due_for_send = if settings.reminder_count_today == 0 {
        true
    } else if let Some(ref last_iso) = settings.reminder_last_sent_at {
        if let Ok(last_dt) = chrono::DateTime::parse_from_rfc3339(last_iso) {
            let elapsed_min = now_local.signed_duration_since(last_dt.with_timezone(&chrono::Local)).num_minutes();
            elapsed_min >= settings.reminder_interval_min
        } else {
            true
        }
    } else {
        true
    };

    if !due_for_send {
        return Ok(ReminderTriggerResult {
            should_notify: false,
            level: settings.reminder_count_today,
            title: String::new(),
            body: String::new(),
            settings,
        });
    }

    let next_lvl = settings.reminder_count_today + 1;
    let now_str = now_local.to_rfc3339();
    write_setting(&conn, "reminder_count_today", &next_lvl.to_string());
    write_setting(&conn, "reminder_last_sent_at", &now_str);
    settings.reminder_count_today = next_lvl;
    settings.reminder_last_sent_at = Some(now_str);
    let (title, body) = build_reminder_copy(&prof.display_name, next_lvl);

    Ok(ReminderTriggerResult {
        should_notify: true,
        level: next_lvl,
        title,
        body,
        settings,
    })
}

pub fn should_minimize_to_tray_internal(conn: &Connection) -> bool {
    read_setting(conn, "minimize_to_tray", "1") != "0"
}

#[tauri::command]
pub fn get_minimize_to_tray(state: State<'_, DbState>) -> Result<bool, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    Ok(should_minimize_to_tray_internal(&conn))
}

#[tauri::command]
pub fn set_minimize_to_tray(state: State<'_, DbState>, enabled: bool) -> Result<bool, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    write_setting(&conn, "minimize_to_tray", if enabled { "1" } else { "0" });
    Ok(enabled)
}

#[tauri::command]
pub fn get_study_heatmap(
    state: State<'_, DbState>,
    days: Option<usize>,
) -> Result<StudyHeatmapResponse, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let span = days.unwrap_or(90).clamp(7, 365);
    let today = Local::now().date_naive();
    let start_date = today - Duration::days((span as i64) - 1);

    let mut stats_map: std::collections::HashMap<String, (i64, i64, bool)> =
        std::collections::HashMap::new();
    let mut active_dates: std::collections::HashSet<chrono::NaiveDate> =
        std::collections::HashSet::new();

    if let Ok(mut stmt) = conn.prepare(
        "SELECT date, COALESCE(reviewed_count, 0), COALESCE(lessons_completed, 0)
         FROM study_stats
         ORDER BY date ASC",
    ) {
        if let Ok(iter) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        }) {
            for (d_str, rev, les) in iter.filter_map(Result::ok) {
                if let Ok(nd) = chrono::NaiveDate::parse_from_str(&d_str, "%Y-%m-%d") {
                    if rev > 0 || les > 0 {
                        active_dates.insert(nd);
                    }
                }
                stats_map.insert(d_str, (rev, les, false));
            }
        }
    }

    // Reflect today's lessons_completed_today setting if higher
    let today_str = today.format("%Y-%m-%d").to_string();
    let lessons_date = read_setting(&conn, "lessons_completed_date", "");
    if lessons_date == today_str {
        let l_today: i64 = read_setting(&conn, "lessons_completed_today", "0")
            .parse()
            .unwrap_or(0);
        if l_today > 0 {
            let entry = stats_map.entry(today_str.clone()).or_insert((0, 0, false));
            if l_today > entry.1 {
                entry.1 = l_today;
            }
            active_dates.insert(today);
        }
    }

    let yesterday = today - Duration::days(1);

    // Compute current_streak (from today, or yesterday if today not studied yet)
    let mut current_streak: i64 = 0;
    let mut cursor = if active_dates.contains(&today) {
        today
    } else {
        yesterday
    };
    while active_dates.contains(&cursor) {
        current_streak += 1;
        cursor -= Duration::days(1);
    }

    // Compute longest_streak across all recorded active dates
    let mut sorted_dates: Vec<chrono::NaiveDate> = active_dates.into_iter().collect();
    sorted_dates.sort();
    let mut longest_streak: i64 = 0;
    let mut run: i64 = 0;
    let mut prev_d: Option<chrono::NaiveDate> = None;
    for d in sorted_dates {
        if let Some(p) = prev_d {
            if d == p + Duration::days(1) {
                run += 1;
            } else {
                run = 1;
            }
        } else {
            run = 1;
        }
        if run > longest_streak {
            longest_streak = run;
        }
        prev_d = Some(d);
    }

    let mut out_days = Vec::with_capacity(span);
    for i in 0..span {
        let d = start_date + Duration::days(i as i64);
        let d_str = d.format("%Y-%m-%d").to_string();
        let (rev, les, _) = stats_map.get(&d_str).copied().unwrap_or((0, 0, false));
        out_days.push(HeatmapDay {
            date: d_str,
            reviewed_count: rev,
            lessons_completed: les,
            is_frozen: false,
        });
    }

    Ok(StudyHeatmapResponse {
        days: out_days,
        current_streak,
        longest_streak,
        streak_freezes: 0,
        freeze_used_notice: false,
    })
}

#[tauri::command]
pub fn get_dialogues_by_level(
    state: State<'_, DbState>,
    hsk_level: String,
) -> Result<Vec<DialogueItem>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();

    let mut stmt = if lvl == "all" || lvl.is_empty() {
        conn.prepare(
            "SELECT id, hsk_level, title_zh, title_vi, topic, lines_json
             FROM dialogues
             ORDER BY CAST(hsk_level AS INTEGER) ASC, id ASC",
        )
    } else if lvl == "6" || lvl == "7-9" {
        // Advanced levels show all intermediate-advanced dialogues if exact level has fewer items
        conn.prepare(
            "SELECT id, hsk_level, title_zh, title_vi, topic, lines_json
             FROM dialogues
             WHERE hsk_level IN ('4', '5', '6', '7-9')
             ORDER BY CASE WHEN hsk_level = ?1 THEN 0 ELSE 1 END, CAST(hsk_level AS INTEGER) DESC, id ASC",
        )
    } else {
        conn.prepare(
            "SELECT id, hsk_level, title_zh, title_vi, topic, lines_json
             FROM dialogues
             WHERE hsk_level = ?1
             ORDER BY id ASC",
        )
    }
    .map_err(|e| format!("Prepare dialogues error: {e}"))?;

    let mapper = |r: &Row| -> rusqlite::Result<DialogueItem> {
        let lines_str: String = r.get(5)?;
        let lines: Vec<DialogueLine> = serde_json::from_str(&lines_str).unwrap_or_default();
        Ok(DialogueItem {
            id: r.get(0)?,
            hsk_level: r.get(1)?,
            title_zh: r.get(2)?,
            title_vi: r.get(3)?,
            topic: r.get(4)?,
            lines,
        })
    };

    let items: Vec<DialogueItem> = if lvl == "all" || lvl.is_empty() {
        stmt.query_map([], mapper)
            .map_err(|e| format!("Query dialogues error: {e}"))?
            .filter_map(Result::ok)
            .collect()
    } else {
        stmt.query_map(params![lvl], mapper)
            .map_err(|e| format!("Query dialogues error: {e}"))?
            .filter_map(Result::ok)
            .collect()
    };

    Ok(items)
}

#[tauri::command]
pub fn lookup_word_exact(
    state: State<'_, DbState>,
    hanzi: String,
) -> Result<Option<WordWithSrs>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let target = hanzi.trim();
    if target.is_empty() {
        return Ok(None);
    }

    let mut stmt = conn
        .prepare(
            "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                    w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                    w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                    COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
             FROM words w
             LEFT JOIN srs_progress s ON s.word_id = w.id
             WHERE w.hanzi = ?1
             ORDER BY CASE WHEN w.hsk_level = '7-9' THEN 7 ELSE CAST(w.hsk_level AS INTEGER) END ASC, w.id ASC
             LIMIT 1",
        )
        .map_err(|e| format!("Prepare lookup_word_exact error: {e}"))?;

    let mut rows = stmt
        .query_map(params![target], map_word_row)
        .map_err(|e| format!("Query lookup_word_exact error: {e}"))?;

    if let Some(Ok(word)) = rows.next() {
        Ok(Some(word))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub fn add_word_to_weak_list(
    state: State<'_, DbState>,
    word_id: i64,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let now_iso = Utc::now().to_rfc3339();
    let _ = conn.execute(
        "INSERT OR IGNORE INTO srs_progress (word_id, status, updated_at) VALUES (?1, 'learning', ?2)",
        params![word_id, now_iso],
    );
    conn.execute(
        "UPDATE srs_progress
         SET error_count = COALESCE(error_count, 0) + 1,
             last_error_at = ?1,
             last_error_source = 'dialogue',
             updated_at = ?1
         WHERE word_id = ?2",
        params![now_iso, word_id],
    )
    .map_err(|e| format!("Failed to add word to weak list: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn get_quick_review_session(
    state: State<'_, DbState>,
    active_level: String,
) -> Result<QuickReviewSession, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = active_level.trim();
    let target_lvl = if lvl == "all" || lvl.is_empty() { "1" } else { lvl };
    let today = Local::now().format("%Y-%m-%d").to_string();

    // Collect unlocked levels up to active_level (plus '1')
    let mut unlocked: Vec<String> = Vec::new();
    if let Ok(mut lp_stmt) = conn.prepare("SELECT hsk_level, is_unlocked FROM level_progress") {
        if let Ok(iter) = lp_stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? != 0))) {
            for (l, u) in iter.filter_map(Result::ok) {
                if u || l == "1" || l == target_lvl {
                    unlocked.push(l);
                }
            }
        }
    }
    if unlocked.is_empty() {
        unlocked.push(target_lvl.to_string());
    }

    let ph: String = unlocked
        .iter()
        .enumerate()
        .map(|(i, _)| format!("?{}", i + 1))
        .collect::<Vec<_>>()
        .join(", ");

    let sql = format!(
        "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
         FROM words w
         LEFT JOIN srs_progress s ON s.word_id = w.id
         WHERE w.hsk_level IN ({ph})
         ORDER BY
            CASE WHEN s.read_due IS NOT NULL AND s.read_due <= ?{} THEN 0 ELSE 1 END,
            COALESCE(s.error_count, 0) DESC,
            CASE WHEN s.status IS NOT NULL AND s.status != 'new' THEN 0 ELSE 1 END,
            CASE WHEN w.hsk_level = ?{} THEN 0 ELSE 1 END,
            w.id ASC
         LIMIT 5",
        unlocked.len() + 1,
        unlocked.len() + 2
    );

    let mut vals: Vec<rusqlite::types::Value> = unlocked.iter().map(|s| s.clone().into()).collect();
    vals.push(today.into());
    vals.push(target_lvl.to_string().into());

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Prepare quick review words error: {e}"))?;
    let words: Vec<WordWithSrs> = stmt
        .query_map(rusqlite::params_from_iter(vals), map_word_row)
        .map_err(|e| format!("Query quick review words error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    // Pick 1 short translation sentence (prefer <= 14 chars from those 5 words, else from unlocked levels)
    let mut translation: Option<TranslationItem> = words
        .iter()
        .filter(|w| !w.example_zh.trim().is_empty() && !w.example_vi.trim().is_empty())
        .min_by_key(|w| w.example_zh.chars().count())
        .map(|w| TranslationItem {
            id: w.id,
            word_id: Some(w.id),
            hsk_level: w.hsk_level.clone(),
            target_keyword: w.hanzi.clone(),
            sentence_zh: w.example_zh.clone(),
            sentence_pinyin: w.example_pinyin.clone(),
            sentence_vi: w.example_vi.clone(),
            grammar_point: w.part_of_speech.clone(),
            audio_example: w.audio_example.clone(),
            is_review_from_lower_level: false,
        });

    if translation.is_none() {
        let fallback_sql = format!(
            "SELECT id, hsk_level, hanzi, part_of_speech, example_zh, example_pinyin, example_vi, audio_example
             FROM words
             WHERE hsk_level IN ({ph})
               AND TRIM(example_zh) != '' AND TRIM(example_vi) != ''
               AND LENGTH(example_zh) <= 14
             ORDER BY RANDOM()
             LIMIT 1"
        );
        let f_vals: Vec<rusqlite::types::Value> = unlocked.into_iter().map(Into::into).collect();
        if let Ok(mut f_stmt) = conn.prepare(&fallback_sql) {
            if let Ok(item) = f_stmt.query_row(rusqlite::params_from_iter(f_vals), |r| {
                let wid: i64 = r.get(0)?;
                Ok(TranslationItem {
                    id: wid,
                    word_id: Some(wid),
                    hsk_level: r.get(1)?,
                    target_keyword: r.get(2)?,
                    sentence_zh: r.get(4)?,
                    sentence_pinyin: r.get(5)?,
                    sentence_vi: r.get(6)?,
                    grammar_point: r.get(3)?,
                    audio_example: r.get(7)?,
                    is_review_from_lower_level: false,
                })
            }) {
                translation = Some(item);
            }
        }
    }

    let final_id = words.first().map(|w| w.id).unwrap_or(1);
    let final_translation = translation.unwrap_or(TranslationItem {
        id: final_id,
        word_id: Some(final_id),
        hsk_level: target_lvl.to_string(),
        target_keyword: "学习".to_string(),
        sentence_zh: "我每天学习汉语。".to_string(),
        sentence_pinyin: "Wǒ měitiān xuéxí Hànyǔ.".to_string(),
        sentence_vi: "Mỗi ngày tôi đều học tiếng Trung.".to_string(),
        grammar_point: "Từ vựng".to_string(),
        audio_example: String::new(),
        is_review_from_lower_level: false,
    });

    Ok(QuickReviewSession {
        words,
        translation: final_translation,
    })
}

#[tauri::command]
pub fn complete_quick_review(
    state: State<'_, DbState>,
) -> Result<QuickReviewCompleteResponse, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let today = Local::now().format("%Y-%m-%d").to_string();
    let yesterday = (Local::now().date_naive() - Duration::days(1))
        .format("%Y-%m-%d")
        .to_string();

    award_bamboo_leaves(&conn, 15);

    let prev_streak: i64 = conn
        .query_row(
            "SELECT COALESCE(streak, 0) FROM study_stats WHERE date = ?1",
            params![yesterday],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let _ = conn.execute(
        "INSERT OR IGNORE INTO study_stats (date, reviewed_count, typing_attempts, typing_correct, streak, lessons_completed)
         VALUES (?1, 0, 0, 0, ?2, 0)",
        params![today, prev_streak + 1],
    );
    conn.execute(
        "UPDATE study_stats
         SET reviewed_count = reviewed_count + 5,
             streak = CASE WHEN streak <= 0 THEN ?2 ELSE streak END
         WHERE date = ?1",
        params![today, prev_streak + 1],
    )
    .map_err(|e| format!("Failed to update study_stats for quick review: {e}"))?;

    write_setting(&conn, "quick_review_done_date", &today);
    write_setting(&conn, "quick_review_done_today", "1");
    crate::points::award_checkin_points(&conn, &today);

    let (reviewed_today, streak): (i64, i64) = conn
        .query_row(
            "SELECT COALESCE(reviewed_count, 0), COALESCE(streak, 0) FROM study_stats WHERE date = ?1",
            params![today],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap_or((5, 1));
    let panda = read_panda_profile_internal(&conn)?;

    Ok(QuickReviewCompleteResponse {
        bamboo_leaves: panda.bamboo_leaves,
        reviewed_today,
        streak,
    })
}

fn parse_measure_words(raw: &str) -> Vec<String> {
    let cleaned = raw
        .replace('（', "(")
        .replace('）', ")");
    let mut out = Vec::new();
    for part in cleaned.split(&['/', '、', ',', ';', '|'][..]) {
        let before_paren = part.split('(').next().unwrap_or("").trim();
        let hanzi_only: String = before_paren
            .chars()
            .filter(|c| ('\u{4E00}'..='\u{9FFF}').contains(c))
            .collect();
        if !hanzi_only.is_empty() && hanzi_only.chars().count() <= 3 && !out.contains(&hanzi_only) {
            out.push(hanzi_only);
        }
    }
    out
}

#[tauri::command]
pub fn get_measure_word_quiz(
    state: State<'_, DbState>,
    active_level: String,
    limit: Option<usize>,
) -> Result<Vec<MeasureQuizQuestion>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = active_level.trim();
    let target_lvl = if lvl == "all" || lvl.is_empty() { "1" } else { lvl };
    let max_lvl_num: i64 = if target_lvl == "7-9" {
        7
    } else {
        target_lvl.parse::<i64>().unwrap_or(1).clamp(1, 9)
    };
    let cap = limit.unwrap_or(10).clamp(1, 20);

    let sql = "SELECT id, hanzi, pinyin, meaning_vi, measure_word, hsk_level
         FROM words
         WHERE CAST(CASE WHEN hsk_level = '7-9' THEN '7' ELSE hsk_level END AS INTEGER) <= ?1
           AND TRIM(measure_word) != ''
         ORDER BY CASE WHEN hsk_level = ?2 THEN 0 ELSE 1 END, RANDOM()
         LIMIT 60";

    let mut stmt = conn
        .prepare(sql)
        .map_err(|e| format!("Prepare measure quiz error: {e}"))?;
    let candidates: Vec<(i64, String, String, String, String, String)> = stmt
        .query_map(params![max_lvl_num, target_lvl], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
        })
        .map_err(|e| format!("Query measure quiz error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    let mut mw_pool: Vec<String> = vec![
        "个", "条", "张", "把", "只", "本", "台", "件", "双", "杯", "块", "位", "家", "辆", "座",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    if let Ok(mut mw_stmt) = conn.prepare("SELECT DISTINCT mw FROM measure_words") {
        if let Ok(iter) = mw_stmt.query_map([], |r| r.get::<_, String>(0)) {
            for m in iter.filter_map(Result::ok) {
                for parsed in parse_measure_words(&m) {
                    if !mw_pool.contains(&parsed) {
                        mw_pool.push(parsed);
                    }
                }
            }
        }
    }

    const NUMBERS: &[(&str, &str)] = &[
        ("一", "yī"),
        ("两", "liǎng"),
        ("三", "sān"),
        ("四", "sì"),
        ("五", "wǔ"),
        ("这", "zhè"),
        ("那", "nà"),
    ];

    let mut questions = Vec::new();
    for (idx, (wid, hanzi, pinyin, vi, raw_mw, hsk)) in candidates.into_iter().enumerate() {
        if questions.len() >= cap {
            break;
        }
        let accepted = parse_measure_words(&raw_mw);
        if accepted.is_empty() {
            continue;
        }
        let primary = accepted[0].clone();
        let (num_zh, num_py) = NUMBERS[(idx + wid as usize) % NUMBERS.len()];

        let mut options = vec![primary];
        if !accepted.iter().any(|a| a == "个") && idx % 3 != 0 {
            options.push("个".to_string());
        }

        let mut shuffled_pool = mw_pool.clone();
        shuffle_vec(&mut shuffled_pool, idx as u64 + wid as u64 + 17);
        for d in shuffled_pool {
            if options.len() >= 4 {
                break;
            }
            if !accepted.contains(&d) && !options.contains(&d) {
                options.push(d);
            }
        }
        shuffle_vec(&mut options, idx as u64 + wid as u64 + 53);

        questions.push(MeasureQuizQuestion {
            word_id: wid,
            number_word: num_zh.to_string(),
            number_pinyin: num_py.to_string(),
            noun_hanzi: hanzi,
            noun_pinyin: pinyin,
            noun_vi: vi,
            accepted_answers: accepted,
            options,
            hsk_level: hsk,
        });
    }

    Ok(questions)
}

#[tauri::command]
pub fn record_measure_quiz_result(
    state: State<'_, DbState>,
    word_id: i64,
    is_correct: bool,
    combo: i64,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let now_iso = Utc::now().to_rfc3339();
    let mut leaves_awarded = 0;

    if is_correct {
        if combo > 0 && combo % 5 == 0 {
            award_bamboo_leaves(&conn, 3);
            leaves_awarded = 3;
        }
    } else {
        let _ = conn.execute(
            "INSERT OR IGNORE INTO srs_progress (word_id, status, updated_at) VALUES (?1, 'learning', ?2)",
            params![word_id, now_iso],
        );
        let _ = conn.execute(
            "UPDATE srs_progress
             SET error_count = COALESCE(error_count, 0) + 1,
                 last_error_at = ?1,
                 last_error_source = 'measure_quiz',
                 updated_at = ?1
             WHERE word_id = ?2",
            params![now_iso, word_id],
        );
    }

    Ok(leaves_awarded)
}

#[tauri::command]
pub fn get_picture_quiz_words(
    state: State<'_, DbState>,
    active_level: Option<String>,
    category: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<WordWithSrs>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = active_level.unwrap_or_else(|| "1".to_string());
    let lvl_trimmed = lvl.trim();
    let max_lvl_num: i64 = if lvl_trimmed == "all" || lvl_trimmed.is_empty() {
        9
    } else if lvl_trimmed == "7-9" {
        7
    } else {
        lvl_trimmed.parse::<i64>().unwrap_or(1).clamp(1, 9)
    };
    let cap = limit.unwrap_or(10).clamp(1, 50) as i64;
    let cat = category.unwrap_or_else(|| "all".to_string());
    let cat_trimmed = cat.trim();

    let (sql, param_cat) = if cat_trimmed == "all" || cat_trimmed.is_empty() {
        (
            "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                    w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                    w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                    COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
             FROM words w
             LEFT JOIN srs_progress s ON s.word_id = w.id
             WHERE w.category IN ('dong_vat', 'trai_cay', 'do_vat', 'do_an')
               AND CAST(CASE WHEN w.hsk_level = '7-9' THEN '7' ELSE w.hsk_level END AS INTEGER) <= ?1
             GROUP BY w.hanzi
             ORDER BY RANDOM()
             LIMIT ?2",
            None,
        )
    } else {
        (
            "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                    w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                    w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                    COALESCE(s.status, 'new'), COALESCE(s.reps, 0), COALESCE(s.lapses, 0), s.read_due
             FROM words w
             LEFT JOIN srs_progress s ON s.word_id = w.id
             WHERE w.category = ?1
               AND CAST(CASE WHEN w.hsk_level = '7-9' THEN '7' ELSE w.hsk_level END AS INTEGER) <= ?2
             GROUP BY w.hanzi
             ORDER BY RANDOM()
             LIMIT ?3",
            Some(cat_trimmed.to_string()),
        )
    };

    let mut stmt = conn
        .prepare(sql)
        .map_err(|e| format!("Prepare picture quiz words error: {e}"))?;
    let rows: Vec<WordWithSrs> = if let Some(c) = param_cat {
        stmt.query_map(params![c, max_lvl_num, cap], map_word_row)
            .map_err(|e| format!("Query picture quiz words error: {e}"))?
            .filter_map(Result::ok)
            .collect()
    } else {
        stmt.query_map(params![max_lvl_num, cap], map_word_row)
            .map_err(|e| format!("Query picture quiz words error: {e}"))?
            .filter_map(Result::ok)
            .collect()
    };

    Ok(rows)
}

#[tauri::command]
pub fn record_picture_quiz_result(
    state: State<'_, DbState>,
    word_id: i64,
    is_correct: bool,
    combo: i64,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let now_iso = Utc::now().to_rfc3339();
    let mut leaves_awarded = 0;

    if is_correct {
        if combo > 0 && combo % 3 == 0 {
            award_bamboo_leaves(&conn, 2);
            leaves_awarded = 2;
        }
    } else {
        let _ = conn.execute(
            "INSERT OR IGNORE INTO srs_progress (word_id, status, updated_at) VALUES (?1, 'learning', ?2)",
            params![word_id, now_iso],
        );
        let _ = conn.execute(
            "UPDATE srs_progress
             SET error_count = COALESCE(error_count, 0) + 1,
                 last_error_at = ?1,
                 last_error_source = 'picture_quiz',
                 updated_at = ?1
             WHERE word_id = ?2",
            params![now_iso, word_id],
        );
    }

    Ok(leaves_awarded)
}

#[tauri::command]
pub fn should_show_daily_checkin(state: State<'_, DbState>) -> Result<bool, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let today = Local::now().format("%Y-%m-%d").to_string();
    let last_shown = read_setting(&conn, "last_checkin_popup_date", "");
    if last_shown == today {
        return Ok(false);
    }

    let reviewed_today: i64 = conn
        .query_row(
            "SELECT COALESCE(reviewed_count, 0) FROM study_stats WHERE date = ?1",
            params![today],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let lessons_date = read_setting(&conn, "lessons_completed_date", "");
    let lessons_today: i64 = if lessons_date == today {
        read_setting(&conn, "lessons_completed_today", "0")
            .parse()
            .unwrap_or(0)
    } else {
        0
    };
    let qr_done = read_setting(&conn, "quick_review_done_date", "") == today
        && read_setting(&conn, "quick_review_done_today", "0") == "1";

    Ok(reviewed_today > 0 || lessons_today > 0 || qr_done)
}

#[tauri::command]
pub fn mark_daily_checkin_shown(state: State<'_, DbState>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let today = Local::now().format("%Y-%m-%d").to_string();
    write_setting(&conn, "last_checkin_popup_date", &today);
    Ok(())
}

fn ensure_daily_quest_for_today(conn: &Connection) -> Result<DailyQuestState, String> {
    let now = Local::now();
    let today = now.format("%Y-%m-%d").to_string();
    let weekday = now.weekday().num_days_from_monday() as usize; // 0..6
    const MINI_GAMES: [&str; 4] = ["dictation", "sprint", "measure_quiz", "picture_quiz"];
    let pairs: [(usize, usize); 7] = [
        (0, 1), // Mon: dictation + sprint
        (2, 3), // Tue: measure_quiz + picture_quiz
        (0, 2), // Wed: dictation + measure_quiz
        (1, 3), // Thu: sprint + picture_quiz
        (0, 3), // Fri: dictation + picture_quiz
        (1, 2), // Sat: sprint + measure_quiz
        (0, 1), // Sun: dictation + sprint
    ];
    let (i1, i2) = pairs[weekday % 7];
    let default_modes = vec![
        "main_lesson".to_string(),
        MINI_GAMES[i1].to_string(),
        MINI_GAMES[i2].to_string(),
    ];
    let default_modes_json =
        serde_json::to_string(&default_modes).map_err(|e| format!("Serialize quest modes: {e}"))?;

    conn.execute(
        "INSERT OR IGNORE INTO daily_quests (date, quest_modes_json, completed_modes_json, reward_claimed)
         VALUES (?1, ?2, '[]', 0)",
        params![today, default_modes_json],
    )
    .map_err(|e| format!("Failed to ensure daily_quests: {e}"))?;

    let (qm_json, cm_json, reward_claimed): (String, String, i64) = conn
        .query_row(
            "SELECT quest_modes_json, completed_modes_json, reward_claimed
             FROM daily_quests WHERE date = ?1",
            params![today],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| format!("Failed to read daily_quests: {e}"))?;

    let quest_modes: Vec<String> = serde_json::from_str(&qm_json).unwrap_or(default_modes);
    let completed_modes: Vec<String> = serde_json::from_str(&cm_json).unwrap_or_default();

    Ok(DailyQuestState {
        date: today,
        quest_modes,
        completed_modes,
        reward_claimed: reward_claimed != 0,
    })
}

#[tauri::command]
pub fn get_daily_quests(state: State<'_, DbState>) -> Result<DailyQuestState, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    ensure_daily_quest_for_today(&conn)
}

#[tauri::command]
pub fn mark_mode_completed(
    state: State<'_, DbState>,
    mode: String,
    hsk_level: String,
    passed_threshold: bool,
) -> Result<MarkModeCompletedResponse, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let norm_mode = match mode.as_str() {
        "main" | "main_lesson" => "main_lesson".to_string(),
        other => other.to_string(),
    };

    let mut quest = ensure_daily_quest_for_today(&conn)?;
    if !quest.completed_modes.iter().any(|m| m == &norm_mode) {
        quest.completed_modes.push(norm_mode.clone());
        let cm_json = serde_json::to_string(&quest.completed_modes)
            .map_err(|e| format!("Serialize completed_modes: {e}"))?;
        conn.execute(
            "UPDATE daily_quests SET completed_modes_json = ?1 WHERE date = ?2",
            params![cm_json, quest.date],
        )
        .map_err(|e| format!("Failed to update daily_quests: {e}"))?;
    }

    let all_done = quest
        .quest_modes
        .iter()
        .all(|qm| quest.completed_modes.iter().any(|cm| cm == qm));
    let mut reward_just_claimed = false;
    if all_done && !quest.reward_claimed {
        conn.execute(
            "UPDATE daily_quests SET reward_claimed = 1 WHERE date = ?1",
            params![quest.date],
        )
        .map_err(|e| format!("Failed to claim daily_quests reward: {e}"))?;
        quest.reward_claimed = true;
        reward_just_claimed = true;
    }

    if passed_threshold {
        let sql = match norm_mode.as_str() {
            "dictation" => Some("UPDATE level_progress SET dictation_passed = 1 WHERE hsk_level = ?1"),
            "sprint" => Some("UPDATE level_progress SET sprint_passed = 1 WHERE hsk_level = ?1"),
            "measure_quiz" => Some("UPDATE level_progress SET measure_quiz_passed = 1 WHERE hsk_level = ?1"),
            "picture_quiz" => Some("UPDATE level_progress SET picture_quiz_passed = 1 WHERE hsk_level = ?1"),
            _ => None,
        };
        if let Some(q) = sql {
            conn.execute(q, params![hsk_level])
                .map_err(|e| format!("Failed to update level_progress passed flag: {e}"))?;
        }
        if norm_mode != "main_lesson" {
            let local_today = Local::now().format("%Y-%m-%d").to_string();
            crate::points::award_minigame_points(&conn, &local_today);
        }
    }

    let bamboo_leaves: i64 = conn
        .query_row("SELECT bamboo_leaves FROM panda_profile WHERE id = 1", [], |r| r.get(0))
        .unwrap_or(0);

    Ok(MarkModeCompletedResponse {
        quest,
        reward_just_claimed,
        bamboo_leaves,
    })
}

fn b64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn b64_decode(input: &str) -> Result<Vec<u8>, String> {
    let cleaned: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if cleaned.is_empty() || cleaned.len() % 4 != 0 {
        return Err("Mã không đúng định dạng Base64.".to_string());
    }
    let val = |b: u8| -> Result<u32, String> {
        match b {
            b'A'..=b'Z' => Ok((b - b'A') as u32),
            b'a'..=b'z' => Ok((b - b'a' + 26) as u32),
            b'0'..=b'9' => Ok((b - b'0' + 52) as u32),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err("Mã chứa ký tự không hợp lệ.".to_string()),
        }
    };
    let mut out = Vec::with_capacity((cleaned.len() / 4) * 3);
    for chunk in cleaned.chunks(4) {
        let c0 = val(chunk[0])?;
        let c1 = val(chunk[1])?;
        let pad2 = chunk[2] == b'=';
        let pad3 = chunk[3] == b'=';
        let c2 = if pad2 { 0 } else { val(chunk[2])? };
        let c3 = if pad3 { 0 } else { val(chunk[3])? };
        let triple = (c0 << 18) | (c1 << 12) | (c2 << 6) | c3;
        out.push(((triple >> 16) & 0xFF) as u8);
        if !pad2 {
            out.push(((triple >> 8) & 0xFF) as u8);
        }
        if !pad3 {
            out.push((triple & 0xFF) as u8);
        }
    }
    Ok(out)
}

fn iso_week_key_for_date(d: NaiveDate) -> String {
    let iw = d.iso_week();
    format!("{:04}-W{:02}", iw.year(), iw.week())
}

fn week_bounds_from_key(week_key: &str) -> Result<(NaiveDate, NaiveDate), String> {
    let parts: Vec<&str> = week_key.trim().split("-W").collect();
    if parts.len() != 2 {
        return Err("Định dạng tuần không hợp lệ (VD: 2026-W52).".to_string());
    }
    let year: i32 = parts[0]
        .parse()
        .map_err(|_| "Năm tuần không hợp lệ.".to_string())?;
    let week: u32 = parts[1]
        .parse()
        .map_err(|_| "Số tuần không hợp lệ.".to_string())?;
    let mon = NaiveDate::from_isoywd_opt(year, week, Weekday::Mon)
        .ok_or_else(|| "Tuần ISO không tồn tại.".to_string())?;
    let sun = mon + Duration::days(6);
    Ok((mon, sun))
}

fn compute_self_week_stats(
    conn: &Connection,
    week_key: &str,
) -> Result<(String, i64, i64, f64, i64, i64, String), String> {
    let (mon, sun) = week_bounds_from_key(week_key)?;
    let mon_s = mon.format("%Y-%m-%d").to_string();
    let sun_s = sun.format("%Y-%m-%d").to_string();

    let display_name: String = conn
        .query_row(
            "SELECT display_name FROM user_profile WHERE id = 1",
            [],
            |r| r.get(0),
        )
        .unwrap_or_default();
    let self_name = if display_name.trim().is_empty() {
        "Bạn".to_string()
    } else {
        display_name.trim().to_string()
    };

    let (words_reviewed, lessons_completed, typing_attempts, typing_correct, streak_days): (
        i64,
        i64,
        i64,
        i64,
        i64,
    ) = conn
        .query_row(
            "SELECT
                COALESCE(SUM(reviewed_count), 0),
                COALESCE(SUM(lessons_completed), 0),
                COALESCE(SUM(typing_attempts), 0),
                COALESCE(SUM(typing_correct), 0),
                COALESCE(SUM(CASE WHEN reviewed_count > 0 THEN 1 ELSE 0 END), 0)
             FROM study_stats
             WHERE date >= ?1 AND date <= ?2",
            params![mon_s, sun_s],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .unwrap_or((0, 0, 0, 0, 0));

    let typing_accuracy = if typing_attempts > 0 {
        ((typing_correct as f64 / typing_attempts as f64) * 100.0).min(100.0)
    } else {
        0.0
    };
    let (score, hsk_level) = crate::points::compute_weekly_score(conn, &mon_s, &sun_s);
    Ok((
        self_name,
        words_reviewed,
        lessons_completed,
        typing_accuracy,
        streak_days,
        score,
        hsk_level,
    ))
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct WeeklySharePayload {
    name: String,
    week_key: String,
    words: i64,
    lessons: i64,
    acc: f64,
    streak: i64,
    score: i64,
}

#[tauri::command]
pub fn get_weekly_leaderboard(
    state: State<'_, DbState>,
    week_key: Option<String>,
) -> Result<WeeklyLeaderboardResponse, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let today = Local::now().date_naive();
    let current_week_key = iso_week_key_for_date(today);
    let target_week = match week_key.as_deref().map(str::trim) {
        Some("current") => iso_week_key_for_date(today),
        Some(s) if !s.is_empty() => s.to_string(),
        _ => iso_week_key_for_date(today - Duration::days(7)),
    };

    let (self_name, words, lessons, acc, streak, score, hsk_level) =
        compute_self_week_stats(&conn, &target_week)?;
    let now_str = Utc::now().to_rfc3339();

    conn.execute("DELETE FROM weekly_leaderboard WHERE week_key = ?1 AND is_self = 1", params![target_week])
        .map_err(|e| format!("Failed to refresh self leaderboard row: {e}"))?;
    conn.execute(
        "INSERT INTO weekly_leaderboard
            (week_key, member_name, is_self, words_reviewed, lessons_completed, typing_accuracy, streak_days, score, updated_at, hsk_level)
         VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![target_week, self_name, words, lessons, acc, streak, score, now_str, hsk_level],
    )
    .map_err(|e| format!("Failed to insert self leaderboard row: {e}"))?;

    let mut stmt = conn
        .prepare(
            "SELECT id, week_key, member_name, is_self, words_reviewed, lessons_completed,
                    typing_accuracy, streak_days, score, updated_at, COALESCE(hsk_level, '1')
             FROM weekly_leaderboard
             WHERE week_key = ?1
             ORDER BY score DESC, words_reviewed DESC, id ASC",
        )
        .map_err(|e| format!("Failed to query weekly_leaderboard: {e}"))?;

    let entries = stmt
        .query_map(params![target_week], |r| {
            Ok(WeeklyLeaderboardEntry {
                id: r.get(0)?,
                week_key: r.get(1)?,
                member_name: r.get(2)?,
                is_self: r.get::<_, i64>(3)? != 0,
                words_reviewed: r.get(4)?,
                lessons_completed: r.get(5)?,
                typing_accuracy: r.get(6)?,
                streak_days: r.get(7)?,
                score: r.get(8)?,
                updated_at: r.get(9)?,
                hsk_level: r.get(10).unwrap_or_else(|_| "1".to_string()),
            })
        })
        .map_err(|e| format!("Failed to map weekly_leaderboard: {e}"))?
        .filter_map(Result::ok)
        .collect();

    let (mon, _) = week_bounds_from_key(&target_week)?;
    let prev_week_key = iso_week_key_for_date(mon - Duration::days(7));
    let (_, prev_self_words, prev_self_lessons, _, _, prev_self_score, _) =
        compute_self_week_stats(&conn, &prev_week_key).unwrap_or((String::new(), 0, 0, 0.0, 0, 0, "1".to_string()));

    Ok(WeeklyLeaderboardResponse {
        week_key: target_week,
        current_week_key,
        entries,
        prev_self_score,
        prev_self_words,
        prev_self_lessons,
    })
}

#[tauri::command]
pub fn export_my_weekly_code(
    state: State<'_, DbState>,
    week_key: Option<String>,
) -> Result<String, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let today = Local::now().date_naive();
    let target_week = match week_key.as_deref().map(str::trim) {
        Some("current") => iso_week_key_for_date(today),
        Some(s) if !s.is_empty() => s.to_string(),
        _ => iso_week_key_for_date(today - Duration::days(7)),
    };
    let (name, words, lessons, acc, streak, score, _) =
        compute_self_week_stats(&conn, &target_week)?;
    let payload = WeeklySharePayload {
        name,
        week_key: target_week,
        words,
        lessons,
        acc: (acc * 10.0).round() / 10.0,
        streak,
        score,
    };
    let json = serde_json::to_string(&payload).map_err(|e| format!("Serialize error: {e}"))?;
    Ok(b64_encode(json.as_bytes()))
}

#[tauri::command]
pub fn import_friend_weekly_code(
    state: State<'_, DbState>,
    code: String,
) -> Result<WeeklyLeaderboardEntry, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let raw_bytes = b64_decode(code.trim())?;
    let json_str = String::from_utf8(raw_bytes)
        .map_err(|_| "Mã điểm tuần không phải văn bản UTF-8 hợp lệ.".to_string())?;
    let payload: WeeklySharePayload = serde_json::from_str(&json_str)
        .map_err(|_| "Không thể đọc dữ liệu từ mã điểm tuần này.".to_string())?;

    let member_name = payload.name.trim().to_string();
    if member_name.is_empty() || member_name.chars().count() > 40 {
        return Err("Tên thành viên trong mã không hợp lệ.".to_string());
    }
    let _ = week_bounds_from_key(&payload.week_key)?;
    if payload.words < 0 || payload.lessons < 0 || payload.streak < 0 || payload.streak > 7 {
        return Err("Chỉ số tuần trong mã không hợp lệ.".to_string());
    }
    let computed_score = payload.lessons * 50 + payload.words * 2 + payload.streak * 5;
    let now_str = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO weekly_leaderboard
            (week_key, member_name, is_self, words_reviewed, lessons_completed, typing_accuracy, streak_days, score, updated_at)
         VALUES (?1, ?2, 0, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(week_key, member_name, is_self) DO UPDATE SET
            words_reviewed = excluded.words_reviewed,
            lessons_completed = excluded.lessons_completed,
            typing_accuracy = excluded.typing_accuracy,
            streak_days = excluded.streak_days,
            score = excluded.score,
            updated_at = excluded.updated_at",
        params![
            payload.week_key,
            member_name,
            payload.words,
            payload.lessons,
            payload.acc.clamp(0.0, 100.0),
            payload.streak,
            computed_score,
            now_str
        ],
    )
    .map_err(|e| format!("Failed to save friend leaderboard entry: {e}"))?;

    conn.query_row(
        "SELECT id, week_key, member_name, is_self, words_reviewed, lessons_completed,
                typing_accuracy, streak_days, score, updated_at
         FROM weekly_leaderboard
         WHERE week_key = ?1 AND member_name = ?2 AND is_self = 0",
        params![payload.week_key, member_name],
        |r| {
            Ok(WeeklyLeaderboardEntry {
                id: r.get(0)?,
                week_key: r.get(1)?,
                member_name: r.get(2)?,
                is_self: false,
                words_reviewed: r.get(4)?,
                lessons_completed: r.get(5)?,
                typing_accuracy: r.get(6)?,
                streak_days: r.get(7)?,
                score: r.get(8)?,
                updated_at: r.get(9)?,
                hsk_level: "1".to_string(),
            })
        },
    )
    .map_err(|e| format!("Failed to fetch saved entry: {e}"))
}

#[tauri::command]
pub fn delete_leaderboard_member(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    conn.execute(
        "DELETE FROM weekly_leaderboard WHERE id = ?1 AND is_self = 0",
        params![id],
    )
    .map_err(|e| format!("Failed to delete member: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn check_weekly_leaderboard_popup(state: State<'_, DbState>) -> Result<WeeklyPopupCheck, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let today = Local::now().date_naive();
    let current_week_key = iso_week_key_for_date(today);
    let target_week_key = iso_week_key_for_date(today - Duration::days(7));
    let last_shown = read_setting(&conn, "last_leaderboard_shown_week", "");
    let is_monday = today.weekday() == Weekday::Mon;

    let onboarding_done: i64 = conn
        .query_row("SELECT onboarding_completed FROM user_profile WHERE id = 1", [], |r| r.get(0))
        .unwrap_or(0);

    let should_show = onboarding_done != 0
        && last_shown != current_week_key
        && (is_monday || !last_shown.is_empty());

    if onboarding_done != 0 && last_shown.is_empty() && !is_monday {
        write_setting(&conn, "last_leaderboard_shown_week", &current_week_key);
    }

    Ok(WeeklyPopupCheck {
        should_show,
        current_week_key,
        target_week_key,
    })
}

#[tauri::command]
pub fn mark_weekly_leaderboard_shown(state: State<'_, DbState>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let current_week_key = iso_week_key_for_date(Local::now().date_naive());
    write_setting(&conn, "last_leaderboard_shown_week", &current_week_key);
    Ok(())
}

#[tauri::command]
pub fn get_recent_exam_attempts(
    state: State<'_, DbState>,
    hsk_level: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<RecentExamAttempt>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lim = limit.unwrap_or(3).min(50) as i64;
    let out = if let Some(lvl) = hsk_level.filter(|s| !s.trim().is_empty()) {
        let mut stmt = conn
            .prepare(
                "SELECT id, hsk_level, test_number, score_percent, correct_count, total_questions, duration_sec, passed, created_at, (detail_json IS NOT NULL)
                 FROM exam_attempts
                 WHERE hsk_level = ?1
                 ORDER BY id DESC
                 LIMIT ?2",
            )
            .map_err(|e| format!("Failed to prepare exam_attempts: {e}"))?;
        stmt.query_map(params![lvl, lim], |r| {
            Ok(RecentExamAttempt {
                id: r.get(0)?,
                hsk_level: r.get(1)?,
                test_number: r.get(2)?,
                score_percent: r.get(3)?,
                correct_count: r.get(4)?,
                total_questions: r.get(5)?,
                duration_sec: r.get(6).unwrap_or(0),
                passed: r.get::<_, i64>(7)? != 0,
                created_at: r.get(8)?,
                has_detail: r.get::<_, i64>(9).unwrap_or(0) != 0,
            })
        })
        .map_err(|e| format!("Failed to query exam_attempts: {e}"))?
        .filter_map(Result::ok)
        .collect()
    } else {
        let mut stmt = conn
            .prepare(
                "SELECT id, hsk_level, test_number, score_percent, correct_count, total_questions, duration_sec, passed, created_at, (detail_json IS NOT NULL)
                 FROM exam_attempts
                 ORDER BY id DESC
                 LIMIT ?1",
            )
            .map_err(|e| format!("Failed to prepare exam_attempts: {e}"))?;
        stmt.query_map(params![lim], |r| {
            Ok(RecentExamAttempt {
                id: r.get(0)?,
                hsk_level: r.get(1)?,
                test_number: r.get(2)?,
                score_percent: r.get(3)?,
                correct_count: r.get(4)?,
                total_questions: r.get(5)?,
                duration_sec: r.get(6).unwrap_or(0),
                passed: r.get::<_, i64>(7)? != 0,
                created_at: r.get(8)?,
                has_detail: r.get::<_, i64>(9).unwrap_or(0) != 0,
            })
        })
        .map_err(|e| format!("Failed to query exam_attempts: {e}"))?
        .filter_map(Result::ok)
        .collect()
    };
    Ok(out)
}

#[tauri::command]
pub fn get_exam_history(
    state: State<'_, DbState>,
    limit: Option<usize>,
) -> Result<Vec<RecentExamAttempt>, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lim = limit.unwrap_or(20).min(100) as i64;
    let mut stmt = conn
        .prepare(
            "SELECT id, hsk_level, test_number, score_percent, correct_count, total_questions, duration_sec, passed, created_at, (detail_json IS NOT NULL)
             FROM exam_attempts
             ORDER BY id DESC
             LIMIT ?1",
        )
        .map_err(|e| format!("Failed to prepare exam_history: {e}"))?;
    let out: Vec<RecentExamAttempt> = stmt
        .query_map(params![lim], |r| {
            Ok(RecentExamAttempt {
                id: r.get(0)?,
                hsk_level: r.get(1)?,
                test_number: r.get(2)?,
                score_percent: r.get(3)?,
                correct_count: r.get(4)?,
                total_questions: r.get(5)?,
                duration_sec: r.get(6).unwrap_or(0),
                passed: r.get::<_, i64>(7)? != 0,
                created_at: r.get(8)?,
                has_detail: r.get::<_, i64>(9).unwrap_or(0) != 0,
            })
        })
        .map_err(|e| format!("Failed to query exam_history: {e}"))?
        .filter_map(Result::ok)
        .collect();
    Ok(out)
}

#[tauri::command]
pub fn get_exam_attempt_detail(
    state: State<'_, DbState>,
    attempt_id: i64,
) -> Result<ExamAttemptDetail, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let (attempt, detail_opt): (RecentExamAttempt, Option<String>) = conn
        .query_row(
            "SELECT id, hsk_level, test_number, score_percent, correct_count, total_questions, duration_sec, passed, created_at, detail_json
             FROM exam_attempts
             WHERE id = ?1",
            params![attempt_id],
            |r| {
                let detail_json: Option<String> = r.get(9)?;
                Ok((
                    RecentExamAttempt {
                        id: r.get(0)?,
                        hsk_level: r.get(1)?,
                        test_number: r.get(2)?,
                        score_percent: r.get(3)?,
                        correct_count: r.get(4)?,
                        total_questions: r.get(5)?,
                        duration_sec: r.get(6).unwrap_or(0),
                        passed: r.get::<_, i64>(7)? != 0,
                        created_at: r.get(8)?,
                        has_detail: detail_json.is_some(),
                    },
                    detail_json,
                ))
            },
        )
        .map_err(|e| format!("Không tìm thấy lượt thi #{attempt_id}: {e}"))?;

    let items: Vec<ExamAttemptQuestionSnapshot> = detail_opt
        .as_deref()
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();

    Ok(ExamAttemptDetail { attempt, items })
}

#[tauri::command]
pub fn get_hsk30_mock_exam(
    state: State<'_, DbState>,
    hsk_level: String,
) -> Result<Hsk30MockExamPayload, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();

    let mut p_stmt = conn
        .prepare(
            "SELECT id, title, content_zh, content_pinyin, content_vi
             FROM exam_passages
             WHERE hsk_level = ?1 AND COALESCE(topic_tag, 'chung') != 'dynamic' AND COALESCE(status, 'approved') = 'approved'
             ORDER BY id ASC",
        )
        .map_err(|e| format!("Prepare HSK30 passages error: {e}"))?;
    let passages: Vec<ExamPassage> = p_stmt
        .query_map(params![lvl], |r| {
            Ok(ExamPassage {
                id: r.get(0)?,
                title: r.get(1)?,
                content_zh: r.get(2)?,
                content_pinyin: r.get(3)?,
                content_vi: r.get(4)?,
            })
        })
        .map_err(|e| format!("Query HSK30 passages error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    let mut q_stmt = conn
        .prepare(
            "SELECT id, hsk_level, part_code, order_index,
                    COALESCE(skill, 'reading'), COALESCE(difficulty, 'medium'), COALESCE(topic_tag, 'chung'),
                    prompt_zh, prompt_pinyin, prompt_vi,
                    COALESCE(tts_script_json, '[]'), options_json, options_pinyin_json,
                    required_keywords_json, sample_answer_zh, explanation_vi, COALESCE(rubric_json, '{}')
             FROM exam_questions
             WHERE hsk_level = ?1 AND test_number = 99 AND COALESCE(status, 'approved') = 'approved'
             ORDER BY order_index ASC, id ASC",
        )
        .map_err(|e| format!("Prepare HSK30 questions error: {e}"))?;

    let questions: Vec<Hsk30MockQuestion> = q_stmt
        .query_map(params![lvl], |r| {
            let tts_str: String = r.get(10)?;
            let opts_str: String = r.get(11)?;
            let opts_py_str: String = r.get(12)?;
            let req_kw_str: String = r.get(13)?;
            let rubric_str: String = r.get(16)?;
            Ok(Hsk30MockQuestion {
                id: r.get(0)?,
                hsk_level: r.get(1)?,
                part_code: r.get(2)?,
                order_index: r.get(3)?,
                skill: r.get(4)?,
                difficulty: r.get(5)?,
                topic_tag: r.get(6)?,
                prompt_zh: r.get(7)?,
                prompt_pinyin: r.get(8)?,
                prompt_vi: r.get(9)?,
                tts_script: serde_json::from_str(&tts_str).unwrap_or_default(),
                options: serde_json::from_str(&opts_str).unwrap_or_default(),
                options_pinyin: serde_json::from_str(&opts_py_str).unwrap_or_default(),
                required_keywords: serde_json::from_str(&req_kw_str).unwrap_or_default(),
                sample_answer_zh: r.get(14)?,
                explanation_vi: r.get(15)?,
                rubric: serde_json::from_str(&rubric_str).unwrap_or_default(),
            })
        })
        .map_err(|e| format!("Query HSK30 questions error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    if questions.is_empty() {
        return Err(format!("Chưa có đề thi thử chuẩn HSK 3.0 (4 kỹ năng) cho HSK {lvl}."));
    }

    let session_id = format!("hsk30_{}_{}", lvl, Utc::now().timestamp());
    for q in &questions {
        let _ = conn.execute(
            "INSERT INTO exam_history (user_id, hsk_level, exam_session_id, question_id) VALUES ('default', ?1, ?2, ?3)",
            params![lvl, session_id, q.id],
        );
    }

    Ok(Hsk30MockExamPayload {
        hsk_level: lvl.to_string(),
        passages,
        questions,
    })
}

fn grade_hsk30_subjective(
    answer: &str,
    required_keywords: &[String],
    rubric: &ExamRubric,
    sample_answer_zh: &str,
) -> (bool, String) {
    let clean = answer.trim();
    if clean.is_empty() {
        return (
            false,
            format!("Bạn chưa trả lời câu này. Câu mẫu chuẩn: {sample_answer_zh}"),
        );
    }
    let cjk_count = clean
        .chars()
        .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c))
        .count();
    let min_req = rubric.min_chars.max(4);
    if cjk_count < min_req {
        return (
            false,
            format!(
                "Bài viết hiện có {cjk_count} chữ Hán, chưa đạt mức tối thiểu {min_req} chữ theo tiêu chí chấm."
            ),
        );
    }
    let missing: Vec<&str> = required_keywords
        .iter()
        .filter(|kw| !clean.contains(kw.as_str()))
        .map(|s| s.as_str())
        .collect();
    if !missing.is_empty() {
        return (
            false,
            format!("Thiếu từ khóa/cấu trúc bắt buộc: {}", missing.join(", ")),
        );
    }
    (
        true,
        format!("Đạt yêu cầu ({cjk_count} chữ Hán, đủ từ khóa). Đối chiếu câu mẫu để hoàn thiện diễn đạt."),
    )
}

#[tauri::command]
pub fn submit_hsk30_mock_exam(
    state: State<'_, DbState>,
    hsk_level: String,
    answers: Vec<ExamAnswerInput>,
    duration_sec: i32,
) -> Result<ExamSubmitResponse, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let lvl = hsk_level.trim();

    let answer_map: std::collections::HashMap<i64, String> = answers
        .into_iter()
        .map(|a| (a.question_id, a.answer))
        .collect();

    let mut stmt = conn
        .prepare(
            "SELECT id, part_code, order_index, COALESCE(skill, 'reading'),
                    prompt_zh, prompt_pinyin, prompt_vi,
                    correct_answer, required_keywords_json, sample_answer_zh,
                    explanation_vi, COALESCE(rubric_json, '{}')
             FROM exam_questions
             WHERE hsk_level = ?1 AND test_number = 99 AND COALESCE(status, 'approved') = 'approved'
             ORDER BY order_index ASC, id ASC",
        )
        .map_err(|e| format!("Prepare HSK30 grade error: {e}"))?;

    let rows: Vec<(
        i64,
        String,
        i32,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
    )> = stmt
        .query_map(params![lvl], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5).unwrap_or_default(),
                r.get(6).unwrap_or_default(),
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
                r.get(10)?,
                r.get(11)?,
            ))
        })
        .map_err(|e| format!("Query HSK30 grade error: {e}"))?
        .filter_map(Result::ok)
        .collect();

    let total_questions = rows.len() as i32;
    let mut correct_count = 0i32;
    let mut results = Vec::with_capacity(rows.len());
    let mut snapshots = Vec::with_capacity(rows.len());

    for (
        qid,
        part_code,
        order_index,
        skill,
        prompt_zh,
        prompt_pinyin,
        prompt_vi,
        correct_answer,
        req_kw_json,
        sample_answer_zh,
        explanation_vi,
        rubric_str,
    ) in rows
    {
        let user_ans = answer_map.get(&qid).cloned().unwrap_or_default();
        let req_kw: Vec<String> = serde_json::from_str(&req_kw_json).unwrap_or_default();
        let rubric: ExamRubric = serde_json::from_str(&rubric_str).unwrap_or_default();

        let (is_correct, feedback) = if part_code == "writing_pinyin" {
            let norm_u: String = user_ans.split_whitespace().collect::<Vec<_>>().join("");
            let norm_c: String = correct_answer.split_whitespace().collect::<Vec<_>>().join("");
            let ok = !norm_u.is_empty() && norm_u == norm_c;
            let fb = if ok {
                "Chính xác".to_string()
            } else if norm_u.is_empty() {
                format!("Bạn chưa điền chữ Hán. Đáp án đúng: {correct_answer}")
            } else {
                format!("Bạn điền \"{user_ans}\", đáp án đúng là \"{correct_answer}\".")
            };
            (ok, fb)
        } else if skill == "speaking" || skill == "writing" {
            grade_hsk30_subjective(&user_ans, &req_kw, &rubric, &sample_answer_zh)
        } else {
            let norm_u = user_ans.trim();
            let norm_c = correct_answer.trim();
            let ok = !norm_u.is_empty() && norm_u == norm_c;
            let fb = if ok {
                "Chính xác".to_string()
            } else if norm_u.is_empty() {
                format!("Bạn chưa trả lời câu này. Đáp án đúng: {norm_c}")
            } else {
                format!("Bạn chọn \"{norm_u}\", nhưng đáp án đúng là \"{norm_c}\".")
            };
            (ok, fb)
        };

        if is_correct {
            correct_count += 1;
        }

        let tip = if !rubric.criteria.is_empty() {
            format!("Tiêu chí chấm: {}", rubric.criteria.join(" • "))
        } else {
            String::new()
        };
        let corr_zh = if !sample_answer_zh.is_empty() {
            sample_answer_zh.clone()
        } else {
            correct_answer.clone()
        };

        snapshots.push(ExamAttemptQuestionSnapshot {
            question_id: qid,
            order_index,
            part_code: part_code.clone(),
            prompt_zh: prompt_zh.clone(),
            prompt_pinyin: prompt_pinyin.clone(),
            prompt_vi: prompt_vi.clone(),
            user_answer: user_ans.clone(),
            correct_answer: correct_answer.clone(),
            sample_answer_zh: sample_answer_zh.clone(),
            is_correct,
            feedback: feedback.clone(),
            explanation_vi: explanation_vi.clone(),
            translation_vi: prompt_vi,
            error_highlight: String::new(),
            corrected_zh: corr_zh.clone(),
            corrected_pinyin: String::new(),
            grammar_tip: tip.clone(),
        });

        results.push(ExamQuestionResult {
            question_id: qid,
            order_index,
            user_answer: user_ans,
            correct_answer,
            sample_answer_zh,
            explanation_vi,
            translation_vi: String::new(),
            error_highlight: String::new(),
            corrected_zh: corr_zh,
            corrected_pinyin: String::new(),
            grammar_tip: tip,
            is_correct,
            feedback,
        });
    }

    let denom = total_questions.max(1) as f64;
    let score_percent = ((correct_count as f64 / denom) * 1000.0).round() / 10.0;
    let passed = score_percent >= 80.0;
    let now_iso = Utc::now().to_rfc3339();
    let detail_json = serde_json::to_string(&snapshots).ok();

    conn.execute(
        "INSERT INTO exam_attempts (hsk_level, test_number, score_percent, correct_count, total_questions, duration_sec, passed, created_at, detail_json)
         VALUES (?1, 99, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![lvl, score_percent, correct_count, total_questions, duration_sec, if passed { 1 } else { 0 }, now_iso, detail_json],
    )
    .map_err(|e| format!("Failed to save HSK30 exam_attempts: {e}"))?;

    let _ = conn.execute(
        "UPDATE exam_attempts
         SET detail_json = NULL
         WHERE detail_json IS NOT NULL
           AND id NOT IN (SELECT id FROM exam_attempts ORDER BY id DESC LIMIT 10)",
        [],
    );

    let progress = read_all_progress(&conn)?;
    Ok(ExamSubmitResponse {
        score_percent,
        correct_count,
        total_questions,
        passed,
        unlocked_next_level: None,
        results,
        progress,
    })
}

#[tauri::command]
pub fn mark_test3_ready_notified(
    state: State<'_, DbState>,
    hsk_level: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    conn.execute(
        "UPDATE level_progress SET test3_ready_notified = 1 WHERE hsk_level = ?1",
        params![hsk_level],
    )
    .map_err(|e| format!("Failed to mark test3_ready_notified: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn get_vocab_hub_counts(state: State<'_, DbState>) -> Result<VocabHubCounts, String> {
    let conn = state.0.lock().map_err(|_| "Database lock poisoned".to_string())?;
    let words_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM words", [], |r| r.get(0))
        .unwrap_or(0);
    let measure_words_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM measure_words", [], |r| r.get(0))
        .unwrap_or(0);
    let confusable_pairs_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM confusable_pairs", [], |r| r.get(0))
        .unwrap_or(0);
    Ok(VocabHubCounts {
        words_count,
        measure_words_count,
        confusable_pairs_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;

    #[test]
    fn test_adaptive_batch_hsk1_to_hsk2_spiral_review() {
        let tmp = std::env::temp_dir().join("panda_hsk_adaptive_test.db");
        let _ = std::fs::remove_file(&tmp);
        let conn = init_db(&tmp).expect("init_db");

        // 1. Mặc định active_level = '1' -> 100% HSK 1, không có thẻ ôn từ cấp thấp
        let b1 = build_adaptive_batch_internal(&conn, "1", "learn", 20).expect("batch 1");
        assert_eq!(b1.words.len(), 20);
        assert!(b1.words.iter().all(|w| w.word.hsk_level == "1" && !w.is_review_from_lower_level));

        // 2. Khi lên HSK 2 -> 75% HSK 2 (15 từ) + 25% ôn lại HSK 1 (5 từ gắn cờ is_review_from_lower_level = true)
        for mode in ["learn", "typing", "translation"] {
            let b2 = build_adaptive_batch_internal(&conn, "2", mode, 20).expect("batch 2");
            assert_eq!(b2.words.len(), 20, "Mode {mode} should have 20 words");
            let hsk2_cnt = b2.words.iter().filter(|w| w.word.hsk_level == "2" && !w.is_review_from_lower_level).count();
            let hsk1_rev_cnt = b2.words.iter().filter(|w| w.word.hsk_level == "1" && w.is_review_from_lower_level).count();
            assert_eq!(hsk2_cnt, 15, "Mode {mode} expected 15 HSK 2 words");
            assert_eq!(hsk1_rev_cnt, 5, "Mode {mode} expected 5 HSK 1 review words");

            if mode == "translation" {
                assert!(!b2.translations.is_empty());
                assert!(b2.translations.iter().any(|t| t.is_review_from_lower_level && t.hsk_level == "1"));
            }
        }

        drop(conn);
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn test_sprint_accepted_answers_synonyms() {
        let tmp = std::env::temp_dir().join("panda_hsk_sprint_syn_test.db");
        let _ = std::fs::remove_file(&tmp);
        let conn = init_db(&tmp).expect("init_db");

        // Ensure 杯 / 杯子 and 看 / 看见 exist or insert test rows
        let _ = conn.execute(
            "INSERT INTO words (hsk_level, hanzi, pinyin, pinyin_plain, pinyin_tone_num, han_viet, part_of_speech, meaning_vi)
             VALUES ('1', '杯', 'bēi', 'bei', 'bei1', 'bôi', 'Danh từ', 'cái cốc; ly')",
            [],
        );
        let mut stmt = conn
            .prepare(
                "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                        w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                        w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                        'new', 0, 0, NULL
                 FROM words w WHERE w.hanzi IN ('杯子', '看见') LIMIT 5",
            )
            .unwrap();
        let mut rows: Vec<WordWithSrs> = stmt
            .query_map([], map_word_row)
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        assert!(!rows.is_empty());
        populate_sprint_accepted_answers(&conn, &mut rows);

        if let Some(cup) = rows.iter().find(|w| w.hanzi == "杯子") {
            assert!(
                cup.accepted_answers.contains(&"杯".to_string()),
                "杯子 should accept 杯: {:?}",
                cup.accepted_answers
            );
        }

        drop(stmt);
        drop(conn);
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn test_picture_and_measure_quiz_filter_hsk1() {
        let tmp = std::env::temp_dir().join("panda_hsk_pic_lvl_test.db");
        let _ = std::fs::remove_file(&tmp);
        let conn = init_db(&tmp).expect("init_db");

        // Ensure HSK 1 and HSK 4 picture words exist
        let _ = conn.execute(
            "INSERT INTO words (hsk_level, hanzi, pinyin, pinyin_plain, pinyin_tone_num, han_viet, part_of_speech, meaning_vi, category, measure_word)
             VALUES ('4', '充电宝', 'chōngdiànbǎo', 'chongdianbao', 'chong1dian4bao3', 'sung điện bảo', 'Danh từ', 'sạc dự phòng', 'do_vat', '个')",
            [],
        );

        let mut stmt = conn
            .prepare(
                "SELECT w.hsk_level, w.hanzi
                 FROM words w
                 WHERE w.category IN ('dong_vat', 'trai_cay', 'do_vat', 'do_an')
                   AND CAST(CASE WHEN w.hsk_level = '7-9' THEN '7' ELSE w.hsk_level END AS INTEGER) <= 1
                 GROUP BY w.hanzi
                 ORDER BY RANDOM()
                 LIMIT 10",
            )
            .unwrap();
        let rows: Vec<(String, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        assert!(rows.len() <= 10, "Should cap at 10, got {}", rows.len());
        assert!(
            rows.iter().all(|(lvl, _)| lvl == "1"),
            "All HSK 1 picture quiz words must be level 1, got {:?}",
            rows
        );
        assert!(
            !rows.iter().any(|(_, h)| h == "充电宝"),
            "HSK 4 word must not appear in HSK 1 picture quiz"
        );

        // Also verify measure quiz filter even if HSK 2+ is unlocked
        let _ = conn.execute("UPDATE level_progress SET is_unlocked = 1 WHERE hsk_level = '2'", []);
        let mut mw_stmt = conn
            .prepare(
                "SELECT hsk_level
                 FROM words
                 WHERE CAST(CASE WHEN hsk_level = '7-9' THEN '7' ELSE hsk_level END AS INTEGER) <= 1
                   AND TRIM(measure_word) != ''
                 LIMIT 10",
            )
            .unwrap();
        let mw_lvls: Vec<String> = mw_stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        assert!(mw_lvls.iter().all(|l| l == "1"));

        drop(stmt);
        drop(mw_stmt);
        drop(conn);
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn test_placement_and_or_keywords() {
        // Test OR-keyword grading
        let (ok1, _) = grade_open_sentence("我家里有一只小猫。", &["有|没有".to_string(), "猫".to_string()]);
        assert!(ok1);
        let (ok2, _) = grade_open_sentence("我家里没有猫。", &["有|没有".to_string(), "猫".to_string()]);
        assert!(ok2);
        let (fail1, _) = grade_open_sentence("我喜欢小猫。", &["有|没有".to_string(), "猫".to_string()]);
        assert!(!fail1);

        // Verify placement test across all levels 5x
        let tmp = std::env::temp_dir().join("panda_hsk_placement_audit.db");
        let _ = std::fs::remove_file(&tmp);
        let conn = init_db(&tmp).expect("init_db");

        for &tgt in LEVEL_ORDER {
            let max_rank = crate::exam_generator::hsk_level_rank(tgt);
            for _round in 0..5 {
                let pos = LEVEL_ORDER.iter().position(|&l| l == tgt).unwrap();
                let included = &LEVEL_ORDER[..=pos];
                let ph: String = included
                    .iter()
                    .enumerate()
                    .map(|(i, _)| format!("?{}", i + 1))
                    .collect::<Vec<_>>()
                    .join(", ");
                let sql = format!(
                    "SELECT w.id, w.hsk_level, w.hanzi, w.pinyin, w.pinyin_plain, w.pinyin_tone_num,
                            w.han_viet, w.part_of_speech, w.meaning_vi, w.measure_word, w.usage_note,
                            w.example_zh, w.example_pinyin, w.example_vi, w.audio_word, w.audio_example,
                            'new', 0, 0, NULL
                     FROM words w
                     WHERE w.hsk_level IN ({ph})
                     ORDER BY RANDOM()
                     LIMIT 30"
                );
                let vals: Vec<rusqlite::types::Value> = included.iter().map(|l| l.to_string().into()).collect();
                let mut stmt = conn.prepare(&sql).unwrap();
                let pool: Vec<WordWithSrs> = stmt
                    .query_map(rusqlite::params_from_iter(vals), map_word_row)
                    .unwrap()
                    .filter_map(Result::ok)
                    .collect();
                assert!(!pool.is_empty());
                for w in &pool {
                    assert!(
                        crate::exam_generator::hsk_level_rank(&w.hsk_level) <= max_rank,
                        "Placement pool word {} (HSK {}) exceeds target HSK {}",
                        w.hanzi,
                        w.hsk_level,
                        tgt
                    );
                }
            }
        }

        drop(conn);
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn test_translation_batch_uses_verified_only() {
        let tmp = std::env::temp_dir().join("panda_hsk_trans_verified_test.db");
        let _ = std::fs::remove_file(&tmp);
        let conn = init_db(&tmp).expect("init_db");

        for &lvl in LEVEL_ORDER {
            let max_rank = crate::exam_generator::hsk_level_rank(lvl);
            let items = collect_verified_translation_items(&conn, lvl, 20)
                .unwrap_or_else(|e| panic!("HSK {lvl} translation failed: {e}"));
            assert!(!items.is_empty(), "HSK {lvl} should have verified translation items");
            for item in &items {
                assert!(
                    crate::exam_generator::hsk_level_rank(&item.hsk_level) <= max_rank,
                    "Translation item '{}' (HSK {}) exceeds target HSK {}",
                    item.sentence_zh,
                    item.hsk_level,
                    lvl
                );
                assert!(!item.sentence_zh.trim().is_empty());
                assert!(!item.sentence_pinyin.trim().is_empty());
                assert!(!item.sentence_vi.trim().is_empty());
                assert!(!item.sentence_zh.contains("在老师的帮助下，他学会了"));
                assert!(!item.sentence_zh.contains("为了做好准备，他提前了解了"));
            }
        }

        drop(conn);
        let _ = std::fs::remove_file(&tmp);
    }
}
