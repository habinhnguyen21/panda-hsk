use rusqlite::{params, Connection};
use serde::Deserialize;

const HSK30_SEED_JSON: &str = include_str!("../../data/hsk_seed_data.json");

#[derive(Deserialize)]
struct SeedRoot {
    #[serde(default)]
    dialogues: Vec<SeedDialogue>,
    #[serde(default)]
    exam_passages: Vec<SeedPassage>,
    #[serde(default)]
    exam_questions: Vec<SeedQuestion>,
}

#[derive(Deserialize)]
struct SeedDialogue {
    hsk_level: String,
    title_zh: String,
    title_vi: String,
    topic: String,
    #[serde(default = "default_medium")]
    difficulty: String,
    #[serde(default = "default_speed")]
    tts_speed: f64,
    lines: serde_json::Value,
}

#[derive(Deserialize)]
struct SeedPassage {
    hsk_level: String,
    title: String,
    content_zh: String,
    content_pinyin: String,
    content_vi: String,
    #[serde(default = "default_reading")]
    skill: String,
    #[serde(default = "default_medium")]
    difficulty: String,
    #[serde(default = "default_topic")]
    topic_tag: String,
}

#[derive(Deserialize)]
struct SeedQuestion {
    hsk_level: String,
    part_code: String,
    order_index: i32,
    skill: String,
    difficulty: String,
    #[serde(default = "default_topic")]
    topic_tag: String,
    prompt_zh: String,
    #[serde(default)]
    prompt_pinyin: String,
    #[serde(default)]
    prompt_vi: String,
    #[serde(default)]
    tts_script: serde_json::Value,
    #[serde(default)]
    options: Vec<String>,
    #[serde(default)]
    options_pinyin: Vec<String>,
    #[serde(default)]
    correct_answer: String,
    #[serde(default)]
    required_keywords: Vec<String>,
    #[serde(default)]
    sample_answer_zh: String,
    #[serde(default)]
    explanation_vi: String,
    #[serde(default)]
    rubric: serde_json::Value,
}

fn default_medium() -> String {
    "medium".to_string()
}
fn default_speed() -> f64 {
    1.0
}
fn default_reading() -> String {
    "reading".to_string()
}
fn default_topic() -> String {
    "chung".to_string()
}

pub fn seed_hsk30_bundle(conn: &Connection) -> Result<(), String> {
    let parsed: SeedRoot = serde_json::from_str(HSK30_SEED_JSON)
        .map_err(|e| format!("Failed to parse hsk_seed_data.json: {e}"))?;

    // 1. Seed dialogues idempotently
    for d in parsed.dialogues {
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM dialogues WHERE hsk_level = ?1 AND title_zh = ?2",
                params![d.hsk_level, d.title_zh],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if exists == 0 {
            let lines_json = serde_json::to_string(&d.lines).unwrap_or_else(|_| "[]".to_string());
            conn.execute(
                "INSERT INTO dialogues (hsk_level, title_zh, title_vi, topic, lines_json, difficulty, tts_speed, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'approved')",
                params![
                    d.hsk_level,
                    d.title_zh,
                    d.title_vi,
                    d.topic,
                    lines_json,
                    d.difficulty,
                    d.tts_speed
                ],
            )
            .map_err(|e| format!("Failed to seed HSK30 dialogue: {e}"))?;
        }
    }

    // 2. Seed exam_passages idempotently
    for p in parsed.exam_passages {
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM exam_passages WHERE hsk_level = ?1 AND title = ?2",
                params![p.hsk_level, p.title],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if exists == 0 {
            conn.execute(
                "INSERT INTO exam_passages (hsk_level, title, content_zh, content_pinyin, content_vi, skill, difficulty, topic_tag, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'approved')",
                params![
                    p.hsk_level,
                    p.title,
                    p.content_zh,
                    p.content_pinyin,
                    p.content_vi,
                    p.skill,
                    p.difficulty,
                    p.topic_tag
                ],
            )
            .map_err(|e| format!("Failed to seed HSK30 passage: {e}"))?;
        }
    }

    // 3. Seed 4-skill HSK 3.0 exam_questions under test_number = 99 (idempotent per level + order_index)
    for q in parsed.exam_questions {
        let q_exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM exam_questions WHERE test_number = 99 AND hsk_level = ?1 AND order_index = ?2",
                params![q.hsk_level, q.order_index],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if q_exists > 0 {
            continue;
        }
        let options_json = serde_json::to_string(&q.options).unwrap_or_else(|_| "[]".to_string());
        let options_py_json = serde_json::to_string(&q.options_pinyin).unwrap_or_else(|_| "[]".to_string());
        let req_kw_json = serde_json::to_string(&q.required_keywords).unwrap_or_else(|_| "[]".to_string());
        let tts_json = if q.tts_script.is_null() {
            "[]".to_string()
        } else {
            serde_json::to_string(&q.tts_script).unwrap_or_else(|_| "[]".to_string())
        };
        let rubric_json = if q.rubric.is_null() {
            "{}".to_string()
        } else {
            serde_json::to_string(&q.rubric).unwrap_or_else(|_| "{}".to_string())
        };

        conn.execute(
            "INSERT INTO exam_questions (
                hsk_level, test_number, part_code, order_index,
                prompt_zh, prompt_pinyin, prompt_vi,
                options_json, options_pinyin_json, correct_answer,
                required_keywords_json, sample_answer_zh, explanation_vi,
                skill, difficulty, topic_tag, tts_script_json, rubric_json, status
             ) VALUES (?1, 99, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, 'approved')",
            params![
                q.hsk_level,
                q.part_code,
                q.order_index,
                q.prompt_zh,
                q.prompt_pinyin,
                q.prompt_vi,
                options_json,
                options_py_json,
                q.correct_answer,
                req_kw_json,
                q.sample_answer_zh,
                q.explanation_vi,
                q.skill,
                q.difficulty,
                q.topic_tag,
                tts_json,
                rubric_json,
            ],
        )
        .map_err(|e| format!("Failed to seed HSK30 question: {e}"))?;
    }

    Ok(())
}
