export type NavTab =
  | 'overview'
  | 'learn_type'
  | 'translation'
  | 'pinyin'
  | 'dictionary'
  | 'exam'
  | 'weak_words'
  | 'hsk79';

export type TranslationDirection = 'zh_to_vi' | 'vi_to_zh';

export type SrsRating = 'again' | 'hard' | 'good' | 'easy';

export type TypingMode = 'look_type' | 'ime_combat' | 'sprint' | 'dictation';

export interface WordWithSrs {
  id: number;
  hsk_level: string;
  hanzi: string;
  pinyin: string;
  pinyin_plain: string;
  pinyin_tone_num: string;
  han_viet: string;
  part_of_speech: string;
  meaning_vi: string;
  measure_word: string;
  usage_note: string;
  example_zh: string;
  example_pinyin: string;
  example_vi: string;
  audio_word: string;
  audio_example: string;
  status: 'new' | 'learning' | 'review' | 'mastered' | string;
  reps: number;
  lapses: number;
  read_due: string | null;
  is_review_from_lower_level?: boolean;
  accepted_answers?: string[];
}

export interface MeasureWord {
  id: number;
  mw: string;
  pinyin: string;
  stage: 'Sơ cấp' | 'Trung cấp' | 'Cao cấp' | string;
  usage_note: string;
  example_zh: string;
  example_vi: string;
}

export interface LevelRoadmap {
  level: string;
  label: string;
  cumulative_words: number;
  recognition_chars: number;
  handwriting_chars: number;
  loaded_words: number;
  mastered_words: number;
}

export interface StudyStats {
  date: string;
  reviewed_count: number;
  typing_attempts: number;
  typing_correct: number;
  streak: number;
}

export interface RoadmapSummary {
  total_words: number;
  mastered_words: number;
  due_today: number;
  reviewed_today: number;
  typing_accuracy: number;
  typing_attempts: number;
  typing_correct: number;
  streak: number;
  levels: LevelRoadmap[];
}

export interface ImportResult {
  imported: number;
  skipped: number;
}

export interface AudioPayload {
  mime: string;
  bytes: number[];
}

export interface AudioLevelStat {
  level: string;
  file_count: number;
  total_bytes: number;
}

export interface AudioCacheInfo {
  cache_dir: string;
  total_bytes: number;
  file_count: number;
  levels: AudioLevelStat[];
}

export interface AudioImportResult {
  copied_files: number;
  total_bytes: number;
  level: string;
}

export interface LevelProgressState {
  hsk_level: string;
  is_unlocked: boolean;
  test1_best_score: number;
  test1_passed: boolean;
  test2_best_score: number;
  test2_passed: boolean;
  test3_best_score: number;
  test3_passed: boolean;
  unlocked_at: string | null;
  exam_question_count: number;
  total_words_in_level?: number;
  studied_words_in_level?: number;
  studied_percent?: number;
  test3_vocab_threshold?: number;
  test3_unlocked_by_vocab?: boolean;
  sprint_best?: number;
  sprint_passed?: boolean;
  test3_sprint_threshold?: number;
  dictation_passed?: boolean;
  measure_quiz_passed?: boolean;
  picture_quiz_passed?: boolean;
  test3_ready_notified?: boolean;
}

export interface ExamPassage {
  id: number;
  title: string;
  content_zh: string;
  content_pinyin: string;
  content_vi: string;
}

export interface ExamWordBank {
  id: number;
  words: string[];
  words_pinyin: string[];
}

export interface ExamQuestion {
  id: number;
  hsk_level: string;
  test_number: number;
  part_code:
    | 'reading_tf'
    | 'grammar_error'
    | 'fill_blank'
    | 'sentence_order'
    | 'picture_sentence'
    | 'open_qa'
    | string;
  order_index: number;
  passage_id: number | null;
  word_bank_id: number | null;
  image_path: string | null;
  prompt_zh: string;
  prompt_pinyin: string;
  prompt_vi: string;
  options: string[];
  options_pinyin: string[];
  required_keywords: string[];
  sample_answer_zh: string;
  explanation_vi: string;
  translation_vi?: string;
  error_highlight?: string;
  corrected_zh?: string;
  corrected_pinyin?: string;
  grammar_tip?: string;
}

export interface ExamTestPayload {
  hsk_level: string;
  test_number: number;
  passages: ExamPassage[];
  word_bank: ExamWordBank | null;
  questions: ExamQuestion[];
}

export interface ExamAnswerInput {
  question_id: number;
  answer: string;
}

export interface ExamQuestionResult {
  question_id: number;
  order_index: number;
  user_answer: string;
  correct_answer: string;
  sample_answer_zh: string;
  explanation_vi: string;
  translation_vi?: string;
  error_highlight?: string;
  corrected_zh?: string;
  corrected_pinyin?: string;
  grammar_tip?: string;
  is_correct: boolean;
  feedback: string;
}

