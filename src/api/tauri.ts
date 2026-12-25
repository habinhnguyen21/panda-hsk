import { invoke } from '@tauri-apps/api/core';
import type {
  AdaptiveBatchPayload,
  AudioCacheInfo,
  AudioImportResult,
  AudioPayload,
  CharacterFamilyResponse,
  ConfusablePair,
  DailyQuestState,
  DialogueItem,
  ExamAnswerInput,
  ExamAttemptDetail,
  ExamImportResult,
  ExamSubmitResponse,
  ExamTestPayload,
  Hsk30MockExamPayload,
  ImportResult,
  LeaderboardSyncPayload,
  LessonSummary,
  LevelProgressState,
  MarkModeCompletedResponse,
  MeasureQuizQuestion,
  MeasureWord,
  PandaProfile,
  PlacementSubmitResponse,
  QuickReviewCompleteResponse,
  QuickReviewSession,
  RecentExamAttempt,
  ReminderSettings,
  ReminderTriggerResult,
  RoadmapSummary,
  SprintBestRecord,
  SprintSaveResponse,
  SrsRating,
  StudyHeatmapResponse,
  StudyStats,
  SubmitTestResponse,
  TestQuestion,
  TranslationItem,
  UserProfile,
  VocabHubCounts,
  WeakWord,
  WeeklyLeaderboardEntry,
  WeeklyLeaderboardResponse,
  WeeklyPopupCheck,
  WordWithSrs,
} from '../types';

export async function getRoadmapSummary(): Promise<RoadmapSummary> {
  return invoke<RoadmapSummary>('get_roadmap_summary');
}

export async function getWordsByLevel(level: string): Promise<WordWithSrs[]> {
  return invoke<WordWithSrs[]>('get_words_by_level', { level });
}

export async function searchWordsFts(
  query: string,
  level?: string | null,
  limit = 60,
  offset = 0,
  category?: string | null
): Promise<WordWithSrs[]> {
  return invoke<WordWithSrs[]>('search_words_fts', {
    query,
    level: level && level !== 'all' ? level : null,
    category: category && category !== 'all' ? category : null,
    limit,
    offset,
  });
}

export async function getMeasureWords(
  stage?: string | null,
  query?: string | null
): Promise<MeasureWord[]> {
  return invoke<MeasureWord[]>('get_measure_words', {
    stage: stage && stage !== 'all' ? stage : null,
    query: query && query.trim() ? query.trim() : null,
  });
}

export async function rateWord(
  wordId: number,
  rating: SrsRating
): Promise<StudyStats> {
  return invoke<StudyStats>('rate_word', { wordId, rating });
}

export async function recordTypingResult(
  wordId: number,
  isCorrect: boolean
): Promise<StudyStats> {
  return invoke<StudyStats>('record_typing_result', { wordId, isCorrect });
}

export async function importWordsJson(path: string): Promise<ImportResult> {
  return invoke<ImportResult>('import_words_json', { path });
}

export async function getAudioCacheInfo(): Promise<AudioCacheInfo> {
  return invoke<AudioCacheInfo>('get_audio_cache_info');
}

export async function readCachedAudio(
  relativePath: string
): Promise<AudioPayload | null> {
  return invoke<AudioPayload | null>('read_cached_audio', { relativePath });
}

export async function getOrFetchTts(
  text: string
): Promise<AudioPayload | null> {
  return invoke<AudioPayload | null>('get_or_fetch_tts', { text });
}

export async function importAudioPack(
  sourceDir: string,
  level?: string | null
): Promise<AudioImportResult> {
  return invoke<AudioImportResult>('import_audio_pack', {
    sourceDir,
    level: level && level !== 'all' ? level : null,
  });
}

export async function clearAudioCache(
  level?: string | null
): Promise<AudioCacheInfo> {
  return invoke<AudioCacheInfo>('clear_audio_cache', {
    level: level && level !== 'all' ? level : null,
  });
}

