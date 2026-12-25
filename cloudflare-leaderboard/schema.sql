CREATE TABLE IF NOT EXISTS weekly_scores (
  week_key TEXT NOT NULL,
  group_code TEXT NOT NULL DEFAULT 'global',
  user_id TEXT NOT NULL,
  member_name TEXT NOT NULL,
  words_reviewed INTEGER NOT NULL DEFAULT 0,
  lessons_completed INTEGER NOT NULL DEFAULT 0,
  typing_accuracy REAL NOT NULL DEFAULT 0,
  streak_days INTEGER NOT NULL DEFAULT 0,
  score INTEGER NOT NULL DEFAULT 0,
  hsk_level TEXT NOT NULL DEFAULT '1',
  updated_at TEXT NOT NULL,
  PRIMARY KEY (week_key, group_code, user_id)
);

CREATE INDEX IF NOT EXISTS idx_weekly_rank
  ON weekly_scores(week_key, group_code, score DESC, words_reviewed DESC);