export interface ExamSubmitResponse {
  score_percent: number;
  correct_count: number;
  total_questions: number;
  passed: boolean;
  unlocked_next_level: string | null;
  results: ExamQuestionResult[];
  progress: LevelProgressState[];
}

export interface ExamImportResult {
  hsk_level: string;
  imported_questions: number;
}

export interface CharacterFamilyResponse {
  character: string;
  root_word: WordWithSrs | null;
  related_words: WordWithSrs[];
}

export interface TranslationItem {
  id: number;
  word_id: number | null;
  hsk_level: string;
  target_keyword: string;
  sentence_zh: string;
  sentence_pinyin: string;
  sentence_vi: string;
  grammar_point: string;
  audio_example: string;
  is_review_from_lower_level?: boolean;
}

export interface AdaptiveBatchPayload {
  active_level: string;
  mode: string;
  words: WordWithSrs[];
  translations: TranslationItem[];
}

export interface TestQuestion {
  id: number;
  kind: 'meaning_mc' | 'audio_mc' | 'pinyin_mc' | 'cloze_mc' | 'usage_mc' | 'ime_type' | string;
  prompt: string;
  prompt_sub: string;
  hanzi: string;
  pinyin: string;
  pinyin_tone_num: string;
  audio_word: string;
  options: string[];
  correct_answer: string;
  explanation: string;
}

export interface SubmitTestResponse {
  score_percent: number;
  passed: boolean;
  unlocked_next_level: string | null;
  progress: LevelProgressState[];
}

export interface WeakWord {
  id: number;
  hsk_level: string;
  hanzi: string;
  pinyin: string;
  pinyin_plain: string;
  pinyin_tone_num: string;
  han_viet: string;
  part_of_speech: string;
  meaning_vi: string;
  measure_word: string;
  usage_note: string;
  example_zh: string;
  example_pinyin: string;
  example_vi: string;
  audio_word: string;
  audio_example: string;
  error_count: number;
  last_error_at: string | null;
  last_error_source: 'flashcard' | 'typing' | 'sprint' | 'translation' | 'exam' | string | null;
}

export interface SprintBestRecord {
  hsk_level: string;
  best_score: number;
  best_wpm: number;
  best_combo: number;
  total_runs: number;
}

export interface SprintSaveResponse {
  record_id: number;
  wpm: number;
  is_new_best: boolean;
  best: SprintBestRecord;
  stage_passed: boolean;
  level_sprint_passed: boolean;
  leaves_earned: number;
}

export interface ConfusableItem {
  hanzi: string;
  pinyin: string;
  han_viet: string;
  meaning_vi: string;
  usage_tip: string;
  example_zh: string;
  example_vi: string;
}

export interface ConfusableQuickQuiz {
  question_zh: string;
  question_vi: string;
  options: string[];
  correct_answer: string;
  explanation_vi: string;
}

export interface ConfusablePair {
  id: number;
  hsk_level: string;
  pair_type: 'homophone' | 'han_viet_trap' | 'near_synonym' | string;
  title: string;
  items: ConfusableItem[];
  quick_quiz: ConfusableQuickQuiz[];
}

export interface PandaProfile {
  bamboo_leaves: number;
  total_earned: number;
  active_theme: string;
  unlocked_themes: string[];
  streak_freezes: number;
}

export interface LessonSummary {
  lesson_number: number;
  title: string;
  is_stage_review: boolean;
  stage_index: number | null;
  stage_start_lesson: number | null;
  stage_end_lesson: number | null;
  stage_sprint_target: number | null;
  stage_sprint_best: number | null;
  stage_sprint_passed: boolean;
  is_locked: boolean;
  new_words_count: number;
  mastered_count: number;
  weak_count: number;
  is_completed: boolean;
}

export interface SprintGoal {
  mode: 'free' | 'stage' | 'test3';
  level: string;
  stageIndex?: number;
  title: string;
  targetCorrect: number;
}

export interface UserProfile {
  display_name: string;
  birth_date: string;
  self_reported_level: string;
  verified_level: string;
  terms_accepted: boolean;
  terms_accepted_at: string | null;
  onboarding_completed: boolean;
  tour_completed: boolean;
  is_vip_oanh: boolean;
  vip_gift_claimed: boolean;
  birthday_shown_year: number;
  shown_unlock_levels?: string[];
}

export interface PlacementSubmitResponse {
  score_percent: number;
  passed: boolean;
  target_level: string;
  assigned_level: string;
  message: string;
  progress: LevelProgressState[];
  profile: UserProfile;
}

export interface ReminderSettings {
  reminder_enabled: boolean;
  reminder_time: string;
  reminder_interval_min: number;
  reminder_last_date: string;
  reminder_count_today: number;
  reminder_last_sent_at: string | null;
  lessons_completed_today: number;
}