export async function getProgressionState(): Promise<LevelProgressState[]> {
  return invoke<LevelProgressState[]>('get_progression_state');
}

export async function generateLevelTest(
  hskLevel: string,
  testNumber: number
): Promise<TestQuestion[]> {
  return invoke<TestQuestion[]>('generate_level_test', {
    hskLevel,
    testNumber,
  });
}

export async function submitTestResult(
  hskLevel: string,
  testNumber: number,
  correctCount: number,
  totalQuestions: number,
  durationSec: number
): Promise<SubmitTestResponse> {
  return invoke<SubmitTestResponse>('submit_test_result', {
    hskLevel,
    testNumber,
    correctCount,
    totalQuestions,
    durationSec,
  });
}

export async function generateExamTest(
  hskLevel: string,
  testNumber: number,
  seed?: number,
  previousPrompts?: string[]
): Promise<ExamTestPayload> {
  return invoke<ExamTestPayload>('generate_exam_test', {
    hskLevel,
    testNumber,
    seed,
    previousPrompts,
  });
}

export async function getExamTest(
  hskLevel: string,
  testNumber: number
): Promise<ExamTestPayload> {
  return invoke<ExamTestPayload>('get_exam_test', { hskLevel, testNumber });
}

export async function submitExamAttempt(
  hskLevel: string,
  testNumber: number,
  answers: ExamAnswerInput[],
  durationSec: number
): Promise<ExamSubmitResponse> {
  return invoke<ExamSubmitResponse>('submit_exam_attempt', {
    hskLevel,
    testNumber,
    answers,
    durationSec,
  });
}

export async function importExamJson(
  filePath: string
): Promise<ExamImportResult> {
  return invoke<ExamImportResult>('import_exam_json', { filePath });
}

export async function getCharacterFamily(
  character: string,
  excludeWordId?: number | null,
  onlyUnlocked = false,
  limit = 20
): Promise<CharacterFamilyResponse> {
  return invoke<CharacterFamilyResponse>('get_character_family', {
    character,
    excludeWordId: excludeWordId ?? null,
    onlyUnlocked,
    limit,
  });
}

export async function getTranslationBatch(
  hskLevel: string,
  direction: string,
  limit = 15
): Promise<TranslationItem[]> {
  return invoke<TranslationItem[]>('get_translation_batch', {
    hskLevel,
    direction,
    limit,
  });
}

export async function recordTranslationResult(
  wordId: number | null,
  isCorrect: boolean
): Promise<StudyStats> {
  return invoke<StudyStats>('record_translation_result', {
    wordId,
    isCorrect,
  });
}

export async function getActiveLevel(): Promise<string> {
  return invoke<string>('get_active_level');
}

export async function setActiveLevelCmd(level: string): Promise<string> {
  return invoke<string>('set_active_level', { level });
}

export async function getAdaptiveBatch(
  activeLevel: string,
  mode: 'learn' | 'typing' | 'translation' | 'dictation',
  limit = 20
): Promise<AdaptiveBatchPayload> {
  return invoke<AdaptiveBatchPayload>('get_adaptive_batch', {
    activeLevel,
    mode,
    limit,
  });
}

export async function getWeakWords(
  hskLevel?: string | null,
  limit = 20
): Promise<WeakWord[]> {
  return invoke<WeakWord[]>('get_weak_words', {
    hskLevel: hskLevel ?? null,
    limit,
  });
}

export async function getWeakWordsCount(): Promise<number> {
  return invoke<number>('get_weak_words_count');
}

export async function resolveWeakWord(wordId: number): Promise<number> {
  return invoke<number>('resolve_weak_word', { wordId });
}

export async function recordSprintWrong(wordId: number): Promise<void> {
  return invoke<void>('record_sprint_wrong', { wordId });
}

export async function getSprintBest(hskLevel: string): Promise<SprintBestRecord> {
  return invoke<SprintBestRecord>('get_sprint_best', { hskLevel });
}

