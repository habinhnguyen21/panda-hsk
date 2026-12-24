import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  CheckCircle2,
  ChevronRight,
  Eye,
  Flame,
  Headphones,
  SkipForward,
  Sparkles,
  Volume2,
  XCircle,
} from 'lucide-react';
import {
  devAddBambooLeaves,
  getConfusableForWord,
  markLessonCompletedToday,
  recordDictationResult,
} from '../api/tauri';
import type { ConfusablePair, LessonSummary, SrsRating, WordWithSrs } from '../types';
import { getPronunciationNotes } from '../utils/toneSandhi';
import { playAudio, playWordAudio } from '../utils/tts';
import { ConfusableCompareModal } from './ConfusableCompareModal';
import { TonePinyin } from './TonePinyin';

interface MicroBatchMainProps {
  words: WordWithSrs[];
  lessons: LessonSummary[];
  activeLessonNumber: number;
  activeStageReview: boolean;
  selectedLevel: string;
  streak: number;
  onSelectLesson: (lessonNumber: number, isStageReview: boolean) => void;
  onRateWord: (wordId: number, rating: SrsRating) => Promise<void>;
  onRecordTyping: (wordId: number, isCorrect: boolean) => Promise<void>;
  onSelectCharacter: (ch: string, wordId: number) => void;
  onWeakWordsChanged: () => void;
  onStatsUpdated: () => void;
  onLessonCompleted?: () => void;
  nextQuestSuggestion?: {
    label: string;
    tab: 'dictation' | 'sprint' | 'measure_quiz' | 'picture_quiz';
  } | null;
  onGoToSubTab?: (tab: 'dictation' | 'sprint' | 'measure_quiz' | 'picture_quiz') => void;
  onGoToOverview?: () => void;
  modalOpen?: boolean;
}

type RoundPhase =
  | 'round1'
  | 'match_pairs'
  | 'round2'
  | 'round3'
  | 'sentence_assemble'
  | 'summary';
type Round2Style = 'hanzi_only' | 'mixed_hanzi_vi';

const NUMERAL_END_CHARS = new Set(['一', '二', '两', '三', '四', '五', '六', '七', '八', '九', '十', '几', '半']);

function splitSentenceToPieces(zh: string): string[] {
  const clean = zh.trim().replace(/[。！？.!?]+$/g, '');
  if (clean.length < 6) return [];

  const commaParts = clean
    .split(/[，,、；;]+/)
    .map((s) => s.trim())
    .filter(Boolean);

  let rawPieces: string[] = [];
  if (commaParts.length >= 3 && commaParts.length <= 4) {
    rawPieces = commaParts;
  } else {
    const chars = Array.from(clean);
    const targetCount = chars.length >= 10 ? 4 : 3;
    const baseLen = Math.floor(chars.length / targetCount);
    let cursor = 0;
    for (let i = 0; i < targetCount; i++) {
      if (i === targetCount - 1) {
        const tail = chars.slice(cursor).join('').trim();
        if (tail) rawPieces.push(tail);
        break;
      }
      let end = Math.min(chars.length - (targetCount - 1 - i), cursor + baseLen);
      while (end < chars.length - 1 && NUMERAL_END_CHARS.has(chars[end - 1])) {
        end++;
      }
      const chunk = chars.slice(cursor, end).join('').trim();
      if (chunk) rawPieces.push(chunk);
      cursor = end;
    }
  }

  return rawPieces.length >= 3 ? rawPieces : [];
}

interface WordMetrics {
  wrongAttempts: number;
  usedHint: boolean;
  skipped: boolean;
  dictationOk: boolean;
}

interface BatchWord extends WordWithSrs {
  is_carryover?: boolean;
}

interface DiffToken {
  char: string;
  status: 'match' | 'wrong' | 'missing';
}

