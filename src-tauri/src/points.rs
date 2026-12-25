use chrono::{Datelike, Duration, NaiveDate};
use rusqlite::{params, Connection};

const LEVEL_ORDER: &[&str] = &["1", "2", "3", "4", "5", "6", "7-9"];

pub fn level_rank(lvl: &str) -> usize {
    LEVEL_ORDER
        .iter()
        .position(|&x| x == lvl.trim())
        .unwrap_or(0)
}

pub fn level_multiplier(lvl: &str) -> f64 {
    match lvl.trim() {
        "1" | "2" => 1.0,
        "3" | "4" => 1.1,
        "5" | "6" => 1.2,
        "7-9" => 1.3,
        _ => 1.0,
    }
}

pub fn get_highest_hsk_level(conn: &Connection) -> String {
    let verified: String = conn
        .query_row(
            "SELECT COALESCE(verified_level, '1') FROM user_profile WHERE id = 1",
            [],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "1".to_string());

    let mut best = verified.trim().to_string();
    if best.is_empty() {
        best = "1".to_string();
    }

    if let Ok(mut stmt) = conn.prepare(
        "SELECT hsk_level FROM level_progress WHERE is_unlocked = 1",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) {
            for lvl in rows.flatten() {
                if level_rank(&lvl) > level_rank(&best) {
                    best = lvl;
                }
            }
        }
    }
    best
}

fn ensure_daily_row(conn: &Connection, date: &str) {
    let _ = conn.execute(
        "INSERT OR IGNORE INTO daily_points_log (date) VALUES (?1)",
        params![date],
    );
}