export async function saveSprintResult(
  hskLevel: string,
  score: number,
  correctCount: number,
  wrongCount: number,
  comboMax: number,
  stageIndex?: number | null
): Promise<SprintSaveResponse> {
  return invoke<SprintSaveResponse>('save_sprint_result', {
    hskLevel,
    stageIndex: stageIndex ?? null,
    score,
    correctCount,
    wrongCount,
    comboMax,
  });
}

export async function getSprintWordsForStage(
  hskLevel: string,
  stageIndex: number
): Promise<WordWithSrs[]> {
  return invoke<WordWithSrs[]>('get_sprint_words_for_stage', {
    hskLevel,
    stageIndex,
  });
}

export async function getUserProfile(): Promise<UserProfile> {
  return invoke<UserProfile>('get_user_profile');
}

export async function saveOnboardingProfile(
  displayName: string,
  birthDate: string,
  selfReportedLevel: string
): Promise<UserProfile> {
  return invoke<UserProfile>('save_onboarding_profile', {
    displayName,
    birthDate,
    selfReportedLevel,
  });
}

export async function acceptTermsAndFinishOnboarding(): Promise<UserProfile> {
  return invoke<UserProfile>('accept_terms_and_finish_onboarding');
}

export async function completeTour(): Promise<UserProfile> {
  return invoke<UserProfile>('complete_tour');
}

export async function generatePlacementTest(
  targetLevel: string
): Promise<TestQuestion[]> {
  return invoke<TestQuestion[]>('generate_placement_test', { targetLevel });
}

export async function submitPlacementResult(
  targetLevel: string,
  correctCount: number,
  totalQuestions: number
): Promise<PlacementSubmitResponse> {
  return invoke<PlacementSubmitResponse>('submit_placement_result', {
    targetLevel,
    correctCount,
    totalQuestions,
  });
}

export async function claimVipGift(): Promise<UserProfile> {
  return invoke<UserProfile>('claim_vip_gift');
}

export async function resetOnboardingForRename(): Promise<UserProfile> {
  return invoke<UserProfile>('reset_onboarding_for_rename');
}

export async function markBirthdayShown(year: number): Promise<UserProfile> {
  return invoke<UserProfile>('mark_birthday_shown', { year });
}

export async function markUnlockCelebrationShown(
  level: string
): Promise<UserProfile> {
  return invoke<UserProfile>('mark_unlock_celebration_shown', { level });
}

export async function getConfusablePairs(
  pairType?: string | null
): Promise<ConfusablePair[]> {
  return invoke<ConfusablePair[]>('get_confusable_pairs', {
    pairType: pairType ?? null,
  });
}

export async function getConfusableForWord(
  hanzi: string
): Promise<ConfusablePair[]> {
  return invoke<ConfusablePair[]>('get_confusable_for_word', { hanzi });
}

export async function getPandaProfile(): Promise<PandaProfile> {
  return invoke<PandaProfile>('get_panda_profile');
}

export async function unlockPandaTheme(
  themeId: string,
  freePreview = false
): Promise<PandaProfile> {
  return invoke<PandaProfile>('unlock_panda_theme', { themeId, freePreview });
}

export async function devAddBambooLeaves(amount: number): Promise<PandaProfile> {
  return invoke<PandaProfile>('dev_add_bamboo_leaves', { amount });
}

export async function devResetBambooLeaves(): Promise<PandaProfile> {
  return invoke<PandaProfile>('dev_reset_bamboo_leaves');
}

export async function applyPandaTheme(
  themeId: string,
  freePreview = false
): Promise<PandaProfile> {
  return invoke<PandaProfile>('apply_panda_theme', { themeId, freePreview });
}

export async function exportUserBackup(destPath: string): Promise<string> {
  return invoke<string>('export_user_backup', { destPath });
}