function stripPunctuation(s: string): string {
  return s
    .replace(/[\s，。！？；：、“”‘’（）()《》【】\[\],.!?;:'"—…·]/g, '')
    .trim();
}

function computeCharDiff(userRaw: string, targetRaw: string) {
  const uChars = Array.from(stripPunctuation(userRaw));
  const tChars = Array.from(stripPunctuation(targetRaw));
  const m = uChars.length;
  const n = tChars.length;
  if (n === 0) return { userTokens: [] as DiffToken[], targetTokens: [] as DiffToken[], accuracy: 0 };

  const dp: number[][] = Array.from({ length: m + 1 }, () => Array(n + 1).fill(0));
  for (let i = 1; i <= m; i++) {
    for (let j = 1; j <= n; j++) {
      dp[i][j] =
        uChars[i - 1] === tChars[j - 1]
          ? dp[i - 1][j - 1] + 1
          : Math.max(dp[i - 1][j], dp[i][j - 1]);
    }
  }

  const userTokens: DiffToken[] = [];
  const targetTokens: DiffToken[] = [];
  let i = m;
  let j = n;
  let matched = 0;
  while (i > 0 || j > 0) {
    if (i > 0 && j > 0 && uChars[i - 1] === tChars[j - 1]) {
      userTokens.push({ char: uChars[i - 1], status: 'match' });
      targetTokens.push({ char: tChars[j - 1], status: 'match' });
      matched++;
      i--;
      j--;
    } else if (j > 0 && (i === 0 || dp[i][j - 1] >= dp[i - 1][j])) {
      targetTokens.push({ char: tChars[j - 1], status: 'missing' });
      j--;
    } else {
      userTokens.push({ char: uChars[i - 1], status: 'wrong' });
      i--;
    }
  }
  userTokens.reverse();
  targetTokens.reverse();
  const denom = Math.max(n, m);
  const accuracy = denom > 0 ? Math.round((matched / denom) * 100) : 0;
  return { userTokens, targetTokens, accuracy };
}

function shuffleArray<T>(arr: T[]): T[] {
  const copy = [...arr];
  for (let i = copy.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [copy[i], copy[j]] = [copy[j], copy[i]];
  }
  return copy;
}

function chunkIntoFive(list: WordWithSrs[]): BatchWord[][] {
  const chunks: BatchWord[][] = [];
  for (let i = 0; i < list.length; i += 5) {
    chunks.push(list.slice(i, i + 5));
  }
  return chunks;
}

const RATING_BADGE: Record<SrsRating, { label: string; cls: string }> = {
  easy: { label: 'Dễ', cls: 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]' },
  good: { label: 'Tốt', cls: 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]' },
  hard: { label: 'Khó', cls: 'bg-[#FFF3B0] border-[#EED874] text-[#7A5600]' },
  again: { label: 'Học lại', cls: 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7A1C35]' },
};

const RATING_CYCLE: SrsRating[] = ['good', 'easy', 'hard', 'again'];

export const MicroBatchMain: React.FC<MicroBatchMainProps> = ({
  words,
  lessons,
  activeLessonNumber,
  activeStageReview,
  selectedLevel,
  streak,
  onSelectLesson,
  onRateWord,
  onRecordTyping,
  onSelectCharacter,
  onWeakWordsChanged,
  onStatsUpdated,
  onLessonCompleted,
  nextQuestSuggestion = null,
  onGoToSubTab,
  onGoToOverview,
  modalOpen = false,
}) => {
  const [batches, setBatches] = useState<BatchWord[][]>([]);
  const [batchIdx, setBatchIdx] = useState(0);
  const [round, setRound] = useState<RoundPhase>('round1');
  const [showLessonBar, setShowLessonBar] = useState(false);
  const [combo, setCombo] = useState(streak);
  const [audioWarning, setAudioWarning] = useState<string | null>(null);

  // Per-batch metrics
  const [metrics, setMetrics] = useState<Record<number, WordMetrics>>({});

  // Round 1 state
  const [r1Idx, setR1Idx] = useState(0);

  // Round 2 state
  const [r2Style, setR2Style] = useState<Round2Style>('hanzi_only');
  const [r2Queue, setR2Queue] = useState<BatchWord[]>([]);
  const [r2Idx, setR2Idx] = useState(0);
  const [r2Input, setR2Input] = useState('');
  const [r2HintShown, setR2HintShown] = useState(false);
  const [r2Feedback, setR2Feedback] = useState<'idle' | 'correct' | 'wrong'>('idle');
  const r2ComposingRef = useRef(false);
  const r2InputRef = useRef<HTMLInputElement>(null);

  // Round 3 state
  const [r3Items, setR3Items] = useState<BatchWord[]>([]);
  const [r3Idx, setR3Idx] = useState(0);
  const [r3Speed, setR3Speed] = useState<0.75 | 1.0>(1.0);
  const [r3Input, setR3Input] = useState('');
  const [r3Graded, setR3Graded] = useState<{
    accuracy: number;
    targetText: string;
    isCloze: boolean;
    userTokens: DiffToken[];
    targetTokens: DiffToken[];
  } | null>(null);
  const r3ComposingRef = useRef(false);
  const r3InputRef = useRef<HTMLInputElement>(null);

  // Mini-Exercise #1: Fast 5-Pair Matching state
  const [matchLeft, setMatchLeft] = useState<BatchWord[]>([]);
  const [matchRight, setMatchRight] = useState<BatchWord[]>([]);
  const [selectedLeftId, setSelectedLeftId] = useState<number | null>(null);
  const [selectedRightId, setSelectedRightId] = useState<number | null>(null);
  const [matchedIds, setMatchedIds] = useState<number[]>([]);
  const [wrongPairFlash, setWrongPairFlash] = useState(false);

  // Mini-Exercise #2: Mini Sentence Assemble (3-4 pieces) state
  const [assembleWord, setAssembleWord] = useState<BatchWord | null>(null);
  const [assembleTarget, setAssembleTarget] = useState<string>('');
  const [assembleBank, setAssembleBank] = useState<Array<{ id: number; text: string }>>([]);
  const [assemblePicked, setAssemblePicked] = useState<Array<{ id: number; text: string }>>([]);
  const [assembleResult, setAssembleResult] = useState<'idle' | 'correct' | 'wrong'>('idle');
  const [assembleSpeed, setAssembleSpeed] = useState<0.75 | 1.0>(1.0);

  // Summary Auto-SRS ratings
  const [autoRatings, setAutoRatings] = useState<Record<number, SrsRating>>({});
  const [lessonCompleted, setLessonCompleted] = useState(false);

  // Confusable pairs state for active word
  const [activeConfusables, setActiveConfusables] = useState<ConfusablePair[]>([]);
  const [compareModalPair, setCompareModalPair] = useState<ConfusablePair | null>(null);
  const [confusedTypedMatch, setConfusedTypedMatch] = useState<{
    word: string;
    pair: ConfusablePair;
  } | null>(null);

  useEffect(() => {
    setCombo(streak);
  }, [streak]);

  // Reset batches when words change
  useEffect(() => {
    const chunked = chunkIntoFive(words);
    setBatches(chunked);
    setBatchIdx(0);
    setRound('round1');
    setR1Idx(0);
    setLessonCompleted(false);
    setAudioWarning(null);
    if (chunked[0]) {
      const initM: Record<number, WordMetrics> = {};
      for (const w of chunked[0]) {
        initM[w.id] = {
          wrongAttempts: 0,
          usedHint: false,
          skipped: false,
          dictationOk: true,
        };
      }
      setMetrics(initM);
    }
  }, [words]);

  const currentBatch = batches[batchIdx] ?? [];
  const totalBatches = batches.length;
  const r1Word = currentBatch[r1Idx];
  const r2Word = r2Queue[r2Idx];
  const r3Word = r3Items[r3Idx];

  const activeWordForConfusable =
    round === 'round1'
      ? r1Word
      : round === 'round2'
      ? r2Word
      : round === 'round3'
      ? r3Word
      : undefined;

  useEffect(() => {
    setConfusedTypedMatch(null);
    if (!activeWordForConfusable) {
      setActiveConfusables([]);
      return;
    }
    let active = true;
    getConfusableForWord(activeWordForConfusable.hanzi)
      .then((res) => {
        if (active) setActiveConfusables(res);
      })
      .catch(() => {
        if (active) setActiveConfusables([]);
      });
    return () => {
      active = false;
    };
  }, [activeWordForConfusable?.id, activeWordForConfusable?.hanzi, round]);

  const startRound2 = useCallback(
    (batch: BatchWord[]) => {
      const shuffled = shuffleArray(batch);
      setR2Queue(shuffled);
      setR2Idx(0);
      setR2Input('');
      setR2HintShown(false);
      setR2Feedback('idle');
      setRound('round2');
      setTimeout(() => r2InputRef.current?.focus(), 30);
    },
    []
  );

  const startRound3 = useCallback(
    (batch: BatchWord[], curMetrics: Record<number, WordMetrics>) => {
      const withEx = batch.filter(
        (w) => w.example_zh.trim() !== '' && w.example_vi.trim() !== ''
      );
      if (withEx.length === 0) {
        // Skip straight to summary if no examples exist
        setR3Items([]);
        setRound('summary');
        return;
      }
      // Prioritize words that had wrongAttempts / usedHint / skipped in Round 2
      const prioritized = [...withEx].sort((a, b) => {
        const ma = curMetrics[a.id];
        const mb = curMetrics[b.id];
        const scoreA =
          (ma?.wrongAttempts ?? 0) * 3 + (ma?.usedHint ? 2 : 0) + (ma?.skipped ? 3 : 0);
        const scoreB =
          (mb?.wrongAttempts ?? 0) * 3 + (mb?.usedHint ? 2 : 0) + (mb?.skipped ? 3 : 0);
        return scoreB - scoreA;
      });
      const chosen = prioritized.slice(0, Math.min(3, prioritized.length));
      setR3Items(chosen);
      setR3Idx(0);
      setR3Input('');
      setR3Graded(null);
      setRound('round3');
      setTimeout(() => r3InputRef.current?.focus(), 30);
    },
    []
  );

  // Compute & save Auto-SRS when entering Summary
  const autoSavedRef = useRef<string>('');
  useEffect(() => {
    if (round !== 'summary' || currentBatch.length === 0) {
      autoSavedRef.current = '';
      return;
    }
    const key = `${batchIdx}-${currentBatch.map((w) => w.id).join(',')}`;
    if (autoSavedRef.current === key) return;
    autoSavedRef.current = key;

    const computed: Record<number, SrsRating> = {};
    const carryOvers: BatchWord[] = [];

    for (const w of currentBatch) {
      const m = metrics[w.id] ?? {
        wrongAttempts: 0,
        usedHint: false,
        skipped: false,
        dictationOk: true,
      };
      let rating: SrsRating;
      if (m.wrongAttempts >= 2 || m.skipped) {
        rating = 'again';
        if (!w.is_carryover) {
          carryOvers.push({ ...w, is_carryover: true });
        }
      } else if (m.wrongAttempts === 1 || m.usedHint || !m.dictationOk) {
        rating = 'hard';
      } else {
        rating = w.reps >= 1 ? 'easy' : 'good';
      }
      computed[w.id] = rating;
    }
    setAutoRatings(computed);

    // Push carryover words into the next batch if available
    if (carryOvers.length > 0 && batchIdx + 1 < batches.length) {
      setBatches((prev) => {
        const next = [...prev];
        const nextBatch = [...(next[batchIdx + 1] ?? [])];
        for (const cw of carryOvers) {
          if (!nextBatch.some((x) => x.id === cw.id)) {
            nextBatch.unshift(cw);
          }
        }
        next[batchIdx + 1] = nextBatch;
        return next;
      });
    }

    // Persist SRS ratings automatically
    void Promise.all(
      currentBatch.map((w) => onRateWord(w.id, computed[w.id] ?? 'good'))
    ).then(() => {
      if (carryOvers.length > 0) {
        onWeakWordsChanged();
      }
    });
  }, [round, batchIdx, currentBatch, metrics, batches.length, onRateWord, onWeakWordsChanged]);

  const startMatchPairs = useCallback((batch: BatchWord[]) => {
    setMatchLeft(shuffleArray(batch));
    setMatchRight(shuffleArray([...batch].reverse()));
    setSelectedLeftId(null);
    setSelectedRightId(null);
    setMatchedIds([]);
    setWrongPairFlash(false);
    setRound('match_pairs');
  }, []);

  const startSentenceAssemble = useCallback((batch: BatchWord[]): boolean => {
    const candidates = shuffleArray(
      batch.filter((w) => {
        const clean = w.example_zh.trim().replace(/[。！？.!?]+$/g, '');
        return (
          clean.length >= 6 &&
          clean.length <= 16 &&
          w.example_vi.trim().length > 0 &&
          splitSentenceToPieces(w.example_zh).length >= 3
        );
      })
    );
    const chosen = candidates[0];
    if (!chosen) return false;
    const pieces = splitSentenceToPieces(chosen.example_zh);
    const cleanTarget = chosen.example_zh.trim().replace(/[。！？.!?]+$/g, '');
    const indexed = pieces.map((text, idx) => ({ id: idx, text }));
    setAssembleWord(chosen);
    setAssembleTarget(cleanTarget);
    setAssembleBank(shuffleArray(indexed));
    setAssemblePicked([]);
    setAssembleResult('idle');
    setRound('sentence_assemble');
    return true;
  }, []);

  // Round 1 navigation
  const handleR1Next = useCallback(() => {
    if (r1Idx + 1 < currentBatch.length) {
      setR1Idx((i) => i + 1);
    } else if (currentBatch.length >= 3 && batchIdx % 2 === 0) {
      startMatchPairs(currentBatch);
    } else {
      startRound2(currentBatch);
    }
  }, [r1Idx, currentBatch, batchIdx, startMatchPairs, startRound2]);

  // Round 2 grading
  const r2ExpectVi = r2Style === 'mixed_hanzi_vi' && r2Idx % 2 === 1;

  const handleR2Submit = useCallback(async () => {
    if (!r2Word || r2ComposingRef.current || r2Feedback === 'correct') return;
    const trimmed = r2Input.trim();
    if (!trimmed) return;

    let isCorrect = false;
    if (r2ExpectVi) {
      const normUser = trimmed.toLowerCase();
      const keywords = r2Word.meaning_vi
        .toLowerCase()
        .split(/[;,/]/)
        .map((s) => s.trim())
        .filter((s) => s.length >= 2);
      isCorrect =
        keywords.some((kw) => normUser.includes(kw) || kw.includes(normUser)) ||
        normUser === r2Word.meaning_vi.trim().toLowerCase();
    } else {
      isCorrect = trimmed === r2Word.hanzi;
    }

    if (isCorrect) {
      setR2Feedback('correct');
      setCombo((c) => c + 1);
      await onRecordTyping(r2Word.id, true);
      setTimeout(() => {
        if (r2Idx + 1 < r2Queue.length) {
          setR2Idx((i) => i + 1);
          setR2Input('');
          setR2HintShown(false);
          setR2Feedback('idle');
          setTimeout(() => r2InputRef.current?.focus(), 20);
        } else {
          startRound3(currentBatch, metrics);
        }
      }, 420);
    } else {
      setR2Feedback('wrong');
      setCombo(0);
      if (!r2ExpectVi) {
        let foundMatch: { word: string; pair: ConfusablePair } | null = null;
        for (const pair of activeConfusables) {
          for (const it of pair.items) {
            const base = it.hanzi.split('(')[0].trim();
            if (base !== r2Word.hanzi && trimmed === base) {
              foundMatch = { word: base, pair };
              break;
            }
          }
          if (foundMatch) break;
        }
        setConfusedTypedMatch(foundMatch);
      }
      setMetrics((prev) => ({
        ...prev,
        [r2Word.id]: {
          ...(prev[r2Word.id] ?? {
            wrongAttempts: 0,
            usedHint: false,
            skipped: false,
            dictationOk: true,
          }),
          wrongAttempts: (prev[r2Word.id]?.wrongAttempts ?? 0) + 1,
        },
      }));
      await onRecordTyping(r2Word.id, false);
      onWeakWordsChanged();
    }
  }, [
    r2Word,
    r2Feedback,
    r2Input,
    r2ExpectVi,
    r2Idx,
    r2Queue.length,
    currentBatch,
    metrics,
    onRecordTyping,
    onWeakWordsChanged,
    startRound3,
  ]);

  const handleR2Skip = useCallback(() => {
    if (!r2Word) return;
    const updatedMetrics: Record<number, WordMetrics> = {
      ...metrics,
      [r2Word.id]: {
        ...(metrics[r2Word.id] ?? {
          wrongAttempts: 0,
          usedHint: false,
          skipped: false,
          dictationOk: true,
        }),
        skipped: true,
      },
    };
    setMetrics(updatedMetrics);
    setCombo(0);
    if (r2Idx + 1 < r2Queue.length) {
      setR2Idx((i) => i + 1);
      setR2Input('');
      setR2HintShown(false);
      setR2Feedback('idle');
      setTimeout(() => r2InputRef.current?.focus(), 20);
    } else {
      startRound3(currentBatch, updatedMetrics);
    }
  }, [r2Word, metrics, r2Idx, r2Queue.length, currentBatch, startRound3]);

  // Round 3 grading
  const isAdvancedCloze =
    r3Word &&
    ['4', '5', '6', '7-9'].includes(r3Word.hsk_level) &&
    Array.from(stripPunctuation(r3Word.example_zh)).length > 14 &&
    r3Word.example_zh.includes(r3Word.hanzi);

  const handleR3Grade = useCallback(async () => {
    if (!r3Word || r3ComposingRef.current || r3Graded) return;
    const trimmed = r3Input.trim();
    if (!trimmed) return;

    const targetText = isAdvancedCloze ? r3Word.hanzi : r3Word.example_zh;
    const diff = computeCharDiff(trimmed, targetText);
    setR3Graded({
      ...diff,
      targetText,
      isCloze: Boolean(isAdvancedCloze),
    });

    const ok = diff.accuracy >= 80;
    setMetrics((prev) => ({
      ...prev,
      [r3Word.id]: {
        ...(prev[r3Word.id] ?? {
          wrongAttempts: 0,
          usedHint: false,
          skipped: false,
          dictationOk: true,
        }),
        dictationOk: ok,
      },
    }));

    try {
      await recordDictationResult(r3Word.id, diff.accuracy);
      onStatsUpdated();
      if (!ok) onWeakWordsChanged();
    } catch (err) {
      console.error('Dictation record error:', err);
    }
  }, [r3Word, r3Graded, r3Input, isAdvancedCloze, onStatsUpdated, onWeakWordsChanged]);

  const handleR3Next = useCallback(() => {
    if (r3Idx + 1 < r3Items.length) {
      setR3Idx((i) => i + 1);
      setR3Input('');
      setR3Graded(null);
      setTimeout(() => r3InputRef.current?.focus(), 20);
    } else if (!startSentenceAssemble(currentBatch)) {
      setRound('summary');
    }
  }, [r3Idx, r3Items.length, startSentenceAssemble, currentBatch]);

  const handleSelectPair = useCallback(
    (side: 'left' | 'right', id: number) => {
      if (wrongPairFlash || matchedIds.includes(id)) return;
      const nextLeft = side === 'left' ? id : selectedLeftId;
      const nextRight = side === 'right' ? id : selectedRightId;
      if (side === 'left') setSelectedLeftId(id);
      else setSelectedRightId(id);

      if (nextLeft !== null && nextRight !== null) {
        if (nextLeft === nextRight) {
          const nextMatched = [...matchedIds, nextLeft];
          setMatchedIds(nextMatched);
          setSelectedLeftId(null);
          setSelectedRightId(null);
          setCombo((c) => c + 1);
          if (nextMatched.length >= currentBatch.length) {
            void devAddBambooLeaves(2).then(() => onStatsUpdated());
            setTimeout(() => startRound2(currentBatch), 450);
          }
        } else {
          setWrongPairFlash(true);
          setCombo(0);
          setMetrics((prev) => {
            const cur = prev[nextLeft] ?? {
              wrongAttempts: 0,
              usedHint: false,
              skipped: false,
              dictationOk: true,
            };
            return {
              ...prev,
              [nextLeft]: { ...cur, wrongAttempts: cur.wrongAttempts + 1 },
            };
          });
          setTimeout(() => {
            setWrongPairFlash(false);
            setSelectedLeftId(null);
            setSelectedRightId(null);
          }, 420);
        }
      }
    },
    [wrongPairFlash, matchedIds, selectedLeftId, selectedRightId, currentBatch, onStatsUpdated, startRound2]
  );

  const handleCheckAssemble = useCallback(() => {
    if (!assembleWord || assembleResult !== 'idle' || assemblePicked.length === 0) return;
    const joined = assemblePicked.map((p) => p.text).join('').trim();
    const ok = joined === assembleTarget;
    setAssembleResult(ok ? 'correct' : 'wrong');
    if (ok) {
      setCombo((c) => c + 1);
      void devAddBambooLeaves(2).then(() => onStatsUpdated());
    } else {
      setCombo(0);
      setMetrics((prev) => {
        const cur = prev[assembleWord.id] ?? {
          wrongAttempts: 0,
          usedHint: false,
          skipped: false,
          dictationOk: true,
        };
        return {
          ...prev,
          [assembleWord.id]: { ...cur, wrongAttempts: cur.wrongAttempts + 1 },
        };
      });
    }
  }, [assembleWord, assembleResult, assemblePicked, assembleTarget, onStatsUpdated]);

  // Move to next micro-batch
  const handleStartNextBatch = useCallback(() => {
    if (batchIdx + 1 < batches.length) {
      const nextIdx = batchIdx + 1;
      const nextBatch = batches[nextIdx];
      const initM: Record<number, WordMetrics> = {};
      for (const w of nextBatch) {
        initM[w.id] = {
          wrongAttempts: 0,
          usedHint: false,
          skipped: false,
          dictationOk: true,
        };
      }
      setMetrics(initM);
      setBatchIdx(nextIdx);
      setR1Idx(0);
      setRound('round1');
    } else {
      setLessonCompleted(true);
    }
  }, [batchIdx, batches]);

  // Global keyboard shortcuts (Enter in Round 1 / Summary, Ctrl+Space audio)
  useEffect(() => {
    if (modalOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.code === 'Space') {
        e.preventDefault();
        if (round === 'round1' && r1Word) void playWordAudio(r1Word);
        if (round === 'round2' && r2Word) void playWordAudio(r2Word);
        if (round === 'round3' && r3Word)
          void playAudio(r3Word.audio_example, r3Word.example_zh, r3Speed);
        return;
      }

      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA') return;

      if (e.key === 'Enter') {
        if (round === 'round1') {
          e.preventDefault();
          handleR1Next();
        } else if (round === 'summary') {
          e.preventDefault();
          handleStartNextBatch();
        }
      } else if (e.code === 'Space' && round === 'round1' && r1Word) {
        e.preventDefault();
        void playWordAudio(r1Word);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [
    modalOpen,
    round,
    r1Word,
    r2Word,
    r3Word,
    r3Speed,
    handleR1Next,
    handleStartNextBatch,
  ]);

  const lessonReportedRef = useRef(false);
  useEffect(() => {
    if (!lessonCompleted) {
      lessonReportedRef.current = false;
      return;
    }
    void markLessonCompletedToday();
    if (!lessonReportedRef.current) {
      lessonReportedRef.current = true;
      onLessonCompleted?.();
    }
  }, [lessonCompleted, onLessonCompleted]);

  if (words.length === 0) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center">
        <p className="text-base font-bold text-[#7C6E66]">
          Không có từ vựng nào trong bài học hiện tại.
        </p>
      </div>
    );
  }

  if (lessonCompleted) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center space-y-4">
        <Sparkles className="w-10 h-10 mx-auto text-[#2E9E5B]" />
        <h2 className="text-2xl font-extrabold text-[#3E322C]">
          Hoàn thành xuất sắc {selectedLevel === 'all' ? 'lượt học' : `HSK ${selectedLevel} · Bài ${activeLessonNumber}`}!
        </h2>
        <p className="text-sm font-semibold text-[#7C6E66]">
          Toàn bộ {words.length} từ đã được tự động lưu lịch ôn tập SRS.
        </p>
        <div className="flex items-center justify-center gap-3 flex-wrap">
          {nextQuestSuggestion && onGoToSubTab ? (
            <button
              type="button"
              onClick={() => onGoToSubTab(nextQuestSuggestion.tab)}
              className="px-6 py-2.5 rounded-full bg-[#FFF3B0] hover:bg-[#FCEB8A] border border-[#E5C95C] text-sm font-extrabold text-[#7A5600] cursor-pointer shadow-2xs"
            >
              Luyện tiếp: {nextQuestSuggestion.label} →
            </button>
          ) : onGoToOverview ? (
            <button
              type="button"
              onClick={onGoToOverview}
              className="px-6 py-2.5 rounded-full bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-sm font-extrabold text-[#1D4E78] cursor-pointer shadow-2xs"
            >
              Về Tổng quan →
            </button>
          ) : null}
          {selectedLevel !== 'all' &&
            lessons.some(
              (l) => !l.is_stage_review && l.lesson_number === activeLessonNumber + 1
            ) && (
              <button
                type="button"
                onClick={() => onSelectLesson(activeLessonNumber + 1, false)}
                className="px-6 py-2.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-sm font-extrabold text-[#1B4332] cursor-pointer"
              >
                Sang Bài {activeLessonNumber + 1} →
              </button>
            )}
          <button
            type="button"
            onClick={() => {
              setBatchIdx(0);
              setR1Idx(0);
              setRound('round1');
              setLessonCompleted(false);
            }}
            className="px-5 py-2.5 rounded-full bg-[#FFFBF5] hover:bg-[#F3EBE1] border border-[#EDE2D3] text-sm font-extrabold text-[#5C4E46] cursor-pointer"
          >
            Học lại từ đầu
          </button>
        </div>
      </div>
    );
  }

  const activeLessonObj = lessons.find(
    (l) => l.lesson_number === activeLessonNumber && l.is_stage_review === activeStageReview
  );

  return (
    <div className="flex-1 flex flex-col justify-center space-y-3 lg:space-y-4 min-w-0 my-auto">
      {/* Compact Stepper Header */}
      <div className="rounded-2xl bg-white border border-[#EDE2D3] px-4 py-2.5 flex flex-wrap items-center justify-between gap-2 shadow-2xs">
        <div className="flex flex-wrap items-center gap-2">
          {selectedLevel !== 'all' && (
            <button
              type="button"
              onClick={() => setShowLessonBar((v) => !v)}
              className="px-2.5 py-0.5 rounded-full bg-[#FFE8CC] hover:bg-[#FADAB2] border border-[#F3C998] text-xs font-extrabold text-[#7C3D12] cursor-pointer"
            >
              HSK {selectedLevel} · {activeLessonObj?.title ?? `Bài ${activeLessonNumber}`}
            </button>
          )}
          <span className="px-2.5 py-0.5 rounded-full bg-[#CFE8FF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78]">
            Lô {batchIdx + 1}/{totalBatches} ({currentBatch.length} từ)
          </span>
          <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full bg-[#FFF3B0] border border-[#EED874] text-xs font-extrabold text-[#854D0E]">
            <Flame className="w-3 h-3" />x{combo}
          </span>
        </div>

        {/* 3-Round Stepper */}
        <div className="flex flex-wrap items-center gap-1.5 text-[11px] font-extrabold">
          <span
            className={`px-2.5 py-1 rounded-full border ${
              round === 'round1'
                ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
                : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#8C7B70]'
            }`}
          >
            ① Nạp {currentBatch.length} từ
          </span>
          <span className="text-[#C2B5A7]">→</span>
          <span
            className={`px-2.5 py-1 rounded-full border ${
              round === 'round2'
                ? 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]'
                : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#8C7B70]'
            }`}
          >
            ② Gõ kiểm tra
          </span>
          <span className="text-[#C2B5A7]">→</span>
          <span
            className={`px-2.5 py-1 rounded-full border ${
              round === 'round3'
                ? 'bg-[#E9D8FD] border-[#C9A9F2] text-[#4C1D95]'
                : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#8C7B70]'
            }`}
          >
            ③ Nghe chép
          </span>
        </div>
      </div>

      {showLessonBar && lessons.length > 0 && (
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-2.5 flex flex-wrap gap-1.5 max-h-28 overflow-y-auto">
          {lessons.map((l) => {
            const active =
              l.lesson_number === activeLessonNumber &&
              l.is_stage_review === activeStageReview;
            return (
              <button
                key={`${l.is_stage_review ? 's' : 'l'}-${l.lesson_number}`}
                type="button"
                onClick={() => {
                  onSelectLesson(l.lesson_number, l.is_stage_review);
                  setShowLessonBar(false);
                }}
                className={`px-2.5 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer ${
                  active
                    ? 'bg-[#CFE8FF] border-[#4A90E2] text-[#1D4E78]'
                    : l.is_completed
                    ? 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]'
                    : l.is_stage_review
                    ? 'bg-[#FFF9D6] border-[#EED874] text-[#7A5600]'
                    : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#5C4E46]'
                }`}
              >
                {l.is_completed ? '✓ ' : ''}
                {l.title}
              </button>
            );
          })}
        </div>
      )}

      {/* === ROUND 1: NẠP NHANH 5 TỪ === */}
      {round === 'round1' && r1Word && (
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 lg:p-6 shadow-xs space-y-3 lg:space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2 flex-wrap">
              <span className="px-2.5 py-0.5 rounded-full bg-[#FFD6E0] border border-[#F6ADC0] text-xs font-extrabold text-[#7D223D]">
                HSK {r1Word.hsk_level}
              </span>
              {r1Word.is_carryover && (
                <span className="px-2.5 py-0.5 rounded-full bg-[#FFE8CC] border border-[#F59E0B] text-xs font-extrabold text-[#9A4E00]">
                  Từ lô trước cần củng cố
                </span>
              )}
              {r1Word.is_review_from_lower_level && !r1Word.is_carryover && (
                <span className="px-2.5 py-0.5 rounded-full bg-[#E9D8FD] border border-[#C9A9F2] text-xs font-extrabold text-[#4C1D95]">
                  Ôn lại · HSK {r1Word.hsk_level}
                </span>
              )}
              <span className="text-xs font-bold text-[#7C6E66]">
                Thẻ {r1Idx + 1} / {currentBatch.length}
              </span>
            </div>

            <button
              type="button"
              onClick={() =>
                void playWordAudio(r1Word).then((r) => r.warning && setAudioWarning(r.warning))
              }
              className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full bg-[#FFF3E3] hover:bg-[#FFE8CC] border border-[#F3C998] text-xs font-extrabold text-[#8C5828] cursor-pointer"
            >
              <Volume2 className="w-4 h-4" />
              Phát âm (Space)
            </button>
          </div>

          {audioWarning && (
            <div className="rounded-xl bg-[#FFF3B0] border border-[#EED874] px-3 py-1.5 text-xs font-extrabold text-[#8A6200]">
              {audioWarning}
            </div>
          )}

          {/* 1. Từ mới */}
          <div className="pb-2.5 border-b border-[#F2E9DD] space-y-1">
            <div className="flex flex-wrap items-center gap-1 font-hanzi text-[clamp(2rem,4.5vw,3.5rem)] font-bold leading-normal text-[#3E322C]">
              {Array.from(r1Word.hanzi).map((ch, idx) => (
                <button
                  key={`${ch}-${idx}`}
                  type="button"
                  onClick={() => onSelectCharacter(ch, r1Word.id)}
                  title="Bấm để xem họ hàng chữ này"
                  className="px-1.5 py-0.5 rounded-xl border border-transparent hover:bg-[#FFD6E0]/60 hover:border-[#F6ADC0] transition cursor-pointer"
                >
                  {ch}
                </button>
              ))}
            </div>
            <div className="flex flex-wrap items-baseline gap-3">
              <span className="text-lg font-extrabold text-[#3E322C]">{r1Word.meaning_vi}</span>
              {r1Word.han_viet && (
                <span className="text-xs font-bold text-[#7C6E66]">
                  Hán-Việt: <span className="text-[#B83B5E] uppercase">{r1Word.han_viet}</span>
                </span>
              )}
            </div>
          </div>

          {/* 2. Pinyin + 3. Cách dùng */}
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-12 gap-3 lg:gap-4">
            <div className="lg:col-span-5 min-w-0 rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] px-3.5 py-2.5 flex flex-wrap items-center gap-2">
              <span className="text-[11px] font-semibold uppercase tracking-wide text-[#8C7B70]">
                Pinyin:
              </span>
              <TonePinyin pinyin={r1Word.pinyin} className="text-[clamp(1rem,1.6vw,1.35rem)] font-medium" />
              {r1Word.pinyin_tone_num && (
                <span className="px-2 py-0.5 rounded-full bg-white border border-[#EDE2D3] text-[10px] font-bold text-[#7C6E66]">
                  {r1Word.pinyin_tone_num}
                </span>
              )}
            </div>

            <div className="lg:col-span-7 min-w-0 rounded-xl bg-[#F7FCF8] border border-[#D8F3DC] px-3.5 py-2.5 space-y-1">
              <div className="flex flex-wrap items-center gap-1.5">
                {r1Word.part_of_speech && (
                  <span className="px-2 py-0.5 rounded-full bg-[#D8F3DC] text-[10px] font-extrabold text-[#1B4332]">
                    {r1Word.part_of_speech}
                  </span>
                )}
                {r1Word.measure_word && (
                  <span className="px-2 py-0.5 rounded-full bg-[#FFD6E0] text-[10px] font-extrabold text-[#7D223D]">
                    Lượng từ: {r1Word.measure_word}
                  </span>
                )}
              </div>
              <p className="text-xs font-semibold text-[#3E322C] break-words">
                {r1Word.usage_note || 'Ghi nhớ nghĩa và thanh điệu chuẩn.'}
              </p>
              {getPronunciationNotes(r1Word)[0] && (
                <div className="text-[11px] font-bold text-[#1B4332]">
                  🔊 {getPronunciationNotes(r1Word)[0]}
                </div>
              )}
            </div>
          </div>

          {/* Confusable Warning Pill (Round 1) */}
          {activeConfusables.length > 0 && (
            <div className="rounded-xl bg-[#FFF3B0]/70 border border-[#EED874] px-3.5 py-2 flex flex-wrap items-center justify-between gap-2">
              <div className="min-w-0 flex-1 text-xs font-extrabold text-[#7A5600] break-words">
                {activeConfusables[0].pair_type === 'han_viet_trap' ? (
                  <>
                    ⚠️ Bẫy Hán-Việt: <span className="font-hanzi">{activeConfusables[0].title}</span> —{' '}
                    {activeConfusables[0].items[0]?.meaning_vi}
                  </>
                ) : (
                  <>
                    ⚠️ Dễ nhầm với:{' '}
                    {activeConfusables[0].items
                      .filter((it) => it.hanzi.split('(')[0].trim() !== r1Word.hanzi)
                      .map((it) => `${it.hanzi} (${it.pinyin} — ${it.meaning_vi})`)
                      .join(' / ')}
                  </>
                )}
              </div>
              <button
                type="button"
                onClick={() => setCompareModalPair(activeConfusables[0])}
                className="px-3 py-1 rounded-full bg-white hover:bg-[#FFFBF5] border border-[#E5C95C] text-[11px] font-extrabold text-[#7A5600] cursor-pointer shrink-0"
              >
                So sánh nhanh
              </button>
            </div>
          )}

          {/* 4. Ví dụ */}
          <div className="rounded-xl bg-[#FFF7EC] border border-[#F5E0C3] px-3.5 py-2.5 flex flex-wrap items-center justify-between gap-2">
            <div className="min-w-0 flex-1 space-y-0.5">
              <div className="font-hanzi text-base font-bold text-[#3E322C] break-words">
                {r1Word.example_zh || 'Chưa có câu ví dụ.'}
              </div>
              {r1Word.example_vi && (
                <div className="text-xs font-semibold text-[#5C4E46]">{r1Word.example_vi}</div>
              )}
            </div>
            {r1Word.example_zh && (
              <button
                type="button"
                onClick={() => void playAudio(r1Word.audio_example, r1Word.example_zh)}
                className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-full bg-white border border-[#F3C998] text-xs font-bold text-[#8C5828] cursor-pointer shrink-0"
              >
                <Volume2 className="w-3.5 h-3.5" />
                Nghe câu
              </button>
            )}
          </div>

          <div className="flex justify-end pt-1">
            <button
              type="button"
              onClick={handleR1Next}
              className="inline-flex items-center gap-1.5 px-6 py-2.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-sm font-extrabold text-[#1B4332] cursor-pointer shadow-2xs"
            >
              {r1Idx + 1 < currentBatch.length ? 'Tiếp tục (Enter)' : 'Sang Vòng ② Gõ kiểm tra (Enter)'}
              <ChevronRight className="w-4 h-4" />
            </button>
          </div>
        </div>
      )}

      {/* === ROUND 2: XÁO TRỘN GÕ KIỂM TRA === */}
      {round === 'round2' && r2Word && (
        <div
          className={`rounded-2xl border-2 p-5 shadow-xs space-y-4 transition-colors ${
            r2Feedback === 'correct'
              ? 'bg-[#F0FBF3] border-[#52B788]'
              : r2Feedback === 'wrong'
              ? 'bg-[#FFF5F7] border-[#E63946]'
              : 'bg-white border-[#EDE2D3]'
          }`}
        >
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2 flex-wrap">
              <span className="px-2.5 py-0.5 rounded-full bg-[#CFE8FF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78]">
                Vòng ② · Câu {r2Idx + 1}/{r2Queue.length} (đã xáo trộn)
              </span>
              <button
                type="button"
                onClick={() => void playWordAudio(r2Word)}
                className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-[#FFF3E3] border border-[#F3C998] text-xs font-bold text-[#8C5828] cursor-pointer"
              >
                <Volume2 className="w-3.5 h-3.5" /> Nghe
              </button>
            </div>

            <div className="flex items-center gap-1.5">
              <button
                type="button"
                onClick={() => setR2Style('hanzi_only')}
                className={`px-3 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer ${
                  r2Style === 'hanzi_only'
                    ? 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]'
                    : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#7C6E66]'
                }`}
              >
                Gõ chữ Hán
              </button>
              <button
                type="button"
                onClick={() => setR2Style('mixed_hanzi_vi')}
                className={`px-3 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer ${
                  r2Style === 'mixed_hanzi_vi'
                    ? 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7A1C35]'
                    : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#7C6E66]'
                }`}
              >
                Xen kẽ Hán / Nghĩa Việt
              </button>
            </div>
          </div>

          <div className="text-center py-2 space-y-1.5">
            {r2ExpectVi ? (
              <>
                <div className="text-xs font-bold text-[#7C6E66] uppercase">
                  Gõ nghĩa tiếng Việt của từ sau:
                </div>
                <div className="font-hanzi text-4xl font-bold text-[#3E322C]">
                  {r2Word.hanzi}
                </div>
              </>
            ) : (
              <>
                <div className="text-xs font-bold text-[#7C6E66] uppercase">
                  Gõ chữ Hán tương ứng bằng bộ gõ Pinyin:
                </div>
                <div className="text-2xl font-extrabold text-[#3E322C]">
                  {r2Word.meaning_vi}
                </div>
                {r2Word.han_viet && (
                  <div className="text-xs font-bold text-[#8C7A6B]">
                    Hán-Việt: {r2Word.han_viet}
                  </div>
                )}
              </>
            )}

            {r2HintShown && (
              <div className="pt-1">
                <TonePinyin pinyin={r2Word.pinyin} className="text-base font-medium" />
              </div>
            )}
          </div>

          {r2Feedback === 'correct' && (
            <div className="text-center text-xs font-extrabold text-[#1B4332]">
              <CheckCircle2 className="w-4 h-4 inline mr-1 text-[#2E9E5B]" />
              Chính xác! +2 lá tre 🎋
            </div>
          )}
          {r2Feedback === 'wrong' && (
            <div className="text-center space-y-1.5">
              <div className="text-xs font-extrabold text-[#9B2226]">
                <XCircle className="w-4 h-4 inline mr-1" />
                Chưa đúng! Đáp án:{' '}
                <span className="font-hanzi text-sm">
                  {r2ExpectVi ? r2Word.meaning_vi : r2Word.hanzi}
                </span>{' '}
                — hãy gõ lại cho nhớ nhé!
              </div>
              {confusedTypedMatch && (
                <div className="inline-flex flex-wrap items-center justify-center gap-2 px-3 py-1 rounded-full bg-[#FFF3B0] border border-[#EED874] text-xs font-extrabold text-[#7A5600]">
                  <span>
                    Bạn đang gõ nhầm sang từ đồng âm/gần nghĩa{' '}
                    <span className="font-hanzi text-sm">{confusedTypedMatch.word}</span>
                  </span>
                  <button
                    type="button"
                    onClick={() => setCompareModalPair(confusedTypedMatch.pair)}
                    className="px-2.5 py-0.5 rounded-full bg-white border border-[#E5C95C] text-[11px] font-extrabold cursor-pointer"
                  >
                    So sánh
                  </button>
                </div>
              )}
            </div>
          )}

          <div className="w-full max-w-2xl mx-auto flex flex-wrap items-center gap-2">
            <input
              ref={r2InputRef}
              type="text"
              value={r2Input}
              onChange={(e) => {
                setR2Input(e.target.value);
                if (r2Feedback === 'wrong') setR2Feedback('idle');
              }}
              onCompositionStart={() => {
                r2ComposingRef.current = true;
              }}
              onCompositionEnd={() => {
                r2ComposingRef.current = false;
              }}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  if (r2ComposingRef.current || e.nativeEvent.isComposing) return;
                  e.preventDefault();
                  void handleR2Submit();
                }
              }}
              placeholder={
                r2ExpectVi ? 'Nhập nghĩa tiếng Việt...' : 'Gõ chữ Hán rồi nhấn Enter...'
              }
              className="flex-1 min-w-[220px] px-4 py-3 rounded-2xl border border-[#D9CCBE] bg-white font-hanzi text-xl font-bold text-[#3E322C] focus:outline-none focus:border-[#4A90E2]"
            />
            <button
              type="button"
              onClick={() => void handleR2Submit()}
              className="px-5 py-3 rounded-2xl bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer"
            >
              Kiểm tra
            </button>
            <button
              type="button"
              onClick={() => {
                setR2HintShown(true);
                setMetrics((prev) => ({
                  ...prev,
                  [r2Word.id]: {
                    ...(prev[r2Word.id] ?? {
                      wrongAttempts: 0,
                      usedHint: false,
                      skipped: false,
                      dictationOk: true,
                    }),
                    usedHint: true,
                  },
                }));
              }}
              className="inline-flex items-center gap-1 px-3 py-3 rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3] text-xs font-bold text-[#5C4E46] cursor-pointer"
            >
              <Eye className="w-3.5 h-3.5" /> Gợi ý
            </button>
            <button
              type="button"
              onClick={handleR2Skip}
              className="inline-flex items-center gap-1 px-3 py-3 rounded-2xl bg-[#FFF3B0] border border-[#EED874] text-xs font-bold text-[#7A5600] cursor-pointer"
            >
              <SkipForward className="w-3.5 h-3.5" /> Bỏ qua
            </button>
          </div>
        </div>
      )}

      {/* === ROUND 3: NGHE CHÉP CHÍNH TẢ (2–3 CÂU) === */}
      {round === 'round3' && r3Word && (
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 shadow-xs space-y-3.5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <span className="px-3 py-0.5 rounded-full bg-[#E9D8FD] border border-[#C9A9F2] text-xs font-extrabold text-[#4C1D95]">
              Vòng ③ Nghe chép · Câu {r3Idx + 1}/{r3Items.length}
              {isAdvancedCloze ? ' (Điền cụm từ khuyết)' : ' (Chép cả câu)'}
            </span>

            <div className="flex items-center gap-1.5">
              <button
                type="button"
                onClick={() => setR3Speed(0.75)}
                className={`px-2.5 py-1 rounded-full border text-xs font-extrabold cursor-pointer ${
                  r3Speed === 0.75
                    ? 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]'
                    : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#7C6E66]'
                }`}
              >
                0.75x
              </button>
              <button
                type="button"
                onClick={() => setR3Speed(1.0)}
                className={`px-2.5 py-1 rounded-full border text-xs font-extrabold cursor-pointer ${
                  r3Speed === 1.0
                    ? 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]'
                    : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#7C6E66]'
                }`}
              >
                1.0x
              </button>
              <button
                type="button"
                onClick={() => void playAudio(r3Word.audio_example, r3Word.example_zh, r3Speed)}
                className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#FFE8CC] border border-[#F3C998] text-xs font-extrabold text-[#8C5828] cursor-pointer"
              >
                <Headphones className="w-3.5 h-3.5" /> Nghe lại
              </button>
            </div>
          </div>

          {isAdvancedCloze && !r3Graded && (
            <div className="rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] p-3 text-center space-y-1">
              <div className="font-hanzi text-lg font-bold text-[#3E322C]">
                {r3Word.example_zh.replace(r3Word.hanzi, ' ______ ')}
              </div>
              <div className="text-xs font-semibold text-[#7C6E66]">{r3Word.example_vi}</div>
            </div>
          )}

          <div className="w-full max-w-2xl mx-auto flex flex-wrap items-center gap-2">
            <input
              ref={r3InputRef}
              type="text"
              value={r3Input}
              onChange={(e) => setR3Input(e.target.value)}
              onCompositionStart={() => {
                r3ComposingRef.current = true;
              }}
              onCompositionEnd={() => {
                r3ComposingRef.current = false;
              }}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  if (r3ComposingRef.current || e.nativeEvent.isComposing) return;
                  e.preventDefault();
                  if (r3Graded) {
                    handleR3Next();
                  } else {
                    void handleR3Grade();
                  }
                }
              }}
              placeholder={
                isAdvancedCloze
                  ? 'Nghe và gõ từ/cụm từ còn thiếu...'
                  : 'Nghe và chép lại cả câu bằng bộ gõ Pinyin...'
              }
              className="flex-1 min-w-[220px] px-4 py-3 rounded-2xl border-2 border-[#E9D8FD] bg-[#FFFDF9] font-hanzi text-xl font-bold text-[#3E322C] focus:outline-none focus:border-[#9B72CF]"
            />
            {!r3Graded ? (
              <button
                type="button"
                onClick={() => void handleR3Grade()}
                className="px-5 py-3 rounded-2xl bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#A7DFB2] text-sm font-extrabold text-[#1B4332] cursor-pointer"
              >
                Kiểm tra (Enter)
              </button>
            ) : (
              <button
                type="button"
                onClick={handleR3Next}
                className="px-5 py-3 rounded-2xl bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-sm font-extrabold text-[#1D4E78] cursor-pointer"
              >
                {r3Idx + 1 < r3Items.length ? 'Câu tiếp (Enter)' : 'Xem tổng kết lô (Enter)'}
              </button>
            )}
          </div>

          {r3Graded && (
            <div className="rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] p-3.5 space-y-2">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <span
                  className={`px-3 py-0.5 rounded-full text-xs font-extrabold ${
                    r3Graded.accuracy >= 90
                      ? 'bg-[#D8F3DC] text-[#1B4332]'
                      : r3Graded.accuracy >= 80
                      ? 'bg-[#FFF3B0] text-[#7A5600]'
                      : 'bg-[#FFD6E0] text-[#7A1C35]'
                  }`}
                >
                  Độ chính xác: {r3Graded.accuracy}% {r3Graded.accuracy >= 90 ? '• +3 lá tre 🎋' : ''}
                </span>
              </div>
              <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
                <div className="bg-white rounded-lg border border-[#EDE2D3] p-2.5 flex flex-wrap gap-1 font-hanzi text-base font-bold">
                  {r3Graded.userTokens.map((t, idx) => (
                    <span
                      key={idx}
                      className={`px-1 rounded ${
                        t.status === 'match'
                          ? 'bg-[#D8F3DC] text-[#1B4332]'
                          : 'bg-[#FFD6E0] text-[#9B2226] line-through'
                      }`}
                    >
                      {t.char}
                    </span>
                  ))}
                </div>
                <div className="bg-white rounded-lg border border-[#EDE2D3] p-2.5 flex flex-wrap gap-1 font-hanzi text-base font-bold">
                  {r3Graded.targetTokens.map((t, idx) => (
                    <span
                      key={idx}
                      className={`px-1 rounded ${
                        t.status === 'match'
                          ? 'bg-[#D8F3DC] text-[#1B4332]'
                          : 'bg-[#FFF3B0] text-[#7A5600]'
                      }`}
                    >
                      {t.char}
                    </span>
                  ))}
                </div>
              </div>
              <div className="text-xs font-semibold text-[#5C4E46]">
                <TonePinyin pinyin={r3Word.example_pinyin} className="text-sm font-medium" /> —{' '}
                {r3Word.example_vi}
              </div>
            </div>
          )}
        </div>
      )}

      {/* === MINI EXERCISE #1: FAST 5-PAIR MATCHING === */}
      {round === 'match_pairs' && (
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 sm:p-5 shadow-xs space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <span className="px-2.5 py-0.5 rounded-full bg-[#FFF3B0] border border-[#EED874] text-[11px] font-extrabold text-[#7A5600]">
                Đổi nhịp • Ghép đôi siêu tốc
              </span>
              <h3 className="text-sm sm:text-base font-extrabold text-[#3E322C] mt-1">
                Chọn 1 chữ Hán bên trái và 1 nghĩa tiếng Việt tương ứng bên phải ({matchedIds.length}/{currentBatch.length})
              </h3>
            </div>
            <span className="text-xs font-bold text-[#7C6E66]">
              Hoàn thành nhận +2 lá tre
            </span>
          </div>

          <div className="grid grid-cols-2 gap-4 max-w-2xl mx-auto">
            <div className="space-y-2">
              {matchLeft.map((w) => {
                const isDone = matchedIds.includes(w.id);
                const isSel = selectedLeftId === w.id;
                const isErr = wrongPairFlash && isSel;
                const showPy = w.hsk_level === '1' || w.hsk_level === '2';
                return (
                  <button
                    key={`l-${w.id}`}
                    type="button"
                    disabled={isDone}
                    onClick={() => handleSelectPair('left', w.id)}
                    className={`w-full rounded-2xl border px-3 py-2.5 text-center transition ${
                      isDone
                        ? 'bg-[#D8F3DC]/60 border-[#8AD39B] text-[#1B4332] opacity-55 cursor-default'
                        : isErr
                        ? 'bg-[#FFD6E0] border-[#E63946] text-[#9D174D] animate-pulse'
                        : isSel
                        ? 'bg-[#CFE8FF] border-[#4A90E2] text-[#1D4E78] ring-2 ring-[#4A90E2]/30 cursor-pointer'
                        : 'bg-[#FFFBF5] hover:bg-[#FFF3B0]/60 border-[#EDE2D3] text-[#3E322C] cursor-pointer'
                    }`}
                  >
                    <div className="font-hanzi text-lg font-extrabold">{w.hanzi}</div>
                    {showPy && (
                      <div className="text-[11px] font-semibold text-[#5C4E46]">
                        {w.pinyin}
                      </div>
                    )}
                  </button>
                );
              })}
            </div>

            <div className="space-y-2">
              {matchRight.map((w) => {
                const isDone = matchedIds.includes(w.id);
                const isSel = selectedRightId === w.id;
                const isErr = wrongPairFlash && isSel;
                return (
                  <button
                    key={`r-${w.id}`}
                    type="button"
                    disabled={isDone}
                    onClick={() => handleSelectPair('right', w.id)}
                    className={`w-full min-h-[52px] rounded-2xl border px-3 py-2.5 text-center text-xs sm:text-sm font-bold flex items-center justify-center transition ${
                      isDone
                        ? 'bg-[#D8F3DC]/60 border-[#8AD39B] text-[#1B4332] opacity-55 cursor-default'
                        : isErr
                        ? 'bg-[#FFD6E0] border-[#E63946] text-[#9D174D] animate-pulse'
                        : isSel
                        ? 'bg-[#CFE8FF] border-[#4A90E2] text-[#1D4E78] ring-2 ring-[#4A90E2]/30 cursor-pointer'
                        : 'bg-[#FFFBF5] hover:bg-[#FFF3B0]/60 border-[#EDE2D3] text-[#3E322C] cursor-pointer'
                    }`}
                  >
                    <span className="line-clamp-2">{w.meaning_vi}</span>
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* === MINI EXERCISE #2: MINI SENTENCE ASSEMBLE === */}
      {round === 'sentence_assemble' && assembleWord && (
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 sm:p-5 shadow-xs space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <span className="px-2.5 py-0.5 rounded-full bg-[#E9D8FD] border border-[#C9A9F2] text-[11px] font-extrabold text-[#4C1D95]">
                Đổi nhịp • Ghép câu ví dụ mini
              </span>
              <h3 className="text-sm sm:text-base font-extrabold text-[#3E322C] mt-1">
                {assembleWord.example_vi}
              </h3>
            </div>

            <div className="flex items-center gap-1.5">
              <div className="inline-flex rounded-full bg-[#FFFBF5] border border-[#EDE2D3] p-0.5 text-[11px] font-extrabold">
                <button
                  type="button"
                  onClick={() => setAssembleSpeed(0.75)}
                  className={`px-2 py-0.5 rounded-full cursor-pointer ${
                    assembleSpeed === 0.75 ? 'bg-[#FFE8CC] text-[#7C3D12]' : 'text-[#7C6E66]'
                  }`}
                >
                  0.75x
                </button>
                <button
                  type="button"
                  onClick={() => setAssembleSpeed(1.0)}
                  className={`px-2 py-0.5 rounded-full cursor-pointer ${
                    assembleSpeed === 1.0 ? 'bg-[#FFE8CC] text-[#7C3D12]' : 'text-[#7C6E66]'
                  }`}
                >
                  1.0x
                </button>
              </div>
              <button
                type="button"
                onClick={() =>
                  void playAudio(assembleWord.audio_example, assembleWord.example_zh, assembleSpeed)
                }
                className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full bg-[#CFE8FF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer"
              >
                <Volume2 className="w-3.5 h-3.5" /> Nghe
              </button>
            </div>
          </div>

          <div className="min-h-[58px] rounded-2xl bg-[#FFFBF5] border-2 border-dashed border-[#DFD2C3] p-3 flex flex-wrap items-center gap-2">
            {assemblePicked.length === 0 ? (
              <span className="text-xs font-semibold text-[#8C7B70]">
                Bấm các mảnh cụm từ bên dưới theo đúng trật tự câu...
              </span>
            ) : (
              assemblePicked.map((p) => (
                <button
                  key={`pick-${p.id}`}
                  type="button"
                  disabled={assembleResult !== 'idle'}
                  onClick={() => {
                    setAssemblePicked((prev) => prev.filter((x) => x.id !== p.id));
                    setAssembleBank((prev) => [...prev, p]);
                  }}
                  className="px-3.5 py-1.5 rounded-xl bg-[#CFE8FF] border border-[#9CCBFF] font-hanzi text-base font-bold text-[#1D4E78] cursor-pointer"
                >
                  {p.text}
                </button>
              ))
            )}
          </div>

          <div className="flex flex-wrap gap-2">
            {assembleBank.map((p) => (
              <button
                key={`bank-${p.id}`}
                type="button"
                disabled={assembleResult !== 'idle'}
                onClick={() => {
                  setAssembleBank((prev) => prev.filter((x) => x.id !== p.id));
                  setAssemblePicked((prev) => [...prev, p]);
                }}
                className="px-3.5 py-1.5 rounded-xl bg-white hover:bg-[#FFF3B0]/70 border border-[#EDE2D3] font-hanzi text-base font-bold text-[#3E322C] cursor-pointer shadow-2xs"
              >
                {p.text}
              </button>
            ))}
          </div>

          {assembleResult !== 'idle' && (
            <div
              className={`rounded-2xl border p-3 text-xs space-y-1 ${
                assembleResult === 'correct'
                  ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
                  : 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7A1C35]'
              }`}
            >
              <div className="font-extrabold">
                {assembleResult === 'correct'
                  ? 'Chính xác! +2 lá tre'
                  : 'Chưa đúng trật tự — Câu chuẩn:'}
              </div>
              <div className="font-hanzi text-base font-bold text-[#3E322C]">
                {assembleWord.example_zh}
              </div>
              <TonePinyin pinyin={assembleWord.example_pinyin} className="text-xs font-medium" />
            </div>
          )}

          <div className="flex justify-end gap-2">
            {assembleResult === 'idle' ? (
              <button
                type="button"
                disabled={assemblePicked.length === 0}
                onClick={handleCheckAssemble}
                className="px-5 py-2 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-xs font-extrabold cursor-pointer disabled:opacity-45"
              >
                Kiểm tra
              </button>
            ) : (
              <button
                type="button"
                onClick={() => setRound('summary')}
                className="px-5 py-2 rounded-full bg-[#3E322C] text-white text-xs font-extrabold cursor-pointer"
              >
                Hoàn tất lô →
              </button>
            )}
          </div>
        </div>
      )}

      {/* === AUTO-SRS BATCH SUMMARY === */}
      {round === 'summary' && (
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 shadow-xs space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h2 className="text-lg font-extrabold text-[#3E322C]">
                Tổng kết Lô {batchIdx + 1}/{totalBatches} (Đã tự động lưu SRS)
              </h2>
              <p className="text-xs font-semibold text-[#7C6E66]">
                Hệ thống tự xếp hạng dựa trên số lần gõ sai, gợi ý và nghe chép của bạn.
              </p>
            </div>
            <button
              type="button"
              onClick={handleStartNextBatch}
              className="inline-flex items-center gap-1.5 px-5 py-2.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-xs font-extrabold text-[#1B4332] cursor-pointer shadow-2xs"
            >
              {batchIdx + 1 < totalBatches
                ? 'Bắt đầu Lô tiếp theo (Enter)'
                : 'Hoàn thành bài học (Enter)'}
              <ChevronRight className="w-4 h-4" />
            </button>
          </div>

          <div className="divide-y divide-[#F3EBE1] rounded-2xl border border-[#EDE2D3] overflow-hidden">
            {currentBatch.map((w) => {
              const rating = autoRatings[w.id] ?? 'good';
              const badge = RATING_BADGE[rating];
              return (
                <div
                  key={w.id}
                  className="px-3.5 py-2.5 bg-[#FFFDF9] flex flex-wrap items-center justify-between gap-2"
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    <span className="font-hanzi text-xl font-bold text-[#3E322C]">{w.hanzi}</span>
                    <TonePinyin pinyin={w.pinyin} className="text-xs font-semibold" />
                    <span className="text-xs font-bold text-[#5C4E46] truncate">
                      — {w.meaning_vi}
                    </span>
                  </div>

                  <div className="flex items-center gap-2 shrink-0">
                    <span
                      className={`px-3 py-0.5 rounded-full border text-xs font-extrabold ${badge.cls}`}
                    >
                      {badge.label}
                    </span>
                    <button
                      type="button"
                      onClick={() => {
                        const nextIdx =
                          (RATING_CYCLE.indexOf(rating) + 1) % RATING_CYCLE.length;
                        const nextRating = RATING_CYCLE[nextIdx];
                        setAutoRatings((prev) => ({ ...prev, [w.id]: nextRating }));
                        void onRateWord(w.id, nextRating);
                      }}
                      className="px-2.5 py-0.5 rounded-full bg-white hover:bg-[#FBF4E9] border border-[#EDE2D3] text-[11px] font-bold text-[#7C6E66] cursor-pointer"
                      title="Bấm để đổi trạng thái SRS"
                    >
                      Chỉnh tay
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      )}

      <ConfusableCompareModal
        pair={compareModalPair}
        onClose={() => setCompareModalPair(null)}
      />
    </div>
  );
};
