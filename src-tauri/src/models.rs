use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordWithSrs {
    pub id: i64,
    pub hsk_level: String,
    pub hanzi: String,
    pub pinyin: String,
    pub pinyin_plain: String,
    pub pinyin_tone_num: String,
    pub han_viet: String,
    pub part_of_speech: String,
    pub meaning_vi: String,
    pub measure_word: String,
    pub usage_note: String,
    pub example_zh: String,
    pub example_pinyin: String,
    pub example_vi: String,
    pub audio_word: String,
    pub audio_example: String,
    pub status: String,
    pub reps: i64,
    pub lapses: i64,
    pub read_due: Option<String>,
    #[serde(default)]
    pub accepted_answers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeasureWord {
    pub id: i64,
    pub mw: String,
    pub pinyin: String,
    pub stage: String,
    pub usage_note: String,
    pub example_zh: String,
    pub example_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelRoadmap {
    pub level: String,
    pub label: String,
    pub cumulative_words: i64,
    pub recognition_chars: i64,
    pub handwriting_chars: i64,
    pub loaded_words: i64,
    pub mastered_words: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudyStats {
    pub date: String,
    pub reviewed_count: i64,
    pub typing_attempts: i64,
    pub typing_correct: i64,
    pub streak: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoadmapSummary {
    pub total_words: i64,
    pub mastered_words: i64,
    pub due_today: i64,
    pub reviewed_today: i64,
    pub typing_accuracy: f64,
    pub typing_attempts: i64,
    pub typing_correct: i64,
    pub streak: i64,
    pub levels: Vec<LevelRoadmap>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub imported: usize,
    pub skipped: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioPayload {
    pub mime: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioLevelStat {
    pub level: String,
    pub file_count: usize,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioCacheInfo {
    pub cache_dir: String,
    pub total_bytes: u64,
    pub file_count: usize,
    pub levels: Vec<AudioLevelStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioImportResult {
    pub copied_files: usize,
    pub total_bytes: u64,
    pub level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelProgressState {
    pub hsk_level: String,
    pub is_unlocked: bool,
    pub test1_best_score: f64,
    pub test1_passed: bool,
    pub test2_best_score: f64,
    pub test2_passed: bool,
    pub test3_best_score: f64,
    pub test3_passed: bool,
    pub unlocked_at: Option<String>,
    pub exam_question_count: i64,
    pub total_words_in_level: i64,
    pub studied_words_in_level: i64,
    pub studied_percent: f64,
    pub test3_vocab_threshold: i64,
    pub test3_unlocked_by_vocab: bool,
    pub sprint_best: i64,
    pub sprint_passed: bool,
    pub test3_sprint_threshold: i64,
    pub dictation_passed: bool,
    pub measure_quiz_passed: bool,
    pub picture_quiz_passed: bool,
    pub test3_ready_notified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamPassage {
    pub id: i64,
    pub title: String,
    pub content_zh: String,
    pub content_pinyin: String,
    pub content_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamWordBank {
    pub id: i64,
    pub words: Vec<String>,
    pub words_pinyin: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamQuestion {
    pub id: i64,
    pub hsk_level: String,
    pub test_number: i32,
    pub part_code: String,
    pub order_index: i32,
    pub passage_id: Option<i64>,
    pub word_bank_id: Option<i64>,
    pub image_path: Option<String>,
    pub prompt_zh: String,
    pub prompt_pinyin: String,
    pub prompt_vi: String,
    pub options: Vec<String>,
    pub options_pinyin: Vec<String>,
    pub required_keywords: Vec<String>,
    pub sample_answer_zh: String,
    pub explanation_vi: String,
    #[serde(default)]
    pub translation_vi: String,
    #[serde(default)]
    pub error_highlight: String,
    #[serde(default)]
    pub corrected_zh: String,
    #[serde(default)]
    pub corrected_pinyin: String,
    #[serde(default)]
    pub grammar_tip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamTestPayload {
    pub hsk_level: String,
    pub test_number: i32,
    pub passages: Vec<ExamPassage>,
    pub word_bank: Option<ExamWordBank>,
    pub questions: Vec<ExamQuestion>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExamAnswerInput {
    pub question_id: i64,
    pub answer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamQuestionResult {
    pub question_id: i64,
    pub order_index: i32,
    pub user_answer: String,
    pub correct_answer: String,
    pub sample_answer_zh: String,
    pub explanation_vi: String,
    #[serde(default)]
    pub translation_vi: String,
    #[serde(default)]
    pub error_highlight: String,
    #[serde(default)]
    pub corrected_zh: String,
    #[serde(default)]
    pub corrected_pinyin: String,
    #[serde(default)]
    pub grammar_tip: String,
    pub is_correct: bool,
    pub feedback: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamSubmitResponse {
    pub score_percent: f64,
    pub correct_count: i32,
    pub total_questions: i32,
    pub passed: bool,
    pub unlocked_next_level: Option<String>,
    pub results: Vec<ExamQuestionResult>,
    pub progress: Vec<LevelProgressState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamImportResult {
    pub hsk_level: String,
    pub imported_questions: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterFamilyResponse {
    pub character: String,
    pub root_word: Option<WordWithSrs>,
    pub related_words: Vec<WordWithSrs>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationItem {
    pub id: i64,
    pub word_id: Option<i64>,
    pub hsk_level: String,
    pub target_keyword: String,
    pub sentence_zh: String,
    pub sentence_pinyin: String,
    pub sentence_vi: String,
    pub grammar_point: String,
    pub audio_example: String,
    #[serde(default)]
    pub is_review_from_lower_level: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdaptiveWordItem {
    #[serde(flatten)]
    pub word: WordWithSrs,
    pub is_review_from_lower_level: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdaptiveBatchPayload {
    pub active_level: String,
    pub mode: String,
    pub words: Vec<AdaptiveWordItem>,
    pub translations: Vec<TranslationItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExamPassageInput {
    pub key: String,
    pub title: String,
    pub content_zh: String,
    #[serde(default)]
    pub content_vi: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExamWordBankInput {
    pub key: String,
    pub words: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExamQuestionInput {
    pub test_number: i32,
    pub part_code: String,
    pub order_index: i32,
    #[serde(default)]
    pub passage_key: Option<String>,
    #[serde(default)]
    pub word_bank_key: Option<String>,
    #[serde(default)]
    pub image_path: Option<String>,
    pub prompt_zh: String,
    #[serde(default)]
    pub prompt_vi: String,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub correct_answer: String,
    #[serde(default)]
    pub required_keywords: Vec<String>,
    #[serde(default)]
    pub sample_answer_zh: String,
    #[serde(default)]
    pub explanation_vi: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExamBundleInput {
    pub hsk_level: String,
    #[serde(default)]
    pub passages: Vec<ExamPassageInput>,
    #[serde(default)]
    pub word_banks: Vec<ExamWordBankInput>,
    pub questions: Vec<ExamQuestionInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestQuestion {
    pub id: i64,
    pub kind: String,
    pub prompt: String,
    pub prompt_sub: String,
    pub hanzi: String,
    pub pinyin: String,
    pub pinyin_tone_num: String,
    pub audio_word: String,
    pub options: Vec<String>,
    pub correct_answer: String,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitTestResponse {
    pub score_percent: f64,
    pub passed: bool,
    pub unlocked_next_level: Option<String>,
    pub progress: Vec<LevelProgressState>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ImportWordInput {
    pub hsk_level: String,
    pub hanzi: String,
    pub pinyin: String,
    #[serde(default)]
    pub pinyin_plain: String,
    #[serde(default)]
    pub pinyin_tone_num: String,
    #[serde(default)]
    pub han_viet: String,
    #[serde(default)]
    pub part_of_speech: String,
    pub meaning_vi: String,
    #[serde(default)]
    pub measure_word: String,
    #[serde(default)]
    pub usage_note: String,
    #[serde(default)]
    pub example_zh: String,
    #[serde(default)]
    pub example_pinyin: String,
    #[serde(default)]
    pub example_vi: String,
    #[serde(default)]
    pub audio_word: String,
    #[serde(default)]
    pub audio_example: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeakWord {
    pub id: i64,
    pub hsk_level: String,
    pub hanzi: String,
    pub pinyin: String,
    pub pinyin_plain: String,
    pub pinyin_tone_num: String,
    pub han_viet: String,
    pub part_of_speech: String,
    pub meaning_vi: String,
    pub measure_word: String,
    pub usage_note: String,
    pub example_zh: String,
    pub example_pinyin: String,
    pub example_vi: String,
    pub audio_word: String,
    pub audio_example: String,
    pub error_count: i64,
    pub last_error_at: Option<String>,
    pub last_error_source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SprintBestRecord {
    pub hsk_level: String,
    pub best_score: i64,
    pub best_wpm: i64,
    pub best_combo: i64,
    pub total_runs: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SprintSaveResponse {
    pub record_id: i64,
    pub wpm: i64,
    pub is_new_best: bool,
    pub best: SprintBestRecord,
    pub stage_passed: bool,
    pub level_sprint_passed: bool,
    pub leaves_earned: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfusableItem {
    pub hanzi: String,
    pub pinyin: String,
    pub han_viet: String,
    pub meaning_vi: String,
    pub usage_tip: String,
    pub example_zh: String,
    pub example_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfusableQuickQuiz {
    pub question_zh: String,
    pub question_vi: String,
    pub options: Vec<String>,
    pub correct_answer: String,
    pub explanation_vi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfusablePair {
    pub id: i64,
    pub hsk_level: String,
    pub pair_type: String,
    pub title: String,
    pub items: Vec<ConfusableItem>,
    pub quick_quiz: Vec<ConfusableQuickQuiz>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PandaProfile {
    pub bamboo_leaves: i64,
    pub total_earned: i64,
    pub active_theme: String,
    pub unlocked_themes: Vec<String>,
    pub streak_freezes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonSummary {
    pub lesson_number: i64,
    pub title: String,
    pub is_stage_review: bool,
    pub stage_index: Option<i64>,
    pub stage_start_lesson: Option<i64>,
    pub stage_end_lesson: Option<i64>,
    pub stage_sprint_target: Option<i64>,
    pub stage_sprint_best: Option<i64>,
    pub stage_sprint_passed: bool,
    pub is_locked: bool,
    pub new_words_count: i64,
    pub mastered_count: i64,
    pub weak_count: i64,
    pub is_completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub display_name: String,
    pub birth_date: String,
    pub self_reported_level: String,
    pub verified_level: String,
    pub terms_accepted: bool,
    pub terms_accepted_at: Option<String>,
    pub onboarding_completed: bool,
    pub tour_completed: bool,
    pub is_vip_oanh: bool,
    pub vip_gift_claimed: bool,
    pub birthday_shown_year: i32,
    pub shown_unlock_levels: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReminderSettings {
    pub reminder_enabled: bool,
    pub reminder_time: String,
    pub reminder_interval_min: i64,
    pub reminder_last_date: String,
    pub reminder_count_today: i64,
    pub reminder_last_sent_at: Option<String>,
    pub lessons_completed_today: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReminderTriggerResult {
    pub should_notify: bool,
    pub level: i64,
    pub title: String,
    pub body: String,
    pub settings: ReminderSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeatmapDay {
    pub date: String,
    pub reviewed_count: i64,
    pub lessons_completed: i64,
    pub is_frozen: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudyHeatmapResponse {
    pub days: Vec<HeatmapDay>,
    pub current_streak: i64,
    pub longest_streak: i64,
    pub streak_freezes: i64,
    pub freeze_used_notice: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DialogueLine {
    pub speaker: String,
    pub zh: String,
    pub pinyin: String,
    pub vi: String,
    pub tokens: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DialogueItem {
    pub id: i64,
    pub hsk_level: String,
    pub title_zh: String,
    pub title_vi: String,
    pub topic: String,
    pub lines: Vec<DialogueLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickReviewSession {
    pub words: Vec<WordWithSrs>,
    pub translation: TranslationItem,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickReviewCompleteResponse {
    pub bamboo_leaves: i64,
    pub reviewed_today: i64,
    pub streak: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeasureQuizQuestion {
    pub word_id: i64,
    pub number_word: String,
    pub number_pinyin: String,
    pub noun_hanzi: String,
    pub noun_pinyin: String,
    pub noun_vi: String,
    pub accepted_answers: Vec<String>,
    pub options: Vec<String>,
    pub hsk_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacementSubmitResponse {
    pub score_percent: f64,
    pub passed: bool,
    pub target_level: String,
    pub assigned_level: String,
    pub message: String,
    pub progress: Vec<LevelProgressState>,
    pub profile: UserProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyQuestState {
    pub date: String,
    pub quest_modes: Vec<String>,
    pub completed_modes: Vec<String>,
    pub reward_claimed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkModeCompletedResponse {
    pub quest: DailyQuestState,
    pub reward_just_claimed: bool,
    pub bamboo_leaves: i64,
}

fn default_hsk1() -> String {
    "1".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeeklyLeaderboardEntry {
    pub id: i64,
    pub week_key: String,
    pub member_name: String,
    pub is_self: bool,
    pub words_reviewed: i64,
    pub lessons_completed: i64,
    pub typing_accuracy: f64,
    pub streak_days: i64,
    pub score: i64,
    pub updated_at: String,
    #[serde(default = "default_hsk1")]
    pub hsk_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeeklyLeaderboardResponse {
    pub week_key: String,
    pub current_week_key: String,
    pub entries: Vec<WeeklyLeaderboardEntry>,
    pub prev_self_score: i64,
    pub prev_self_words: i64,
    pub prev_self_lessons: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeeklyPopupCheck {
    pub should_show: bool,
    pub current_week_key: String,
    pub target_week_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentExamAttempt {
    pub id: i64,
    pub hsk_level: String,
    pub test_number: i32,
    pub score_percent: f64,
    pub correct_count: i64,
    pub total_questions: i64,
    #[serde(default)]
    pub duration_sec: i32,
    pub passed: bool,
    pub created_at: String,
    #[serde(default)]
    pub has_detail: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamAttemptQuestionSnapshot {
    pub question_id: i64,
    pub order_index: i32,
    pub part_code: String,
    pub prompt_zh: String,
    pub prompt_pinyin: String,
    pub prompt_vi: String,
    pub user_answer: String,
    pub correct_answer: String,
    pub sample_answer_zh: String,
    pub is_correct: bool,
    pub feedback: String,
    pub explanation_vi: String,
    #[serde(default)]
    pub translation_vi: String,
    #[serde(default)]
    pub error_highlight: String,
    #[serde(default)]
    pub corrected_zh: String,
    #[serde(default)]
    pub corrected_pinyin: String,
    #[serde(default)]
    pub grammar_tip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamAttemptDetail {
    pub attempt: RecentExamAttempt,
    pub items: Vec<ExamAttemptQuestionSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VocabHubCounts {
    pub words_count: i64,
    pub measure_words_count: i64,
    pub confusable_pairs_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TtsScriptTurn {
    #[serde(default)]
    pub speaker: String,
    #[serde(default)]
    pub text_zh: String,
    #[serde(default)]
    pub pause_ms: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExamRubric {
    #[serde(default)]
    pub min_chars: usize,
    #[serde(default)]
    pub max_chars: usize,
    #[serde(default)]
    pub criteria: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hsk30MockQuestion {
    pub id: i64,
    pub hsk_level: String,
    pub part_code: String,
    pub order_index: i32,
    pub skill: String,
    pub difficulty: String,
    pub topic_tag: String,
    pub prompt_zh: String,
    pub prompt_pinyin: String,
    pub prompt_vi: String,
    pub tts_script: Vec<TtsScriptTurn>,
    pub options: Vec<String>,
    pub options_pinyin: Vec<String>,
    pub required_keywords: Vec<String>,
    pub sample_answer_zh: String,
    pub explanation_vi: String,
    pub rubric: ExamRubric,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hsk30MockExamPayload {
    pub hsk_level: String,
    pub passages: Vec<ExamPassage>,
    pub questions: Vec<Hsk30MockQuestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardSyncPayload {
    pub api_url: String,
    pub group_code: String,
    pub user_id: String,
    pub week_key: String,
    pub current_week_key: String,
    pub member_name: String,
    pub words_reviewed: i64,
    pub lessons_completed: i64,
    pub typing_accuracy: f64,
    pub streak_days: i64,
    pub score: i64,
    #[serde(default = "default_hsk1")]
    pub hsk_level: String,
}