export interface ReminderTriggerResult {
  should_notify: boolean;
  level: number;
  title: string;
  body: string;
  settings: ReminderSettings;
}

export interface HeatmapDay {
  date: string;
  reviewed_count: number;
  lessons_completed: number;
  is_frozen: boolean;
}

export interface StudyHeatmapResponse {
  days: HeatmapDay[];
  current_streak: number;
  longest_streak: number;
  streak_freezes: number;
  freeze_used_notice: boolean;
}

export interface DialogueLine {
  speaker: string;
  zh: string;
  pinyin: string;
  vi: string;
  tokens: string[];
}

export interface DialogueItem {
  id: number;
  hsk_level: string;
  title_zh: string;
  title_vi: string;
  topic: string;
  lines: DialogueLine[];
}

export interface QuickReviewSession {
  words: WordWithSrs[];
  translation: TranslationItem;
}

export interface QuickReviewCompleteResponse {
  bamboo_leaves: number;
  reviewed_today: number;
  streak: number;
}

export interface MeasureQuizQuestion {
  word_id: number;
  number_word: string;
  number_pinyin: string;
  noun_hanzi: string;
  noun_pinyin: string;
  noun_vi: string;
  accepted_answers: string[];
  options: string[];
  hsk_level: string;
}

export type StudyModeKey =
  | 'main_lesson'
  | 'dictation'
  | 'sprint'
  | 'measure_quiz'
  | 'picture_quiz';

export interface DailyQuestState {
  date: string;
  quest_modes: StudyModeKey[];
  completed_modes: StudyModeKey[];
  reward_claimed: boolean;
}

export interface MarkModeCompletedResponse {
  quest: DailyQuestState;
  reward_just_claimed: boolean;
  bamboo_leaves: number;
}

export interface WeeklyLeaderboardEntry {
  id: number;
  week_key: string;
  member_name: string;
  is_self: boolean;
  words_reviewed: number;
  lessons_completed: number;
  typing_accuracy: number;
  streak_days: number;
  score: number;
  updated_at: string;
  hsk_level?: string;
}

export interface WeeklyLeaderboardResponse {
  week_key: string;
  current_week_key: string;
  entries: WeeklyLeaderboardEntry[];
  prev_self_score: number;
  prev_self_words: number;
  prev_self_lessons: number;
}

export interface WeeklyPopupCheck {
  should_show: boolean;
  current_week_key: string;
  target_week_key: string;
}

export interface RecentExamAttempt {
  id: number;
  hsk_level: string;
  test_number: number;
  score_percent: number;
  correct_count: number;
  total_questions: number;
  duration_sec?: number;
  passed: boolean;
  created_at: string;
  has_detail?: boolean;
}

export interface ExamAttemptQuestionSnapshot {
  question_id: number;
  order_index: number;
  part_code: string;
  prompt_zh: string;
  prompt_pinyin: string;
  prompt_vi: string;
  user_answer: string;
  correct_answer: string;
  sample_answer_zh: string;
  is_correct: boolean;
  feedback: string;
  explanation_vi: string;
  translation_vi?: string;
  error_highlight?: string;
  corrected_zh?: string;
  corrected_pinyin?: string;
  grammar_tip?: string;
}

export interface ExamAttemptDetail {
  attempt: RecentExamAttempt;
  items: ExamAttemptQuestionSnapshot[];
}

export interface TtsScriptTurn {
  speaker: string;
  text_zh: string;
  pause_ms: number;
}

export interface ExamRubric {
  min_chars: number;
  max_chars: number;
  criteria: string[];
}

export interface Hsk30MockQuestion {
  id: number;
  hsk_level: string;
  part_code: string;
  order_index: number;
  skill: 'listening' | 'speaking' | 'reading' | 'writing' | string;
  difficulty: 'easy' | 'medium' | 'hard' | string;
  topic_tag: string;
  prompt_zh: string;
  prompt_pinyin: string;
  prompt_vi: string;
  tts_script: TtsScriptTurn[];
  options: string[];
  options_pinyin: string[];
  required_keywords: string[];
  sample_answer_zh: string;
  explanation_vi: string;
  rubric: ExamRubric;
}

export interface Hsk30MockExamPayload {
  hsk_level: string;
  passages: ExamPassage[];
  questions: Hsk30MockQuestion[];
}

export interface LeaderboardSyncPayload {
  api_url: string;
  group_code: string;
  user_id: string;
  week_key: string;
  current_week_key: string;
  member_name: string;
  words_reviewed: number;
  lessons_completed: number;
  typing_accuracy: number;
  streak_days: number;
  score: number;
  hsk_level?: string;
}

export interface VocabHubCounts {
  words_count: number;
  measure_words_count: number;
  confusable_pairs_count: number;
}
