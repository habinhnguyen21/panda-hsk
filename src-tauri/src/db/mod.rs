pub mod seed;
pub mod seed_confusable;
pub mod seed_dialogues;
pub mod seed_exam;
pub mod seed_hsk30;
pub mod seed_themes;
pub mod seed_translation;

use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

pub struct DbState(pub Mutex<Connection>);

fn init_content_schema_and_seed(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;

        CREATE TABLE IF NOT EXISTS words (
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
            audio_example TEXT NOT NULL DEFAULT '',
            category TEXT NOT NULL DEFAULT 'chung'
        );

        CREATE VIRTUAL TABLE IF NOT EXISTS words_fts USING fts5(
            hanzi,
            pinyin_plain,
            han_viet,
            meaning_vi,
            content='words',
            content_rowid='id'
        );

        CREATE TRIGGER IF NOT EXISTS words_ai AFTER INSERT ON words BEGIN
            INSERT INTO words_fts(rowid, hanzi, pinyin_plain, han_viet, meaning_vi)
            VALUES (new.id, new.hanzi, new.pinyin_plain, new.han_viet, new.meaning_vi);
        END;

        CREATE TRIGGER IF NOT EXISTS words_ad AFTER DELETE ON words BEGIN
            INSERT INTO words_fts(words_fts, rowid, hanzi, pinyin_plain, han_viet, meaning_vi)
            VALUES ('delete', old.id, old.hanzi, old.pinyin_plain, old.han_viet, old.meaning_vi);
        END;

        CREATE TRIGGER IF NOT EXISTS words_au AFTER UPDATE ON words BEGIN
            INSERT INTO words_fts(words_fts, rowid, hanzi, pinyin_plain, han_viet, meaning_vi)
            VALUES ('delete', old.id, old.hanzi, old.pinyin_plain, old.han_viet, old.meaning_vi);
            INSERT INTO words_fts(rowid, hanzi, pinyin_plain, han_viet, meaning_vi)
            VALUES (new.id, new.hanzi, new.pinyin_plain, new.han_viet, new.meaning_vi);
        END;

        CREATE TABLE IF NOT EXISTS measure_words (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            mw TEXT NOT NULL,
            pinyin TEXT NOT NULL,
            stage TEXT NOT NULL,
            usage_note TEXT NOT NULL,
            example_zh TEXT NOT NULL,
            example_vi TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS exam_passages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hsk_level TEXT NOT NULL,
            title TEXT NOT NULL,
            content_zh TEXT NOT NULL,
            content_pinyin TEXT NOT NULL DEFAULT '',
            content_vi TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS exam_word_banks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hsk_level TEXT NOT NULL,
            words_json TEXT NOT NULL,
            words_pinyin_json TEXT NOT NULL DEFAULT '[]'
        );

        CREATE TABLE IF NOT EXISTS exam_questions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hsk_level TEXT NOT NULL,
            test_number INTEGER NOT NULL,
            part_code TEXT NOT NULL,
            order_index INTEGER NOT NULL,
            passage_id INTEGER,
            word_bank_id INTEGER,
            image_path TEXT,
            prompt_zh TEXT NOT NULL,
            prompt_pinyin TEXT NOT NULL DEFAULT '',
            prompt_vi TEXT NOT NULL DEFAULT '',
            options_json TEXT NOT NULL DEFAULT '[]',
            options_pinyin_json TEXT NOT NULL DEFAULT '[]',
            correct_answer TEXT NOT NULL DEFAULT '',
            required_keywords_json TEXT NOT NULL DEFAULT '[]',
            sample_answer_zh TEXT NOT NULL DEFAULT '',
            explanation_vi TEXT NOT NULL DEFAULT '',
            translation_vi TEXT NOT NULL DEFAULT '',
            error_highlight TEXT NOT NULL DEFAULT '',
            corrected_zh TEXT NOT NULL DEFAULT '',
            corrected_pinyin TEXT NOT NULL DEFAULT '',
            grammar_tip TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS translation_exercises (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hsk_level TEXT NOT NULL,
            target_keyword TEXT NOT NULL DEFAULT '',
            sentence_zh TEXT NOT NULL,
            sentence_pinyin TEXT NOT NULL DEFAULT '',
            sentence_vi TEXT NOT NULL,
            grammar_point TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS confusable_pairs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hsk_level TEXT NOT NULL,
            pair_type TEXT NOT NULL,
            title TEXT NOT NULL,
            items_json TEXT NOT NULL,
            quick_quiz_json TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS dialogues (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hsk_level TEXT NOT NULL,
            title_zh TEXT NOT NULL,
            title_vi TEXT NOT NULL,
            topic TEXT NOT NULL,
            lines_json TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| format!("Failed to initialize content schema: {e}"))?;

    let table_sql: String = conn
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type='table' AND name='words'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_default();

    if table_sql.contains("UNIQUE(") {
        conn.execute_batch(
            "
            PRAGMA foreign_keys = OFF;
            DROP TRIGGER IF EXISTS words_ai;
            DROP TRIGGER IF EXISTS words_ad;
            DROP TRIGGER IF EXISTS words_au;
            CREATE TABLE words_new (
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
            INSERT INTO words_new SELECT * FROM words;
            DROP TABLE words;
            ALTER TABLE words_new RENAME TO words;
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
            INSERT INTO words_fts(words_fts) VALUES('rebuild');
            PRAGMA foreign_keys = ON;
            ",
        )
        .map_err(|e| format!("Failed to migrate words unique constraint: {e}"))?;
    }

    let mw_sql: String = conn
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type='table' AND name='measure_words'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_default();

    if mw_sql.contains("UNIQUE") {
        conn.execute_batch(
            "
            DROP TABLE IF EXISTS measure_words;
            CREATE TABLE measure_words (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                mw TEXT NOT NULL,
                pinyin TEXT NOT NULL,
                stage TEXT NOT NULL,
                usage_note TEXT NOT NULL,
                example_zh TEXT NOT NULL,
                example_vi TEXT NOT NULL
            );
            ",
        )
        .map_err(|e| format!("Failed to migrate measure_words table: {e}"))?;
    }

    let _ = conn.execute("ALTER TABLE exam_passages ADD COLUMN content_pinyin TEXT NOT NULL DEFAULT ''", []);
    let _ = conn.execute("ALTER TABLE exam_word_banks ADD COLUMN words_pinyin_json TEXT NOT NULL DEFAULT '[]'", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN prompt_pinyin TEXT NOT NULL DEFAULT ''", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN options_pinyin_json TEXT NOT NULL DEFAULT '[]'", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN translation_vi TEXT NOT NULL DEFAULT ''", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN error_highlight TEXT NOT NULL DEFAULT ''", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN corrected_zh TEXT NOT NULL DEFAULT ''", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN corrected_pinyin TEXT NOT NULL DEFAULT ''", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN grammar_tip TEXT NOT NULL DEFAULT ''", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN skill TEXT NOT NULL DEFAULT 'reading'", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN difficulty TEXT NOT NULL DEFAULT 'medium'", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN topic_tag TEXT NOT NULL DEFAULT 'chung'", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN tts_script_json TEXT NOT NULL DEFAULT '[]'", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN rubric_json TEXT NOT NULL DEFAULT '{}'", []);
    let _ = conn.execute("ALTER TABLE exam_questions ADD COLUMN status TEXT NOT NULL DEFAULT 'approved'", []);
    let _ = conn.execute("ALTER TABLE exam_passages ADD COLUMN skill TEXT NOT NULL DEFAULT 'reading'", []);
    let _ = conn.execute("ALTER TABLE exam_passages ADD COLUMN difficulty TEXT NOT NULL DEFAULT 'medium'", []);
    let _ = conn.execute("ALTER TABLE exam_passages ADD COLUMN topic_tag TEXT NOT NULL DEFAULT 'chung'", []);
    let _ = conn.execute("ALTER TABLE exam_passages ADD COLUMN status TEXT NOT NULL DEFAULT 'approved'", []);
    let _ = conn.execute("ALTER TABLE dialogues ADD COLUMN difficulty TEXT NOT NULL DEFAULT 'easy'", []);
    let _ = conn.execute("ALTER TABLE dialogues ADD COLUMN tts_speed REAL NOT NULL DEFAULT 1.0", []);
    let _ = conn.execute("ALTER TABLE dialogues ADD COLUMN status TEXT NOT NULL DEFAULT 'approved'", []);
    let _ = conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS exam_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id TEXT NOT NULL DEFAULT 'default',
            hsk_level TEXT NOT NULL,
            exam_session_id TEXT NOT NULL,
            question_id INTEGER NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE INDEX IF NOT EXISTS idx_exam_q_filter
            ON exam_questions(hsk_level, skill, part_code, difficulty, status);
        CREATE INDEX IF NOT EXISTS idx_exam_history_user_lvl
            ON exam_history(user_id, hsk_level, created_at);
        ",
    );
    let _ = conn.execute("ALTER TABLE words ADD COLUMN category TEXT NOT NULL DEFAULT 'chung'", []);
    let _ = conn.execute("ALTER TABLE words ADD COLUMN example_quality INTEGER NOT NULL DEFAULT 1", []);
    let _ = conn.execute(
        "UPDATE words SET example_quality = 0
         WHERE TRIM(COALESCE(example_zh, '')) = ''
            OR TRIM(COALESCE(example_vi, '')) = ''
            OR example_zh LIKE '%我每天都会认真%'
            OR example_zh LIKE '%老师今天给我介绍了%'
            OR example_zh LIKE '%在老师的帮助下，我学会了%'
            OR example_zh LIKE '%为了做好准备，我提前了解了%'
            OR example_zh LIKE '%小张今天去买了%'
            OR example_zh LIKE '%小张在家里有%'
            OR example_zh LIKE '%今天天气很好玩儿%'
            OR example_zh LIKE '%老师今天给我们看了%'",
        [],
    );

    let _ = conn.execute(
        "DELETE FROM exam_questions WHERE test_number IN (1, 2, 3) AND (prompt_zh LIKE '%我每天都会认真%' OR prompt_zh LIKE '%在老师的帮助%')",
        [],
    );
    seed::seed_initial_data(conn)?;
    seed_exam::seed_hsk3_exam(conn)?;
    seed_translation::seed_translation_exercises(conn)?;
    seed_confusable::seed_confusable_pairs(conn)?;
    seed_themes::seed_themed_words(conn)?;
    seed_dialogues::seed_dialogues_if_empty(conn)?;
    seed_hsk30::seed_hsk30_bundle(conn)?;
    Ok(())
}

fn init_user_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;

        CREATE TABLE IF NOT EXISTS srs_progress (
            word_id INTEGER PRIMARY KEY,
            read_stability REAL NOT NULL DEFAULT 1.0,
            read_difficulty REAL NOT NULL DEFAULT 5.0,
            read_due TEXT,
            type_stability REAL NOT NULL DEFAULT 1.0,
            type_difficulty REAL NOT NULL DEFAULT 5.0,
            type_due TEXT,
            reps INTEGER NOT NULL DEFAULT 0,
            lapses INTEGER NOT NULL DEFAULT 0,
            error_count INTEGER NOT NULL DEFAULT 0,
            last_error_at TEXT,
            last_error_source TEXT,
            last_rating TEXT,
            status TEXT NOT NULL DEFAULT 'new',
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS study_stats (
            date TEXT PRIMARY KEY,
            reviewed_count INTEGER NOT NULL DEFAULT 0,
            typing_attempts INTEGER NOT NULL DEFAULT 0,
            typing_correct INTEGER NOT NULL DEFAULT 0,
            streak INTEGER NOT NULL DEFAULT 0,
            lessons_completed INTEGER NOT NULL DEFAULT 0,
            is_frozen INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS level_progress (
            hsk_level TEXT PRIMARY KEY,
            is_unlocked INTEGER NOT NULL DEFAULT 0,
            test1_best_score REAL NOT NULL DEFAULT 0,
            test1_passed INTEGER NOT NULL DEFAULT 0,
            test2_best_score REAL NOT NULL DEFAULT 0,
            test2_passed INTEGER NOT NULL DEFAULT 0,
            test3_best_score REAL NOT NULL DEFAULT 0,
            test3_passed INTEGER NOT NULL DEFAULT 0,
            sprint_best INTEGER NOT NULL DEFAULT 0,
            sprint_passed INTEGER NOT NULL DEFAULT 0,
            dictation_passed INTEGER NOT NULL DEFAULT 0,
            measure_quiz_passed INTEGER NOT NULL DEFAULT 0,
            picture_quiz_passed INTEGER NOT NULL DEFAULT 0,
            test3_ready_notified INTEGER NOT NULL DEFAULT 0,
            unlocked_at TEXT
        );

        INSERT OR IGNORE INTO level_progress (hsk_level, is_unlocked, unlocked_at)
        VALUES ('1', 1, datetime('now'));
        INSERT OR IGNORE INTO level_progress (hsk_level, is_unlocked) VALUES ('2', 0);
        INSERT OR IGNORE INTO level_progress (hsk_level, is_unlocked) VALUES ('3', 0);
        INSERT OR IGNORE INTO level_progress (hsk_level, is_unlocked) VALUES ('4', 0);
        INSERT OR IGNORE INTO level_progress (hsk_level, is_unlocked) VALUES ('5', 0);
        INSERT OR IGNORE INTO level_progress (hsk_level, is_unlocked) VALUES ('6', 0);
        INSERT OR IGNORE INTO level_progress (hsk_level, is_unlocked) VALUES ('7-9', 0);

        CREATE TABLE IF NOT EXISTS test_attempts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hsk_level TEXT NOT NULL,
            test_number INTEGER NOT NULL,
            score_percent REAL NOT NULL,
            total_questions INTEGER NOT NULL,
            correct_count INTEGER NOT NULL,
            duration_sec INTEGER NOT NULL,
            passed INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            detail_json TEXT
        );

        CREATE TABLE IF NOT EXISTS exam_attempts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hsk_level TEXT NOT NULL,
            test_number INTEGER NOT NULL,
            score_percent REAL NOT NULL,
            correct_count INTEGER NOT NULL,
            total_questions INTEGER NOT NULL,
            duration_sec INTEGER NOT NULL,
            passed INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            detail_json TEXT
        );

        CREATE TABLE IF NOT EXISTS app_settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        INSERT OR IGNORE INTO app_settings (key, value) VALUES ('active_level', '1');

        CREATE TABLE IF NOT EXISTS sprint_records (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hsk_level TEXT NOT NULL,
            score INTEGER NOT NULL DEFAULT 0,
            correct_count INTEGER NOT NULL DEFAULT 0,
            wrong_count INTEGER NOT NULL DEFAULT 0,
            combo_max INTEGER NOT NULL DEFAULT 0,
            wpm INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS panda_profile (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            bamboo_leaves INTEGER NOT NULL DEFAULT 0,
            total_earned INTEGER NOT NULL DEFAULT 0,
            active_theme TEXT NOT NULL DEFAULT 'cream',
            unlocked_themes_json TEXT NOT NULL DEFAULT '[\"cream\"]',
            streak_freezes INTEGER NOT NULL DEFAULT 0,
            daily_bonus_date TEXT
        );

        CREATE TABLE IF NOT EXISTS stage_sprint_progress (
            hsk_level TEXT NOT NULL,
            stage_index INTEGER NOT NULL,
            best_correct INTEGER NOT NULL DEFAULT 0,
            passed INTEGER NOT NULL DEFAULT 0,
            completed_at TEXT,
            PRIMARY KEY (hsk_level, stage_index)
        );

        CREATE TABLE IF NOT EXISTS user_profile (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            display_name TEXT NOT NULL DEFAULT '',
            birth_date TEXT NOT NULL DEFAULT '',
            self_reported_level TEXT NOT NULL DEFAULT 'beginner',
            verified_level TEXT NOT NULL DEFAULT '1',
            terms_accepted INTEGER NOT NULL DEFAULT 0,
            terms_accepted_at TEXT,
            onboarding_completed INTEGER NOT NULL DEFAULT 0,
            tour_completed INTEGER NOT NULL DEFAULT 0,
            is_vip_oanh INTEGER NOT NULL DEFAULT 0,
            vip_gift_claimed INTEGER NOT NULL DEFAULT 0,
            birthday_shown_year INTEGER NOT NULL DEFAULT 0,
            shown_unlock_levels_json TEXT NOT NULL DEFAULT '[\"1\"]'
        );

        CREATE TABLE IF NOT EXISTS daily_points_log (
            date TEXT PRIMARY KEY,
            lesson_count INTEGER NOT NULL DEFAULT 0,
            srs_words_count INTEGER NOT NULL DEFAULT 0,
            srs_word_ids_json TEXT NOT NULL DEFAULT '[]',
            minigame_count INTEGER NOT NULL DEFAULT 0,
            translation_count INTEGER NOT NULL DEFAULT 0,
            exam_scored_count INTEGER NOT NULL DEFAULT 0,
            checkin_claimed INTEGER NOT NULL DEFAULT 0,
            raw_points INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS exam_first_pass_log (
            hsk_level TEXT NOT NULL,
            test_number INTEGER NOT NULL,
            first_pass_scored INTEGER NOT NULL DEFAULT 1,
            best_score REAL NOT NULL DEFAULT 0,
            PRIMARY KEY (hsk_level, test_number)
        );

        CREATE TABLE IF NOT EXISTS weekly_bonus_log (
            week_key TEXT PRIMARY KEY
        );
        INSERT OR IGNORE INTO user_profile (id) VALUES (1);

        CREATE TABLE IF NOT EXISTS daily_quests (
            date TEXT PRIMARY KEY,
            quest_modes_json TEXT NOT NULL,
            completed_modes_json TEXT NOT NULL DEFAULT '[]',
            reward_claimed INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS weekly_leaderboard (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            week_key TEXT NOT NULL,
            member_name TEXT NOT NULL,
            is_self INTEGER NOT NULL DEFAULT 0,
            words_reviewed INTEGER NOT NULL DEFAULT 0,
            lessons_completed INTEGER NOT NULL DEFAULT 0,
            typing_accuracy REAL NOT NULL DEFAULT 0,
            streak_days INTEGER NOT NULL DEFAULT 0,
            score INTEGER NOT NULL DEFAULT 0,
            updated_at TEXT NOT NULL,
            UNIQUE(week_key, member_name, is_self)
        );
        ",
    )
    .map_err(|e| format!("Failed to initialize user schema: {e}"))?;

    let _ = conn.execute("ALTER TABLE srs_progress ADD COLUMN error_count INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE study_stats ADD COLUMN lessons_completed INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE study_stats ADD COLUMN is_frozen INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE panda_profile ADD COLUMN streak_freezes INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE srs_progress ADD COLUMN last_error_at TEXT", []);
    let _ = conn.execute("ALTER TABLE srs_progress ADD COLUMN last_error_source TEXT", []);
    let _ = conn.execute("ALTER TABLE srs_progress ADD COLUMN last_rating TEXT", []);
    let _ = conn.execute("ALTER TABLE level_progress ADD COLUMN sprint_best INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE level_progress ADD COLUMN sprint_passed INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE level_progress ADD COLUMN dictation_passed INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE level_progress ADD COLUMN measure_quiz_passed INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE level_progress ADD COLUMN picture_quiz_passed INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE level_progress ADD COLUMN test3_ready_notified INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE exam_attempts ADD COLUMN detail_json TEXT", []);
    let _ = conn.execute("ALTER TABLE weekly_leaderboard ADD COLUMN hsk_level TEXT NOT NULL DEFAULT '1'", []);
    let _ = conn.execute("ALTER TABLE user_profile ADD COLUMN is_vip_oanh INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE user_profile ADD COLUMN vip_gift_claimed INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE user_profile ADD COLUMN birthday_shown_year INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE user_profile ADD COLUMN shown_unlock_levels_json TEXT NOT NULL DEFAULT '[\"1\"]'", []);
    let _ = conn.execute("ALTER TABLE panda_profile ADD COLUMN active_theme TEXT NOT NULL DEFAULT 'cream'", []);
    let _ = conn.execute("ALTER TABLE panda_profile ADD COLUMN unlocked_themes_json TEXT NOT NULL DEFAULT '[\"cream\"]'", []);
    let _ = conn.execute(
        "INSERT OR IGNORE INTO panda_profile (id, bamboo_leaves, total_earned, active_theme, unlocked_themes_json)
         VALUES (1, 0, 0, 'cream', '[\"cream\"]')",
        [],
    );
    Ok(())
}

fn migrate_legacy_user_data(user_conn: &Connection, legacy_path: &Path) {
    let legacy_str = legacy_path.to_string_lossy().to_string();
    if user_conn
        .execute("ATTACH DATABASE ?1 AS legacy", params![legacy_str])
        .is_err()
    {
        return;
    }

    let copy_queries = [
        "INSERT OR REPLACE INTO main.srs_progress (word_id, read_stability, read_difficulty, read_due, type_stability, type_difficulty, type_due, reps, lapses, error_count, last_error_at, last_error_source, status, updated_at)
         SELECT word_id, read_stability, read_difficulty, read_due, type_stability, type_difficulty, type_due, reps, lapses, COALESCE(error_count, 0), last_error_at, last_error_source, status, updated_at FROM legacy.srs_progress",
        "INSERT OR REPLACE INTO main.study_stats SELECT * FROM legacy.study_stats",
        "INSERT OR REPLACE INTO main.level_progress SELECT * FROM legacy.level_progress",
        "INSERT INTO main.test_attempts (hsk_level, test_number, score_percent, total_questions, correct_count, duration_sec, passed, created_at)
         SELECT hsk_level, test_number, score_percent, total_questions, correct_count, duration_sec, passed, created_at FROM legacy.test_attempts",
        "INSERT INTO main.exam_attempts (hsk_level, test_number, score_percent, correct_count, total_questions, duration_sec, passed, created_at)
         SELECT hsk_level, test_number, score_percent, correct_count, total_questions, duration_sec, passed, created_at FROM legacy.exam_attempts",
        "INSERT OR REPLACE INTO main.app_settings SELECT * FROM legacy.app_settings",
        "INSERT INTO main.sprint_records (hsk_level, score, correct_count, wrong_count, combo_max, wpm, created_at)
         SELECT hsk_level, score, correct_count, wrong_count, combo_max, wpm, created_at FROM legacy.sprint_records",
        "INSERT OR REPLACE INTO main.panda_profile SELECT * FROM legacy.panda_profile",
    ];
    for q in copy_queries {
        let _ = user_conn.execute(q, []);
    }

    let _ = user_conn.execute("DETACH DATABASE legacy", []);
}

pub fn init_split_db(
    user_db_path: &Path,
    content_db_path: &Path,
    resource_content_db: Option<&Path>,
    legacy_db_path: Option<&Path>,
) -> Result<Connection, String> {
    if let Some(parent) = user_db_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create user db dir: {e}"))?;
    }
    if let Some(parent) = content_db_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create content db dir: {e}"))?;
    }

    // Copy prebuilt content.db from resources if content.db doesn't exist yet
    if !content_db_path.exists() {
        if let Some(res_path) = resource_content_db {
            if res_path.exists() {
                let _ = std::fs::copy(res_path, content_db_path);
            }
        }
    }

    {
        let content_conn = Connection::open(content_db_path)
            .map_err(|e| format!("Failed to open content.db: {e}"))?;
        init_content_schema_and_seed(&content_conn)?;
    }

    let user_existed = user_db_path.exists();
    let user_conn = Connection::open(user_db_path)
        .map_err(|e| format!("Failed to open user.db: {e}"))?;
    init_user_schema(&user_conn)?;

    if !user_existed {
        if let Some(leg) = legacy_db_path {
            if leg.exists() {
                migrate_legacy_user_data(&user_conn, leg);
                let migrated_bak = leg.with_extension("db.migrated");
                let _ = std::fs::rename(leg, migrated_bak);
            }
        }
    }

    let content_str = content_db_path.to_string_lossy().to_string();
    user_conn
        .execute("ATTACH DATABASE ?1 AS content", params![content_str])
        .map_err(|e| format!("Failed to attach content.db: {e}"))?;

    Ok(user_conn)
}

