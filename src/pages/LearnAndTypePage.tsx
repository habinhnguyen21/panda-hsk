import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  AlertCircle,
  ArrowLeft,
  BookOpen,
  Flame,
  Play,
  RotateCcw,
  SkipForward,
  Sparkles,
  Timer,
  Trophy,
  Volume2,
} from 'lucide-react';
import {
  getAdaptiveBatch,
  getSprintBest,
  getSprintWordsForStage,
  recordSprintWrong,
  saveSprintResult,
} from '../api/tauri';
import { DictationView } from '../components/DictationView';
import { LessonTrackModal } from '../components/LessonTrackModal';
import { MeasureQuizView } from '../components/MeasureQuizView';
import { MicroBatchMain } from '../components/MicroBatchMain';
import { PictureQuizView } from '../components/PictureQuizView';
import { TonePinyin } from '../components/TonePinyin';
import type {
  DailyQuestState,
  LessonSummary,
  SprintBestRecord,
  SprintGoal,
  SprintSaveResponse,
  SrsRating,
  StudyModeKey,
  WordWithSrs,
} from '../types';
import { playWordAudio } from '../utils/tts';

interface LearnAndTypePageProps {
  words: WordWithSrs[];
  lessons: LessonSummary[];
  activeLessonNumber: number;
  activeStageReview: boolean;
  onSelectLesson: (lessonNumber: number, isStageReview: boolean) => void;
  currentIndex: number;
  onChangeIndex: (idx: number) => void;
  selectedLevel: string;
  streak: number;
  onRateWord: (wordId: number, rating: SrsRating) => Promise<void>;
  onRecordTyping: (wordId: number, isCorrect: boolean) => Promise<void>;
  onSelectCharacter: (ch: string, wordId: number) => void;
  onOpenWeakWords: () => void;
  onWeakWordsChanged: () => void;
  onStatsUpdated: () => void;
  sprintGoal?: SprintGoal | null;
  requestedSubTab?: {
    tab: SubTab;
    seq: number;
    returnTo?: 'overview' | 'exam';
  } | null;
  onClearSprintGoal?: () => void;
  dailyQuests?: DailyQuestState | null;
  onMarkModeCompleted?: (mode: string, hskLevel: string, passedThreshold: boolean) => void;
  onGoToOverview?: () => void;
  onGoToExamHub?: () => void;
  devMode?: boolean;
  modalOpen?: boolean;
}

type SubTab = 'main' | 'dictation' | 'sprint' | 'measure_quiz' | 'picture_quiz';

const QUEST_LABEL: Record<StudyModeKey, string> = {
  main_lesson: 'Bài học chính',
  dictation: 'Nghe chép chính tả',
  sprint: 'Đua tốc độ 60s',
  measure_quiz: 'Phản xạ 10 giây',
  picture_quiz: 'Nhìn hình đoán chữ',
};

