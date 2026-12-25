import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  CheckCircle2,
  Clock,
  Flame,
  Keyboard,
  MousePointerClick,
  RefreshCw,
  Volume2,
  XCircle,
} from 'lucide-react';
import { getMeasureWordQuiz, recordMeasureQuizResult } from '../api/tauri';
import type { MeasureQuizQuestion } from '../types';
import { playAudio } from '../utils/tts';

interface MeasureQuizViewProps {
  activeLevel: string;
  onLeavesEarned?: () => void;
  onQuizCompleted?: (passed: boolean) => void;
}

interface WrongItem {
  phrase: string;
  correctMw: string;
  nounVi: string;
}

export const MeasureQuizView: React.FC<MeasureQuizViewProps> = ({
  activeLevel,
  onLeavesEarned,
  onQuizCompleted,
}) => {
  const [questions, setQuestions] = useState<MeasureQuizQuestion[]>([]);
  const [loading, setLoading] = useState(true);
  const [idx, setIdx] = useState(0);
  const [inputMode, setInputMode] = useState<'mc' | 'ime'>('mc');
  const [imeVal, setImeVal] = useState('');
  const [timeLeft, setTimeLeft] = useState(10);
  const [answerState, setAnswerState] = useState<{
    chosen: string;
    isCorrect: boolean;
    timedOut?: boolean;
  } | null>(null);

  const [correctCount, setCorrectCount] = useState(0);
  const [combo, setCombo] = useState(0);
  const [maxCombo, setMaxCombo] = useState(0);
  const [wrongList, setWrongList] = useState<WrongItem[]>([]);
  const [finished, setFinished] = useState(false);

  const isComposingRef = useRef(false);
  const imeInputRef = useRef<HTMLInputElement>(null);
  const reportedRef = useRef(false);

  const loadQuiz = useCallback(async () => {
    setLoading(true);
    setFinished(false);
    reportedRef.current = false;
    setIdx(0);
    setCorrectCount(0);
    setCombo(0);
    setMaxCombo(0);
    setWrongList([]);
    setAnswerState(null);
    setImeVal('');
    setTimeLeft(10);
    try {
      const res = await getMeasureWordQuiz(activeLevel, 10);
      setQuestions(res);
    } finally {
      setLoading(false);
    }
  }, [activeLevel]);

  useEffect(() => {
    void loadQuiz();
  }, [loadQuiz]);

  const curQ = questions[idx] ?? null;

  const submitAnswer = useCallback(
    async (chosenRaw: string, timedOut = false) => {
      if (!curQ || answerState !== null) return;
      const chosen = chosenRaw.trim();
      const isCorrect =
        !timedOut && curQ.accepted_answers.some((a) => a === chosen);

      setAnswerState({ chosen, isCorrect, timedOut });

      const nextCombo = isCorrect ? combo + 1 : 0;
      if (isCorrect) {
        setCorrectCount((c) => c + 1);
        setCombo(nextCombo);
        setMaxCombo((m) => Math.max(m, nextCombo));
      } else {
        setCombo(0);
        setWrongList((prev) => [
          ...prev,
          {
            phrase: `${curQ.number_word} ${curQ.accepted_answers[0]} ${curQ.noun_hanzi}`,
            correctMw: curQ.accepted_answers.join(' / '),
            nounVi: curQ.noun_vi,
          },
        ]);
      }

      try {
        const awarded = await recordMeasureQuizResult(
          curQ.word_id,
          isCorrect,
          nextCombo
        );
        if (awarded > 0) {
          onLeavesEarned?.();
        }
      } catch (err) {
        console.error('Failed to record measure quiz:', err);
      }
    },
    [curQ, answerState, combo, onLeavesEarned]
  );

  // 10-second countdown timer per question
  useEffect(() => {
    if (loading || finished || !curQ || answerState !== null) return;
    const timer = setInterval(() => {
      setTimeLeft((t) => {
        if (t <= 1) {
          clearInterval(timer);
          void submitAnswer('', true);
          return 0;
        }
        return t - 1;
      });
    }, 1000);
    return () => clearInterval(timer);
  }, [loading, finished, curQ, answerState, submitAnswer]);

  const goNext = useCallback(() => {
    if (idx + 1 < questions.length) {
      setIdx((i) => i + 1);
      setAnswerState(null);
      setImeVal('');
      setTimeLeft(10);
    } else {
      setFinished(true);
    }
  }, [idx, questions.length]);

  // Keyboard shortcuts: 1-4 for options, Enter for next
  useEffect(() => {
    if (loading || finished || !curQ) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (answerState !== null) {
        if (e.key === 'Enter') {
          e.preventDefault();
          goNext();
        }
        return;
      }
      if (inputMode === 'mc' && ['1', '2', '3', '4'].includes(e.key)) {
        const opt = curQ.options[Number(e.key) - 1];
        if (opt) {
          e.preventDefault();
          void submitAnswer(opt, false);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [loading, finished, curQ, answerState, inputMode, submitAnswer, goNext]);

  useEffect(() => {
    if (inputMode === 'ime' && answerState === null) {
      setTimeout(() => imeInputRef.current?.focus(), 30);
    }
  }, [inputMode, idx, answerState]);

  useEffect(() => {
    if (finished && !reportedRef.current) {
      reportedRef.current = true;
      const passThreshold = Math.ceil(questions.length * 0.7);
      onQuizCompleted?.(correctCount >= passThreshold);
    }
  }, [finished, correctCount, questions.length, onQuizCompleted]);

  if (loading) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
        Đang chuẩn bị bộ câu phản xạ lượng từ...
      </div>
    );
  }

  if (questions.length === 0) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
        Chưa có đủ danh từ kèm lượng từ trong cấp này.
      </div>
    );
  }

  if (finished) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-6 max-w-2xl mx-auto space-y-4 text-center shadow-2xs">
        <h2 className="text-xl font-extrabold text-[#3E322C]">
          Tổng kết Phản xạ lượng từ
        </h2>
        <div className="grid grid-cols-2 gap-3 max-w-sm mx-auto">
          <div className="rounded-2xl bg-[#D8F3DC]/60 border border-[#A7DFB2] p-3">
            <div className="text-xs font-bold text-[#1B4332]">Số câu đúng</div>
            <div className="text-2xl font-extrabold text-[#1B4332]">
              {correctCount}/{questions.length}
            </div>
          </div>
          <div className="rounded-2xl bg-[#FFF3B0]/70 border border-[#EED874] p-3">
            <div className="text-xs font-bold text-[#7A5600]">Combo cao nhất</div>
            <div className="text-2xl font-extrabold text-[#7A5600]">
              x{maxCombo}
            </div>
          </div>
        </div>

        {wrongList.length > 0 && (
          <div className="rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3] p-3.5 text-left space-y-2 max-h-44 overflow-y-auto">
            <div className="text-xs font-extrabold text-[#9D174D]">
              Các cụm cần nhớ thêm (đã lưu vào Từ hay sai):
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
              {wrongList.map((w, i) => (
                <div
                  key={i}
                  className="rounded-xl bg-white border border-[#F6ADC0] px-3 py-1.5 text-xs flex items-center justify-between gap-2"
                >
                  <span className="font-hanzi font-extrabold text-[#3E322C]">
                    {w.phrase}
                  </span>
                  <span className="text-[#7C6E66] font-semibold truncate">
                    {w.nounVi}
                  </span>
                </div>
              ))}
            </div>
          </div>
        )}

        <button
          type="button"
          onClick={() => void loadQuiz()}
          className="inline-flex items-center gap-1.5 px-6 py-2.5 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-sm font-extrabold cursor-pointer shadow-xs"
        >
          <RefreshCw className="w-4 h-4" />
          Chơi lượt mới
        </button>
      </div>
    );
  }

  if (!curQ) return null;

  const showNounPinyin =
    curQ.hsk_level === '1' || curQ.hsk_level === '2' || answerState !== null;
  const fullPhrase = `${curQ.number_word}${curQ.accepted_answers[0]}${curQ.noun_hanzi}`;
  const timerColor =
    timeLeft > 6
      ? 'bg-[#52B788]'
      : timeLeft > 3
      ? 'bg-[#F59E0B]'
      : 'bg-[#E63946]';

  return (
    <div className="max-w-2xl mx-auto space-y-3.5">
      {/* Top Status & Mode Switch */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <span className="px-3 py-1 rounded-full bg-white border border-[#EDE2D3] text-xs font-extrabold text-[#3E322C]">
            Câu {idx + 1}/{questions.length}
          </span>
          <span className="px-2.5 py-1 rounded-full bg-[#CFE8FF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78]">
            HSK {curQ.hsk_level}
          </span>
          {combo > 0 && (
            <span className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-[#FFE8D6] border border-[#F59A6E] text-xs font-extrabold text-[#9A3412]">
              <Flame className="w-3.5 h-3.5" /> Combo x{combo}
            </span>
          )}
        </div>

        <div className="inline-flex rounded-full bg-white border border-[#EDE2D3] p-0.5 text-xs font-extrabold">
          <button
            type="button"
            onClick={() => setInputMode('mc')}
            className={`inline-flex items-center gap-1 px-3 py-1 rounded-full cursor-pointer transition ${
              inputMode === 'mc' ? 'bg-[#D8F3DC] text-[#1B4332]' : 'text-[#7C6E66]'
            }`}
          >
            <MousePointerClick className="w-3.5 h-3.5" /> 4 nút (1–4)
          </button>
          <button
            type="button"
            onClick={() => setInputMode('ime')}
            className={`inline-flex items-center gap-1 px-3 py-1 rounded-full cursor-pointer transition ${
              inputMode === 'ime' ? 'bg-[#CFE8FF] text-[#1D4E78]' : 'text-[#7C6E66]'
            }`}
          >
            <Keyboard className="w-3.5 h-3.5" /> Gõ IME
          </button>
        </div>
      </div>

      {/* 10s Countdown Bar */}
      <div className="space-y-1">
        <div className="flex items-center justify-between text-xs font-extrabold">
          <span className="inline-flex items-center gap-1 text-[#5C4E46]">
            <Clock className="w-3.5 h-3.5" /> Thời gian phản xạ
          </span>
          <span className={timeLeft <= 3 ? 'text-[#E63946]' : 'text-[#3E322C]'}>
            {timeLeft}s
          </span>
        </div>
        <div className="w-full h-2.5 rounded-full bg-[#F3E9DC] overflow-hidden">
          <div
            className={`h-full rounded-full transition-all duration-500 ${timerColor}`}
            style={{ width: `${(timeLeft / 10) * 100}%` }}
          />
        </div>
      </div>

      {/* Main Prompt Card */}
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 text-center space-y-3 shadow-2xs">
        <div className="flex items-center justify-center gap-2 sm:gap-3 flex-wrap font-hanzi text-3xl sm:text-4xl font-extrabold text-[#3E322C]">
          <span>{curQ.number_word}</span>
          <span
            className={`inline-flex items-center justify-center min-w-[60px] px-3 py-1 rounded-2xl border-2 border-dashed ${
              answerState
                ? answerState.isCorrect
                  ? 'bg-[#D8F3DC] border-[#2E9E5B] text-[#1B4332]'
                  : 'bg-[#FFD6E0] border-[#E63946] text-[#9D174D]'
                : 'bg-[#FFF3B0]/70 border-[#E5C95C] text-[#7A5600]'
            }`}
          >
            {answerState ? curQ.accepted_answers[0] : '?'}
          </span>
          <span>{curQ.noun_hanzi}</span>
        </div>

        <div className="space-y-0.5">
          {showNounPinyin && (
            <div className="text-sm font-semibold text-[#5C4E46]">
              {curQ.number_pinyin} · {curQ.noun_pinyin}
            </div>
          )}
          <div className="text-sm font-bold text-[#7C6E66]">{curQ.noun_vi}</div>
        </div>

        {inputMode === 'mc' ? (
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-2.5 pt-2">
            {curQ.options.map((opt, oIdx) => {
              const isCorrectOpt = curQ.accepted_answers.includes(opt);
              const isChosen = answerState?.chosen === opt;
              let btnCls =
                'bg-[#FFFBF5] hover:bg-[#FFF3B0]/70 border-[#EDE2D3] text-[#3E322C] cursor-pointer';
              if (answerState) {
                if (isCorrectOpt) {
                  btnCls = 'bg-[#D8F3DC] border-[#2E9E5B] text-[#1B4332]';
                } else if (isChosen) {
                  btnCls = 'bg-[#FFD6E0] border-[#E63946] text-[#9D174D]';
                } else {
                  btnCls = 'bg-[#F5EFE6] border-[#E2D6C7] text-[#9C8B7E] opacity-70';
                }
              }

              return (
                <button
                  key={opt}
                  type="button"
                  disabled={answerState !== null}
                  onClick={() => void submitAnswer(opt, false)}
                  className={`relative rounded-2xl border-2 py-3 px-2 font-hanzi text-2xl font-extrabold transition ${btnCls}`}
                >
                  <span className="absolute top-1.5 left-2 font-sans text-[10px] font-extrabold opacity-60">
                    {oIdx + 1}
                  </span>
                  {opt}
                </button>
              );
            })}
          </div>
        ) : (
          <div className="pt-2 space-y-2">
            <input
              ref={imeInputRef}
              type="text"
              disabled={answerState !== null}
              value={imeVal}
              onChange={(e) => setImeVal(e.target.value)}
              onCompositionStart={() => {
                isComposingRef.current = true;
              }}
              onCompositionEnd={(e) => {
                isComposingRef.current = false;
                setImeVal(e.currentTarget.value);
              }}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  if (isComposingRef.current || e.nativeEvent.isComposing) return;
                  e.preventDefault();
                  if (answerState) {
                    goNext();
                  } else if (imeVal.trim()) {
                    void submitAnswer(imeVal, false);
                  }
                }
              }}
              placeholder="Gõ lượng từ bằng IME rồi nhấn Enter..."
              className="w-full max-w-xs mx-auto block px-4 py-2.5 rounded-2xl border-2 border-[#CFE8FF] bg-[#FFFBF5] font-hanzi text-xl font-bold text-center text-[#3E322C] focus:outline-none focus:border-[#4A90E2]"
            />
          </div>
        )}

        {/* Feedback Banner */}
        {answerState && (
          <div
            className={`rounded-2xl border px-4 py-3 flex flex-wrap items-center justify-between gap-2 text-xs ${
              answerState.isCorrect
                ? 'bg-[#D8F3DC]/70 border-[#8AD39B] text-[#1B4332]'
                : 'bg-[#FFD6E0]/75 border-[#F6ADC0] text-[#7A1C35]'
            }`}
          >
            <div className="flex items-center gap-2 font-extrabold">
              {answerState.isCorrect ? (
                <CheckCircle2 className="w-4 h-4 shrink-0" />
              ) : (
                <XCircle className="w-4 h-4 shrink-0" />
              )}
              <span>
                {answerState.isCorrect
                  ? 'Chính xác!'
                  : answerState.timedOut
                  ? `Hết giờ! Đáp án đúng: ${curQ.accepted_answers.join(' / ')}`
                  : `Chưa đúng! Đáp án đúng: ${curQ.accepted_answers.join(' / ')}`}
                {' · '}
                <strong className="font-hanzi text-sm">{fullPhrase}</strong>
              </span>
            </div>

            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() => void playAudio('', fullPhrase, 1.0)}
                className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-white border border-[#EDE2D3] text-[#1D4E78] font-extrabold cursor-pointer"
              >
                <Volume2 className="w-3.5 h-3.5" /> Nghe
              </button>
              <button
                type="button"
                onClick={goNext}
                className="px-4 py-1 rounded-full bg-[#3E322C] text-white font-extrabold cursor-pointer"
              >
                {idx + 1 < questions.length ? 'Câu tiếp →' : 'Xem tổng kết →'}
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