pub fn init_db(db_path: &Path) -> Result<Connection, String> {
    let parent = db_path.parent().unwrap_or_else(|| Path::new("."));
    let stem = db_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("panda_hsk");
    let user_db = parent.join(format!("{stem}_user.db"));
    let content_db = parent.join(format!("{stem}_content.db"));
    init_split_db(&user_db, &content_db, None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exact_11000_hsk3_words_seeded() {
        let tmp = std::env::temp_dir().join("panda_hsk_test_11k.db");
        let _ = std::fs::remove_file(&tmp);
        let _ = std::fs::remove_file(std::env::temp_dir().join("panda_hsk_test_11k_user.db"));
        let _ = std::fs::remove_file(std::env::temp_dir().join("panda_hsk_test_11k_content.db"));

        let conn = init_db(&tmp).expect("init_db should succeed");
        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM words", [], |r| r.get(0))
            .unwrap();
        assert!(total >= 11000);

        let expected = [
            ("1", 300i64),
            ("2", 200i64),
            ("3", 500i64),
            ("4", 1000i64),
            ("5", 1600i64),
            ("6", 1800i64),
            ("7-9", 5600i64),
        ];

        for (lvl, count) in expected {
            let actual: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM words WHERE hsk_level = ?1",
                    [lvl],
                    |r| r.get(0),
                )
                .unwrap();
            assert!(actual >= count, "Mismatch on HSK {lvl}: {actual} < {count}");
        }

        let mw_total: i64 = conn
            .query_row("SELECT COUNT(*) FROM measure_words", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mw_total, 149);

        drop(conn);
        let _ = std::fs::remove_file(std::env::temp_dir().join("panda_hsk_test_11k_user.db"));
        let _ = std::fs::remove_file(std::env::temp_dir().join("panda_hsk_test_11k_content.db"));
    }
}