export const LearnAndTypePage: React.FC<LearnAndTypePageProps> = ({
  words,
  lessons,
  activeLessonNumber,
  activeStageReview,
  onSelectLesson,
  currentIndex: _currentIndex,
  onChangeIndex: _onChangeIndex,
  selectedLevel,
  streak,
  onRateWord,
  onRecordTyping,
  onSelectCharacter,
  onOpenWeakWords,
  onWeakWordsChanged,
  onStatsUpdated,
  sprintGoal = null,
  requestedSubTab = null,
  onClearSprintGoal,
  dailyQuests = null,
  onMarkModeCompleted,
  onGoToOverview,
  onGoToExamHub,
  devMode = false,
  modalOpen = false,
}) => {
  const [subTab, setSubTab] = useState<SubTab>('main');
  const [lessonTrackOpen, setLessonTrackOpen] = useState(false);
  const regularLessonsCount = lessons.filter((l) => !l.is_stage_review).length;

  const nextQuestSuggestion = React.useMemo(() => {
    if (!dailyQuests) return null;
    const pendingMini = dailyQuests.quest_modes.find(
      (m) => m !== 'main_lesson' && !dailyQuests.completed_modes.includes(m)
    );
    if (!pendingMini) return null;
    return {
      label: QUEST_LABEL[pendingMini] ?? 'Luyện tập',
      tab: pendingMini as 'dictation' | 'sprint' | 'measure_quiz' | 'picture_quiz',
    };
  }, [dailyQuests]);

  useEffect(() => {
    if (requestedSubTab) {
      setSubTab(requestedSubTab.tab);
    }
  }, [requestedSubTab]);

  // Sprint 60s state
  const [sprintPhase, setSprintPhase] = useState<'ready' | 'running' | 'finished'>('ready');
  const [sprintWords, setSprintWords] = useState<WordWithSrs[]>([]);
  const [sprintIdx, setSprintIdx] = useState(0);
  const [timeLeft, setTimeLeft] = useState(60);
  const [sprintScore, setSprintScore] = useState(0);
  const [sprintCombo, setSprintCombo] = useState(0);
  const [sprintComboMax, setSprintComboMax] = useState(0);
  const [sprintCorrect, setSprintCorrect] = useState(0);
  const [sprintWrong, setSprintWrong] = useState(0);
  const [sprintShowPinyin, setSprintShowPinyin] = useState(false);
  const [sprintInput, setSprintInput] = useState('');
  const [sprintFlash, setSprintFlash] = useState<{
    type: 'correct' | 'wrong';
    text: string;
  } | null>(null);
  const [sprintWrongWords, setSprintWrongWords] = useState<WordWithSrs[]>([]);
  const [sprintBest, setSprintBest] = useState<SprintBestRecord | null>(null);
  const [sprintSaveRes, setSprintSaveRes] = useState<SprintSaveResponse | null>(null);
  const sprintComposingRef = useRef(false);
  const sprintInputRef = useRef<HTMLInputElement>(null);
  const sprintSavedRef = useRef(false);

  // Sprint 60s setup & timer
  const loadSprintSetup = useCallback(async () => {
    try {
      const targetLvl = sprintGoal?.level || selectedLevel;
      const [wordsPool, best] = await Promise.all([
        sprintGoal?.mode === 'stage' && sprintGoal.stageIndex
          ? getSprintWordsForStage(targetLvl, sprintGoal.stageIndex)
          : getAdaptiveBatch(targetLvl, 'typing', 60).then((b) => b.words),
        getSprintBest(targetLvl),
      ]);
      setSprintWords(wordsPool);
      setSprintBest(best);
    } catch (err) {
      console.error('Failed to load sprint setup:', err);
    }
  }, [selectedLevel, sprintGoal]);

  useEffect(() => {
    if (subTab === 'sprint') {
      setSprintPhase('ready');
      void loadSprintSetup();
    }
  }, [subTab, selectedLevel, loadSprintSetup]);

  useEffect(() => {
    if (subTab !== 'sprint' || sprintPhase !== 'running') return;
    if (timeLeft <= 0) {
      setSprintPhase('finished');
      return;
    }
    const timer = setInterval(() => {
      setTimeLeft((t) => (t <= 1 ? 0 : t - 1));
    }, 1000);
    return () => clearInterval(timer);
  }, [subTab, sprintPhase, timeLeft]);

  useEffect(() => {
    if (sprintPhase === 'finished' && !sprintSavedRef.current) {
      sprintSavedRef.current = true;
      const targetLvl = sprintGoal?.level || selectedLevel;
      void saveSprintResult(
        targetLvl,
        sprintScore,
        sprintCorrect,
        sprintWrong,
        sprintComboMax,
        sprintGoal?.mode === 'stage' ? sprintGoal.stageIndex ?? null : null
      ).then((res) => {
        setSprintSaveRes(res);
        setSprintBest(res.best);
        const sprintReq =
          sprintGoal?.targetCorrect ??
          (targetLvl === '1' || targetLvl === '2' ? 10 : 12);
        onMarkModeCompleted?.(
          'sprint',
          targetLvl,
          sprintCorrect >= sprintReq
        );
        onStatsUpdated();
      });
    }
  }, [
    sprintPhase,
    selectedLevel,
    sprintGoal,
    sprintScore,
    sprintCorrect,
    sprintWrong,
    sprintComboMax,
    onMarkModeCompleted,
    onStatsUpdated,
  ]);

  const startSprint = async () => {
    let pool = sprintWords;
    if (pool.length === 0) {
      const batch = await getAdaptiveBatch(selectedLevel, 'typing', 60);
      pool = batch.words;
      setSprintWords(pool);
    }
    if (pool.length === 0) return;
    sprintSavedRef.current = false;
    setSprintSaveRes(null);
    setSprintIdx(0);
    setTimeLeft(60);
    setSprintScore(0);
    setSprintCombo(0);
    setSprintComboMax(0);
    setSprintCorrect(0);
    setSprintWrong(0);
    setSprintWrongWords([]);
    setSprintFlash(null);
    setSprintInput('');
    setSprintPhase('running');
    setTimeout(() => sprintInputRef.current?.focus(), 40);
  };

  const advanceSprintWord = () => {
    setSprintInput('');
    setSprintIdx((prev) => (prev + 1 < sprintWords.length ? prev + 1 : 0));
    setTimeout(() => sprintInputRef.current?.focus(), 10);
  };

  const submitSprintAnswer = async () => {
    if (sprintComposingRef.current || sprintPhase !== 'running') return;
    const curWord = sprintWords[sprintIdx];
    if (!curWord) return;
    const trimmed = sprintInput.trim();
    if (!trimmed) return;

    const acceptedList =
      curWord.accepted_answers && curWord.accepted_answers.length > 0
        ? curWord.accepted_answers
        : [curWord.hanzi];

    if (acceptedList.includes(trimmed)) {
      const nextCombo = sprintCombo + 1;
      const pts = 10 + Math.min(nextCombo, 10) * 2;
      setSprintCombo(nextCombo);
      setSprintComboMax((m) => Math.max(m, nextCombo));
      setSprintScore((s) => s + pts);
      setSprintCorrect((c) => c + 1);
      if (trimmed === curWord.hanzi) {
        setSprintFlash({
          type: 'correct',
          text: `Chính xác! +${pts} điểm (${curWord.hanzi})`,
        });
      } else {
        setSprintFlash({
          type: 'correct',
          text: `Hợp lệ! (${trimmed}) +${pts}đ — từ trong bài là ${curWord.hanzi} (${curWord.pinyin})`,
        });
      }
      advanceSprintWord();
    } else {
      setSprintCombo(0);
      setSprintWrong((w) => w + 1);
      setSprintWrongWords((prev) =>
        prev.some((x) => x.id === curWord.id) ? prev : [...prev, curWord]
      );
      setSprintFlash({ type: 'wrong', text: `Sai! Đáp án: ${curWord.hanzi}` });
      void recordSprintWrong(curWord.id).then(() => onWeakWordsChanged());
      advanceSprintWord();
    }
  };

  const handleSprintSkip = () => {
    if (sprintPhase !== 'running') return;
    const curWord = sprintWords[sprintIdx];
    if (!curWord) return;
    setSprintCombo(0);
    setSprintWrong((w) => w + 1);
    setSprintWrongWords((prev) =>
      prev.some((x) => x.id === curWord.id) ? prev : [...prev, curWord]
    );
    setSprintFlash({ type: 'wrong', text: `Bỏ qua: ${curWord.hanzi}` });
    void recordSprintWrong(curWord.id).then(() => onWeakWordsChanged());
    advanceSprintWord();
  };

  return (
    <div className="space-y-3 min-w-0">
      {/* Minimal Header: Back button when in mini-game, or Đổi bài button when in main lesson */}
      {subTab !== 'main' ? (
        <div className="flex flex-wrap items-center justify-between gap-2">
          <button
            type="button"
            onClick={() => {
              if (requestedSubTab?.returnTo === 'exam' && onGoToExamHub) {
                onClearSprintGoal?.();
                setSubTab('main');
                onGoToExamHub();
              } else {
                onClearSprintGoal?.();
                setSubTab('main');
              }
            }}
            className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full bg-white hover:bg-[#FFF8EE] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer shadow-2xs transition"
          >
            <ArrowLeft className="w-3.5 h-3.5" />
            {requestedSubTab?.returnTo === 'exam'
              ? 'Quay lại Thi lên cấp'
              : 'Quay lại Bài học'}
          </button>

          <span className="px-3 py-1 rounded-full bg-[#FFF3B0]/70 border border-[#EED874] text-xs font-extrabold text-[#7A5600]">
            {subTab === 'dictation'
              ? 'Nghe chép chính tả'
              : subTab === 'sprint'
              ? 'Đua tốc độ 60s'
              : subTab === 'measure_quiz'
              ? 'Phản xạ 10 giây'
              : 'Nhìn hình đoán chữ'}
          </span>
        </div>
      ) : (
        selectedLevel !== 'all' &&
        regularLessonsCount > 0 && (
          <div className="flex justify-end">
            <button
              type="button"
              onClick={() => setLessonTrackOpen(true)}
              className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full bg-[#FFF8EE] hover:bg-[#FFE8CC] border border-[#F3C998] text-xs font-extrabold text-[#7C3D12] cursor-pointer shrink-0 transition"
            >
              <BookOpen className="w-3.5 h-3.5" />
              Đổi bài (Bài {activeLessonNumber}/{regularLessonsCount})
            </button>
          </div>
        )
      )}

      <LessonTrackModal
        isOpen={lessonTrackOpen}
        onClose={() => setLessonTrackOpen(false)}
        hskLevel={selectedLevel === 'all' ? '1' : selectedLevel}
        lessons={lessons}
        activeLessonNumber={activeLessonNumber}
        activeStageReview={activeStageReview}
        devMode={devMode}
        onSelectLesson={(lessonNum, isStageRev) => {
          if (!isStageRev) {
            setSubTab('main');
          }
          onSelectLesson(lessonNum, isStageRev);
        }}
      />

      {subTab === 'dictation' ? (
        <DictationView
          selectedLevel={selectedLevel}
          onStatsUpdated={onStatsUpdated}
          onWeakWordsChanged={onWeakWordsChanged}
          onSessionPassed={() =>
            onMarkModeCompleted?.('dictation', selectedLevel, true)
          }
        />
      ) : subTab === 'sprint' ? (
        <div className="space-y-3 min-w-0">
          {/* Sprint Top Bar */}
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-2.5">
            <div
              className={`rounded-2xl border p-3 flex items-center justify-between ${
                sprintPhase === 'running' && timeLeft <= 10
                  ? 'bg-[#FFD6E0] border-[#E63946] animate-pulse'
                  : 'bg-white border-[#EDE2D3]'
              }`}
            >
              <div className="flex items-center gap-2">
                <Timer
                  className={`w-5 h-5 ${
                    sprintPhase === 'running' && timeLeft <= 10
                      ? 'text-[#C1121F]'
                      : 'text-[#22577A]'
                  }`}
                />
                <span className="text-xs font-bold text-[#7C6E66]">Thời gian</span>
              </div>
              <span
                className={`text-xl font-extrabold ${
                  sprintPhase === 'running' && timeLeft <= 10
                    ? 'text-[#C1121F]'
                    : 'text-[#3E322C]'
                }`}
              >
                {timeLeft}s
              </span>
            </div>

            <div className="rounded-2xl bg-white border border-[#EDE2D3] p-3 flex items-center justify-between">
              <div className="flex items-center gap-2">
                <Sparkles className="w-5 h-5 text-[#2E9E5B]" />
                <span className="text-xs font-bold text-[#7C6E66]">Điểm</span>
              </div>
              <span className="text-xl font-extrabold text-[#1B4332]">{sprintScore}</span>
            </div>

            <div className="rounded-2xl bg-white border border-[#EDE2D3] p-3 flex items-center justify-between">
              <div className="flex items-center gap-2">
                <Flame className="w-5 h-5 text-[#D97706]" />
                <span className="text-xs font-bold text-[#7C6E66]">Combo</span>
              </div>
              <span className="text-xl font-extrabold text-[#B45309]">x{sprintCombo}</span>
            </div>

            <div className="rounded-2xl bg-[#FFF9D6] border border-[#EED874] p-3 flex items-center justify-between">
              <div className="flex items-center gap-2">
                <Trophy className="w-5 h-5 text-[#B45309]" />
                <span className="text-xs font-bold text-[#7C6E66]">Kỷ lục</span>
              </div>
              <span className="text-xl font-extrabold text-[#3E322C]">
                {sprintBest?.best_score ?? 0}
              </span>
            </div>
          </div>

          {sprintGoal && (
            <div className="rounded-2xl bg-[#FFF3B0] border border-[#E5C95C] px-4 py-2.5 flex flex-wrap items-center justify-between gap-2">
              <div className="text-xs md:text-sm font-extrabold text-[#7A5600]">
                🎯 {sprintGoal.title} — Mục tiêu: gõ đúng ≥ {sprintGoal.targetCorrect} từ trong 60 giây
                {sprintGoal.mode === 'stage' ? ' (để mở cụm 5 bài tiếp)' : ' (để mở khóa Test 3)'}
              </div>
              {onClearSprintGoal && (
                <button
                  type="button"
                  onClick={onClearSprintGoal}
                  className="px-2.5 py-0.5 rounded-full bg-white border border-[#E5C95C] text-[11px] font-bold text-[#7A5600] cursor-pointer"
                >
                  Đua tự do
                </button>
              )}
            </div>
          )}

          {sprintPhase === 'ready' && (
            <div className="rounded-2xl bg-white border border-[#EDE2D3] p-6 text-center space-y-4">
              <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-[#CFE8FF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78]">
                HSK {selectedLevel === 'all' ? 'Tổng hợp' : selectedLevel} • 75% cấp hiện tại + 25% ôn cũ
              </div>
              <h2 className="text-2xl font-extrabold text-[#3E322C]">
                Đua tốc độ gõ chữ Hán trong 60 giây!
              </h2>
              <p className="text-sm font-semibold text-[#7C6E66] max-w-xl mx-auto">
                Nhìn nghĩa tiếng Việt, gõ chữ Hán bằng bộ gõ Pinyin rồi nhấn{' '}
                <kbd className="px-1.5 py-0.5 rounded bg-[#FBF4E9] border border-[#E5D9C8] text-xs">
                  Enter
                </kbd>{' '}
                để chấm ngay. Từ gõ sai hoặc bỏ qua sẽ tự động lưu vào Sổ tay Từ hay sai.
              </p>

              {sprintBest && sprintBest.total_runs > 0 && (
                <div className="text-xs font-extrabold text-[#5C4E46]">
                  Thành tích tốt nhất: {sprintBest.best_score} điểm • {sprintBest.best_wpm} từ/phút • Combo x
                  {sprintBest.best_combo}
                </div>
              )}

              <div className="flex items-center justify-center gap-3 flex-wrap pt-1">
                <label className="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-[#FBF4E9] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer">
                  <input
                    type="checkbox"
                    checked={sprintShowPinyin}
                    onChange={(e) => setSprintShowPinyin(e.target.checked)}
                    className="accent-[#4A90E2]"
                  />
                  Hiện gợi ý Pinyin
                </label>

                <button
                  type="button"
                  onClick={() => void startSprint()}
                  className="inline-flex items-center gap-2 px-6 py-2.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-sm font-extrabold text-[#1B4332] shadow-xs cursor-pointer"
                >
                  <Play className="w-4 h-4 fill-current" />
                  Bắt đầu đua 60s
                </button>
              </div>
            </div>
          )}

          {sprintPhase === 'running' && sprintWords[sprintIdx] && (
            <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 space-y-4">
              <div className="flex items-center justify-between gap-2 flex-wrap">
                <div className="flex items-center gap-2 flex-wrap">
                  <span className="px-3 py-0.5 rounded-full bg-[#FFD6E0] border border-[#F6ADC0] text-xs font-extrabold text-[#7D223D]">
                    HSK {sprintWords[sprintIdx].hsk_level}
                  </span>
                  {sprintWords[sprintIdx].is_review_from_lower_level && (
                    <span className="px-2.5 py-0.5 rounded-full bg-[#E9D8FD] border border-[#C9A9F2] text-xs font-extrabold text-[#4C1D95]">
                      Ôn lại · HSK {sprintWords[sprintIdx].hsk_level}
                    </span>
                  )}
                  {sprintWords[sprintIdx].han_viet && (
                    <span className="text-xs font-bold text-[#7C6E66]">
                      Hán-Việt: {sprintWords[sprintIdx].han_viet}
                    </span>
                  )}
                </div>

                {sprintFlash && (
                  <span
                    className={`px-3 py-1 rounded-full text-xs font-extrabold ${
                      sprintFlash.type === 'correct'
                        ? 'bg-[#D8F3DC] text-[#1B4332]'
                        : 'bg-[#FFD6E0] text-[#7A1C35]'
                    }`}
                  >
                    {sprintFlash.text}
                  </span>
                )}
              </div>

              <div className="text-center py-2 space-y-1.5">
                <div className="text-2xl md:text-3xl font-extrabold text-[#3E322C] break-words">
                  {sprintWords[sprintIdx].meaning_vi}
                </div>
                <div className="text-xs font-bold text-[#8C7B70]">
                  {[
                    sprintWords[sprintIdx].part_of_speech || null,
                    sprintWords[sprintIdx].han_viet || null,
                    `${Array.from(sprintWords[sprintIdx].hanzi).length} chữ`,
                  ]
                    .filter(Boolean)
                    .join(' · ')}
                </div>
                {sprintShowPinyin && (
                  <div className="text-lg font-semibold">
                    <TonePinyin pinyin={sprintWords[sprintIdx].pinyin} />
                  </div>
                )}
              </div>

              <div className="flex flex-wrap items-center gap-2.5">
                <input
                  ref={sprintInputRef}
                  type="text"
                  value={sprintInput}
                  onChange={(e) => setSprintInput(e.target.value)}
                  onCompositionStart={() => {
                    sprintComposingRef.current = true;
                  }}
                  onCompositionEnd={() => {
                    sprintComposingRef.current = false;
                  }}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                      if (sprintComposingRef.current || e.nativeEvent.isComposing) return;
                      e.preventDefault();
                      void submitSprintAnswer();
                    }
                  }}
                  placeholder="Gõ chữ Hán rồi nhấn Enter..."
                  className="flex-1 min-w-[220px] px-4 py-3 rounded-2xl border-2 border-[#CFE8FF] bg-[#FFFDF9] font-cjk text-2xl font-bold text-[#3E322C] focus:outline-none focus:border-[#4A90E2]"
                />
                <button
                  type="button"
                  onClick={() => void submitSprintAnswer()}
                  className="px-5 py-3 rounded-2xl bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#A7DFB2] text-sm font-extrabold text-[#1B4332] cursor-pointer"
                >
                  Nộp (Enter)
                </button>
                <button
                  type="button"
                  onClick={handleSprintSkip}
                  className="inline-flex items-center gap-1.5 px-4 py-3 rounded-2xl bg-[#FFF3B0] hover:bg-[#FCEB8A] border border-[#E5C95C] text-sm font-extrabold text-[#5C4E46] cursor-pointer"
                >
                  <SkipForward className="w-4 h-4" />
                  Bỏ qua
                </button>
              </div>
            </div>
          )}

          {sprintPhase === 'finished' && (
            <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 space-y-4">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                  <h2 className="text-xl font-extrabold text-[#3E322C]">
                    Tổng kết 60 giây!
                  </h2>
                  <div className="flex flex-wrap items-center gap-2 mt-1">
                    {sprintGoal && (
                      <span
                        className={`inline-flex items-center gap-1 px-3 py-0.5 rounded-full border text-xs font-extrabold ${
                          sprintCorrect >= sprintGoal.targetCorrect
                            ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
                            : 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7A1C35]'
                        }`}
                      >
                        {sprintCorrect >= sprintGoal.targetCorrect
                          ? `✓ Đạt mục tiêu (${sprintCorrect}/${sprintGoal.targetCorrect} từ)!`
                          : `Chưa đạt mục tiêu (${sprintCorrect}/${sprintGoal.targetCorrect} từ) — Thử lại nhé!`}
                      </span>
                    )}
                    {sprintSaveRes?.is_new_best && (
                      <span className="inline-flex items-center gap-1 px-3 py-0.5 rounded-full bg-[#FFF3B0] border border-[#E5C95C] text-xs font-extrabold text-[#854D0E]">
                        <Trophy className="w-3.5 h-3.5" />
                        Kỷ lục cá nhân mới!
                      </span>
                    )}
                  </div>
                </div>
                <div className="flex items-center gap-2 flex-wrap">
                  {sprintWrongWords.length > 0 && (
                    <button
                      type="button"
                      onClick={onOpenWeakWords}
                      className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-[#FFD6E0] hover:bg-[#FFC2D1] border border-[#F6ADC0] text-xs font-extrabold text-[#7A1C35] cursor-pointer"
                    >
                      <AlertCircle className="w-4 h-4" />
                      Ôn ngay trong Sổ tay từ hay sai
                    </button>
                  )}
                  <button
                    type="button"
                    onClick={() => void startSprint()}
                    className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#A7DFB2] text-xs font-extrabold text-[#1B4332] cursor-pointer"
                  >
                    <RotateCcw className="w-4 h-4" />
                    Chơi lại
                  </button>
                </div>
              </div>

              <div className="grid grid-cols-3 gap-3">
                <div className="rounded-xl bg-[#CFE8FF]/50 border border-[#9CCBFF] p-3 text-center">
                  <div className="text-xs font-bold text-[#5C4E46]">Tốc độ</div>
                  <div className="text-2xl font-extrabold text-[#1D4E78]">
                    {sprintSaveRes?.wpm ?? sprintCorrect} từ/phút
                  </div>
                </div>
                <div className="rounded-xl bg-[#D8F3DC]/60 border border-[#A7DFB2] p-3 text-center">
                  <div className="text-xs font-bold text-[#5C4E46]">Đúng / Sai</div>
                  <div className="text-2xl font-extrabold text-[#1B4332]">
                    {sprintCorrect} / {sprintWrong}
                  </div>
                </div>
                <div className="rounded-xl bg-[#FFF3B0]/60 border border-[#EED874] p-3 text-center">
                  <div className="text-xs font-bold text-[#5C4E46]">Combo cao nhất</div>
                  <div className="text-2xl font-extrabold text-[#854D0E]">
                    x{sprintComboMax}
                  </div>
                </div>
              </div>

              {sprintWrongWords.length > 0 && (
                <div className="space-y-2">
                  <div className="text-xs font-extrabold text-[#7C6E66] uppercase tracking-wide">
                    Từ gõ sai / bỏ qua ({sprintWrongWords.length}):
                  </div>
                  <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-2 max-h-36 overflow-y-auto">
                    {sprintWrongWords.map((w) => (
                      <div
                        key={w.id}
                        className="rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] px-3 py-2 flex items-center justify-between gap-2"
                      >
                        <div className="min-w-0">
                          <span className="font-cjk font-bold text-base text-[#3E322C]">
                            {w.hanzi}
                          </span>{' '}
                          <span className="text-xs font-semibold text-[#7C6E66]">
                            ({w.pinyin})
                          </span>
                          <div className="text-xs font-bold text-[#5C4E46] truncate">
                            {w.meaning_vi}
                          </div>
                        </div>
                        <button
                          type="button"
                          onClick={() => void playWordAudio(w)}
                          className="p-1.5 rounded-full bg-[#FFE8CC] text-[#3E322C] shrink-0 cursor-pointer"
                        >
                          <Volume2 className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>
          )}
        </div>
      ) : subTab === 'measure_quiz' ? (
        <MeasureQuizView
          activeLevel={selectedLevel}
          onLeavesEarned={onStatsUpdated}
          onQuizCompleted={(passed) =>
            onMarkModeCompleted?.('measure_quiz', selectedLevel, passed)
          }
        />
      ) : subTab === 'picture_quiz' ? (
        <PictureQuizView
          activeLevel={selectedLevel}
          onLeavesEarned={onStatsUpdated}
          onRoundCompleted={(passed) =>
            onMarkModeCompleted?.('picture_quiz', selectedLevel, passed)
          }
        />
      ) : (
        <MicroBatchMain
          words={words}
          lessons={lessons}
          activeLessonNumber={activeLessonNumber}
          activeStageReview={activeStageReview}
          selectedLevel={selectedLevel}
          streak={streak}
          onSelectLesson={onSelectLesson}
          onRateWord={onRateWord}
          onRecordTyping={onRecordTyping}
          onSelectCharacter={onSelectCharacter}
          onWeakWordsChanged={onWeakWordsChanged}
          onStatsUpdated={onStatsUpdated}
          onLessonCompleted={() =>
            onMarkModeCompleted?.('main_lesson', selectedLevel, true)
          }
          nextQuestSuggestion={nextQuestSuggestion}
          onGoToSubTab={(tab) => setSubTab(tab)}
          onGoToOverview={onGoToOverview}
          modalOpen={modalOpen}
        />
      )}
    </div>
  );
};