export async function importUserBackup(srcPath: string): Promise<string> {
  return invoke<string>('import_user_backup', { srcPath });
}

export async function recordDictationResult(
  wordId: number,
  accuracyPercent: number
): Promise<StudyStats> {
  return invoke<StudyStats>('record_dictation_result', {
    wordId,
    accuracyPercent,
  });
}

export async function getLessonsForLevel(
  hskLevel: string
): Promise<LessonSummary[]> {
  return invoke<LessonSummary[]>('get_lessons_for_level', { hskLevel });
}

export async function getLessonBatch(
  hskLevel: string,
  lessonNumber: number,
  isStageReview = false
): Promise<AdaptiveBatchPayload> {
  return invoke<AdaptiveBatchPayload>('get_lesson_batch', {
    hskLevel,
    lessonNumber,
    isStageReview,
  });
}

export async function getDueCountForLevel(hskLevel: string): Promise<number> {
  return invoke<number>('get_due_count_for_level', { hskLevel });
}

export async function getReminderSettings(): Promise<ReminderSettings> {
  return invoke<ReminderSettings>('get_reminder_settings');
}

export async function updateReminderSettings(
  enabled: boolean,
  time: string,
  intervalMin: number
): Promise<ReminderSettings> {
  return invoke<ReminderSettings>('update_reminder_settings', {
    enabled,
    time,
    intervalMin,
  });
}

export async function markLessonCompletedToday(): Promise<ReminderSettings> {
  return invoke<ReminderSettings>('mark_lesson_completed_today');
}

export async function checkAndTriggerReminder(
  forceTest = false
): Promise<ReminderTriggerResult> {
  return invoke<ReminderTriggerResult>('check_and_trigger_reminder', {
    forceTest,
  });
}

export async function getMinimizeToTray(): Promise<boolean> {
  return invoke<boolean>('get_minimize_to_tray');
}

export async function setMinimizeToTray(enabled: boolean): Promise<boolean> {
  return invoke<boolean>('set_minimize_to_tray', { enabled });
}

export async function getStudyHeatmap(
  days = 90
): Promise<StudyHeatmapResponse> {
  return invoke<StudyHeatmapResponse>('get_study_heatmap', { days });
}

export async function getDialoguesByLevel(
  hskLevel: string
): Promise<DialogueItem[]> {
  return invoke<DialogueItem[]>('get_dialogues_by_level', { hskLevel });
}

export async function lookupWordExact(
  hanzi: string
): Promise<WordWithSrs | null> {
  return invoke<WordWithSrs | null>('lookup_word_exact', { hanzi });
}

export async function addWordToWeakList(wordId: number): Promise<void> {
  return invoke<void>('add_word_to_weak_list', { wordId });
}

export async function getQuickReviewSession(
  activeLevel: string
): Promise<QuickReviewSession> {
  return invoke<QuickReviewSession>('get_quick_review_session', { activeLevel });
}

export async function completeQuickReview(): Promise<QuickReviewCompleteResponse> {
  return invoke<QuickReviewCompleteResponse>('complete_quick_review');
}

export async function getMeasureWordQuiz(
  activeLevel: string,
  limit = 10
): Promise<MeasureQuizQuestion[]> {
  return invoke<MeasureQuizQuestion[]>('get_measure_word_quiz', {
    activeLevel,
    limit,
  });
}

export async function recordMeasureQuizResult(
  wordId: number,
  isCorrect: boolean,
  combo: number
): Promise<number> {
  return invoke<number>('record_measure_quiz_result', {
    wordId,
    isCorrect,
    combo,
  });
}

export async function getPictureQuizWords(
  activeLevel = '1',
  category = 'all',
  limit = 10
): Promise<WordWithSrs[]> {
  return invoke<WordWithSrs[]>('get_picture_quiz_words', {
    activeLevel,
    category,
    limit,
  });
}