pub fn award_lesson_points(conn: &Connection, date: &str) -> i64 {
    ensure_daily_row(conn, date);
    let count: i64 = conn
        .query_row(
            "SELECT lesson_count FROM daily_points_log WHERE date = ?1",
            params![date],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if count >= 4 {
        return 0;
    }
    let _ = conn.execute(
        "UPDATE daily_points_log
         SET lesson_count = lesson_count + 1,
             raw_points = raw_points + 50
         WHERE date = ?1",
        params![date],
    );
    50
}

pub fn award_srs_word_point(conn: &Connection, date: &str, word_id: i64) -> i64 {
    ensure_daily_row(conn, date);
    let (count, ids_json): (i64, String) = conn
        .query_row(
            "SELECT srs_words_count, srs_word_ids_json FROM daily_points_log WHERE date = ?1",
            params![date],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap_or((0, "[]".to_string()));
    if count >= 50 {
        return 0;
    }
    let mut ids: Vec<i64> = serde_json::from_str(&ids_json).unwrap_or_default();
    if ids.contains(&word_id) {
        return 0;
    }
    ids.push(word_id);
    let next_json = serde_json::to_string(&ids).unwrap_or_else(|_| "[]".to_string());
    let _ = conn.execute(
        "UPDATE daily_points_log
         SET srs_words_count = srs_words_count + 1,
             srs_word_ids_json = ?2,
             raw_points = raw_points + 2
         WHERE date = ?1",
        params![date, next_json],
    );
    2
}

pub fn award_minigame_points(conn: &Connection, date: &str) -> i64 {
    ensure_daily_row(conn, date);
    let count: i64 = conn
        .query_row(
            "SELECT minigame_count FROM daily_points_log WHERE date = ?1",
            params![date],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if count >= 2 {
        return 0;
    }
    let _ = conn.execute(
        "UPDATE daily_points_log
         SET minigame_count = minigame_count + 1,
             raw_points = raw_points + 15
         WHERE date = ?1",
        params![date],
    );
    15
}

pub fn award_translation_points(conn: &Connection, date: &str, is_correct: bool) -> i64 {
    if !is_correct {
        return 0;
    }
    ensure_daily_row(conn, date);
    let count: i64 = conn
        .query_row(
            "SELECT translation_count FROM daily_points_log WHERE date = ?1",
            params![date],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if count >= 10 {
        return 0;
    }
    let _ = conn.execute(
        "UPDATE daily_points_log
         SET translation_count = translation_count + 1,
             raw_points = raw_points + 5
         WHERE date = ?1",
        params![date],
    );
    5
}

pub fn award_checkin_points(conn: &Connection, date: &str) -> i64 {
    ensure_daily_row(conn, date);
    let claimed: i64 = conn
        .query_row(
            "SELECT checkin_claimed FROM daily_points_log WHERE date = ?1",
            params![date],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if claimed != 0 {
        return 0;
    }
    let _ = conn.execute(
        "UPDATE daily_points_log
         SET checkin_claimed = 1,
             raw_points = raw_points + 20
         WHERE date = ?1",
        params![date],
    );
    let mut added = 20;

    // Check 7/7 days in current ISO week
    if let Ok(d) = NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        let iso = d.iso_week();
        let week_key = format!("{}-W{:02}", iso.year(), iso.week());
        let already_bonus: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM weekly_bonus_log WHERE week_key = ?1",
                params![week_key],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if already_bonus == 0 {
            let offset = d.weekday().num_days_from_monday() as i64;
            let mon = d - Duration::days(offset);
            let sun = mon + Duration::days(6);
            let checked_days: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM daily_points_log
                     WHERE date >= ?1 AND date <= ?2 AND checkin_claimed = 1",
                    params![mon.format("%Y-%m-%d").to_string(), sun.format("%Y-%m-%d").to_string()],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            if checked_days >= 7 {
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO weekly_bonus_log (week_key) VALUES (?1)",
                    params![week_key],
                );
                let _ = conn.execute(
                    "UPDATE daily_points_log SET raw_points = raw_points + 100 WHERE date = ?1",
                    params![date],
                );
                added += 100;
            }
        }
    }

    added
}

#[allow(clippy::too_many_arguments)]
pub fn award_exam_points(
    conn: &Connection,
    date: &str,
    hsk_level: &str,
    test_number: i32,
    duration_sec: i32,
    unanswered_count: i32,
    total_questions: i32,
    passed: bool,
    score_percent: f64,
    verified_level: &str,
) -> i64 {
    if !passed || duration_sec < 60 || total_questions <= 0 {
        return 0;
    }
    // Chống bỏ trống > 20% số câu
    if unanswered_count * 5 > total_questions {
        return 0;
    }

    ensure_daily_row(conn, date);
    let scored_today: i64 = conn
        .query_row(
            "SELECT exam_scored_count FROM daily_points_log WHERE date = ?1",
            params![date],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if scored_today >= 2 {
        return 0;
    }

    let existing: Option<(i64, f64)> = conn
        .query_row(
            "SELECT first_pass_scored, best_score FROM exam_first_pass_log
             WHERE hsk_level = ?1 AND test_number = ?2",
            params![hsk_level, test_number],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok();

    match existing {
        None | Some((0, _)) => {
            let pts = match test_number {
                1 => 100,
                2 => 150,
                3 => 250,
                _ => 100,
            };
            let _ = conn.execute(
                "INSERT INTO exam_first_pass_log (hsk_level, test_number, first_pass_scored, best_score)
                 VALUES (?1, ?2, 1, ?3)
                 ON CONFLICT(hsk_level, test_number) DO UPDATE SET
                   first_pass_scored = 1,
                   best_score = MAX(best_score, excluded.best_score)",
                params![hsk_level, test_number, score_percent],
            );
            let _ = conn.execute(
                "UPDATE daily_points_log
                 SET exam_scored_count = exam_scored_count + 1,
                     raw_points = raw_points + ?2
                 WHERE date = ?1",
                params![date, pts],
            );
            pts
        }
        Some((_, prev_best)) => {
            // Không cộng khi cày lại cấp thấp hơn verified_level
            if level_rank(hsk_level) < level_rank(verified_level) {
                return 0;
            }
            if score_percent > prev_best {
                let _ = conn.execute(
                    "UPDATE exam_first_pass_log SET best_score = ?3
                     WHERE hsk_level = ?1 AND test_number = ?2",
                    params![hsk_level, test_number, score_percent],
                );
                let _ = conn.execute(
                    "UPDATE daily_points_log
                     SET exam_scored_count = exam_scored_count + 1,
                         raw_points = raw_points + 20
                     WHERE date = ?1",
                    params![date],
                );
                20
            } else {
                0
            }
        }
    }
}

pub fn compute_weekly_score(
    conn: &Connection,
    mon_str: &str,
    sun_str: &str,
) -> (i64, String) {
    let raw_sum: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(raw_points), 0) FROM daily_points_log
             WHERE date >= ?1 AND date <= ?2",
            params![mon_str, sun_str],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let highest_lvl = get_highest_hsk_level(conn);
    let mult = level_multiplier(&highest_lvl);
    let weighted = ((raw_sum as f64) * mult).round() as i64;
    (weighted, highest_lvl)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_split_db;

    fn setup_mem_user_db(tag: &str) -> Connection {
        let tmp_u = std::env::temp_dir().join(format!("panda_points_user_{tag}.db"));
        let tmp_c = std::env::temp_dir().join(format!("panda_points_content_{tag}.db"));
        let _ = std::fs::remove_file(&tmp_u);
        let _ = std::fs::remove_file(&tmp_c);
        init_split_db(&tmp_u, &tmp_c, None, None).expect("init_split_db")
    }

    #[test]
    fn test_exam_scoring_anti_cheese_and_records() {
        let conn = setup_mem_user_db("exam");
        let d = "2026-12-25";

        // 1) Failed exam -> 0 points
        assert_eq!(award_exam_points(&conn, d, "1", 1, 120, 0, 20, false, 65.0, "1"), 0);
        // 2) Submitted < 60s -> 0 points
        assert_eq!(award_exam_points(&conn, d, "1", 1, 45, 0, 20, true, 90.0, "1"), 0);
        // 3) > 20% unanswered (5/20 = 25%) -> 0 points
        assert_eq!(award_exam_points(&conn, d, "1", 1, 120, 5, 20, true, 80.0, "1"), 0);

        // 4) First pass Test 1 -> +100 raw points
        assert_eq!(award_exam_points(&conn, d, "1", 1, 120, 0, 20, true, 85.0, "1"), 100);
        // 5) Retry Test 1 with same score -> 0 points
        assert_eq!(award_exam_points(&conn, d, "1", 1, 120, 0, 20, true, 85.0, "1"), 0);
        // 6) Retry Test 1 beating record -> +20 raw points
        assert_eq!(award_exam_points(&conn, d, "1", 1, 120, 0, 20, true, 95.0, "1"), 20);
        // 7) Daily exam cap = 2 scored exams/day -> 3rd scored exam today gives 0
        assert_eq!(award_exam_points(&conn, d, "1", 2, 120, 0, 20, true, 90.0, "1"), 0);

        // Verify weekly score with HSK 1 multiplier (x1.0)
        let (score, lvl) = compute_weekly_score(&conn, "2026-12-21", "2026-12-27");
        assert_eq!(lvl, "1");
        assert_eq!(score, 120);
    }

    #[test]
    fn test_daily_lesson_cap_and_level_multiplier() {
        let conn = setup_mem_user_db("lesson_cap");
        let d = "2026-12-25";

        // Study 10 lessons in 1 day -> only first 4 award +50 each (max +200)
        let mut total = 0;
        for _ in 0..10 {
            total += award_lesson_points(&conn, d);
        }
        assert_eq!(total, 200);

        // Unlock HSK 3 -> multiplier becomes x1.1 -> 200 * 1.1 = 220
        conn.execute(
            "UPDATE level_progress SET is_unlocked = 1 WHERE hsk_level = '3'",
            [],
        )
        .unwrap();
        let (weighted, lvl) = compute_weekly_score(&conn, "2026-12-21", "2026-12-27");
        assert_eq!(lvl, "3");
        assert_eq!(weighted, 220);
    }

    #[test]
    fn test_srs_minigame_translation_and_7day_bonus() {
        let conn = setup_mem_user_db("srs_bonus");
        let d = "2026-12-21";

        // Same word twice same day -> only +2 once
        assert_eq!(award_srs_word_point(&conn, d, 101), 2);
        assert_eq!(award_srs_word_point(&conn, d, 101), 0);

        // Minigame max 2/day = +30
        assert_eq!(award_minigame_points(&conn, d), 15);
        assert_eq!(award_minigame_points(&conn, d), 15);
        assert_eq!(award_minigame_points(&conn, d), 0);

        // Translation max 10/day = +50
        let mut tr = 0;
        for _ in 0..12 {
            tr += award_translation_points(&conn, d, true);
        }
        assert_eq!(tr, 50);

        // Check-in 7/7 days of week 2026-12-21..2026-12-27 -> +20*7 + 100 = 240
        let mut ck = 0;
        for offset in 0..7 {
            let day = format!("2026-12-{}", 21 + offset);
            ck += award_checkin_points(&conn, &day);
        }
        assert_eq!(ck, 240);
    }
}