export async function recordPictureQuizResult(
  wordId: number,
  isCorrect: boolean,
  combo: number
): Promise<number> {
  return invoke<number>('record_picture_quiz_result', {
    wordId,
    isCorrect,
    combo,
  });
}

export async function shouldShowDailyCheckin(): Promise<boolean> {
  return invoke<boolean>('should_show_daily_checkin');
}

export async function markDailyCheckinShown(): Promise<void> {
  return invoke<void>('mark_daily_checkin_shown');
}

export async function getDailyQuests(): Promise<DailyQuestState> {
  return invoke<DailyQuestState>('get_daily_quests');
}

export async function markModeCompleted(
  mode: string,
  hskLevel: string,
  passedThreshold: boolean
): Promise<MarkModeCompletedResponse> {
  return invoke<MarkModeCompletedResponse>('mark_mode_completed', {
    mode,
    hskLevel,
    passedThreshold,
  });
}

export async function getWeeklyLeaderboard(
  weekKey?: string
): Promise<WeeklyLeaderboardResponse> {
  return invoke<WeeklyLeaderboardResponse>('get_weekly_leaderboard', {
    weekKey: weekKey ?? null,
  });
}

export async function exportMyWeeklyCode(weekKey?: string): Promise<string> {
  return invoke<string>('export_my_weekly_code', {
    weekKey: weekKey ?? null,
  });
}

export async function importFriendWeeklyCode(
  code: string
): Promise<WeeklyLeaderboardEntry> {
  return invoke<WeeklyLeaderboardEntry>('import_friend_weekly_code', { code });
}

export async function deleteLeaderboardMember(id: number): Promise<void> {
  return invoke<void>('delete_leaderboard_member', { id });
}

export async function checkWeeklyLeaderboardPopup(): Promise<WeeklyPopupCheck> {
  return invoke<WeeklyPopupCheck>('check_weekly_leaderboard_popup');
}

export async function markWeeklyLeaderboardShown(): Promise<void> {
  return invoke<void>('mark_weekly_leaderboard_shown');
}

export async function getRecentExamAttempts(
  hskLevel?: string,
  limit = 3
): Promise<RecentExamAttempt[]> {
  return invoke<RecentExamAttempt[]>('get_recent_exam_attempts', {
    hskLevel: hskLevel ?? null,
    limit,
  });
}

export async function getExamHistory(limit = 20): Promise<RecentExamAttempt[]> {
  return invoke<RecentExamAttempt[]>('get_exam_history', { limit });
}

export async function getExamAttemptDetail(
  attemptId: number
): Promise<ExamAttemptDetail> {
  return invoke<ExamAttemptDetail>('get_exam_attempt_detail', { attemptId });
}

export async function getHsk30MockExam(
  hskLevel: string
): Promise<Hsk30MockExamPayload> {
  return invoke<Hsk30MockExamPayload>('get_hsk30_mock_exam', { hskLevel });
}

export async function submitHsk30MockExam(
  hskLevel: string,
  answers: ExamAnswerInput[],
  durationSec: number
): Promise<ExamSubmitResponse> {
  return invoke<ExamSubmitResponse>('submit_hsk30_mock_exam', {
    hskLevel,
    answers,
    durationSec,
  });
}

export async function markTest3ReadyNotified(hskLevel: string): Promise<void> {
  return invoke<void>('mark_test3_ready_notified', { hskLevel });
}

export async function getLeaderboardSyncPayload(
  weekKey?: string
): Promise<LeaderboardSyncPayload> {
  return invoke<LeaderboardSyncPayload>('get_leaderboard_sync_payload', {
    weekKey: weekKey ?? null,
  });
}

export async function setLeaderboardCloudConfig(
  apiUrl: string,
  groupCode: string
): Promise<void> {
  return invoke<void>('set_leaderboard_cloud_config', { apiUrl, groupCode });
}

export async function getVocabHubCounts(): Promise<VocabHubCounts> {
  return invoke<VocabHubCounts>('get_vocab_hub_counts');
}
