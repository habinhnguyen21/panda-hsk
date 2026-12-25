import React, { useEffect, useMemo, useRef, useState } from 'react';
import {
  CheckCircle2,
  Clock,
  Crown,
  RefreshCw,
  RotateCcw,
  Sparkles,
  Volume2,
  X,
  XCircle,
} from 'lucide-react';
import { generateExamTest, submitExamAttempt } from '../api/tauri';
import { playAudio } from '../utils/tts';
import type {
  ExamQuestion,
  ExamSubmitResponse,
  ExamTestPayload,
} from '../types';
import { RubyText } from './RubyText';

interface LevelTestModalProps {
  hskLevel: string;
  testNumber: 1 | 2 | 3;
  onClose: () => void;
  onCompleted: (res: ExamSubmitResponse) => void;
  onGoToLevel: (lvl: string) => void;
}

const TEST_META: Record<
  1 | 2 | 3,
  { title: string; subtitle: string; minutes: number; threshold: number }
> = {
  1: {
    title: 'Test 1 — Đọc hiểu & Ngữ pháp',
    subtitle: '20 câu (10 Đọc hiểu Đúng/Sai + 10 Chọn câu sai ngữ pháp)',
    minutes: 20,
    threshold: 80,
  },
  2: {
    title: 'Test 2 — Từ vựng & Sắp xếp câu',
    subtitle: '20 câu (10 Điền từ từ ngân hàng 10 từ + 10 Sắp xếp câu)',
    minutes: 25,
    threshold: 85,
  },
  3: {
    title: 'Test 3 — Thực chiến gõ câu',
    subtitle: '20 câu (10 Nhìn tranh đặt câu + 10 Trả lời tình huống mở)',
    minutes: 45,
    threshold: 85,
  },
};

const SCENE_BADGES: Record<string, { emoji: string; label: string }> = {
  train: { emoji: '🚄', label: 'Tàu cao tốc (高铁)' },
  traffic_light: { emoji: '🚦', label: 'Đèn giao thông (红绿灯)' },
  clothes: { emoji: '👗', label: 'Cửa hàng quần áo (试衣服)' },
  watermelon: { emoji: '🍉', label: 'Quả dưa hấu (西瓜)' },
  sick: { emoji: '🤒', label: 'Khám bệnh / Sốt (感冒发烧)' },
  badminton: { emoji: '🏸', label: 'Chơi cầu lông (打羽毛球)' },
  study: { emoji: '📝', label: 'Học bài & Ghi chép (认真笔记)' },
  desk: { emoji: '📚', label: 'Sách trên bàn (把……)' },
  meeting: { emoji: '💼', label: 'Họp công ty (经理开会)' },
  rain: { emoji: '☔', label: 'Trời đổ mưa (……起来了)' },
};

function formatClock(sec: number): string {
  const m = Math.floor(sec / 60);
  const s = sec % 60;
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

function renderHighlightedZh(text: string, highlight?: string): React.ReactNode {
  if (!text || !highlight || !highlight.trim()) return text;
  const idx = text.indexOf(highlight);
  if (idx === -1) return text;
  const before = text.slice(0, idx);
  const match = text.slice(idx, idx + highlight.length);
  const after = text.slice(idx + highlight.length);
  return (
    <>
      {before}
      <span className="px-1 py-0.5 rounded bg-[#FECDD3] text-[#881337] underline decoration-[#E11D48] decoration-2 underline-offset-2 font-extrabold">
        {match}
      </span>
      {after}
    </>
  );
}

export const LevelTestModal: React.FC<LevelTestModalProps> = ({
  hskLevel,
  testNumber,
  onClose,
  onCompleted,
  onGoToLevel,
}) => {
  const meta = TEST_META[testNumber];
  const pinyinVisible = hskLevel === '1' || hskLevel === '2';
  const [payload, setPayload] = useState<ExamTestPayload | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [answers, setAnswers] = useState<Record<number, string>>({});
  const [activeBlankId, setActiveBlankId] = useState<number | null>(null);
  const [secondsLeft, setSecondsLeft] = useState(meta.minutes * 60);
  const [submitting, setSubmitting] = useState(false);
  const [result, setResult] = useState<ExamSubmitResponse | null>(null);
  const [reviewFilter, setReviewFilter] = useState<'wrong' | 'all'>('wrong');
  const [examNonce, setExamNonce] = useState(0);

  const isComposingRef = useRef(false);
  const startTimeRef = useRef<number>(Date.now());

  const loadNewExam = (isRefresh = false) => {
    setLoading(true);
    setError(null);
    setAnswers({});
    setResult(null);
    setActiveBlankId(null);
    setSecondsLeft(meta.minutes * 60);
    const seed = Date.now() + Math.floor(Math.random() * 1_000_000);
    const prevPrompts =
      isRefresh && payload ? payload.questions.map((q) => q.prompt_zh) : [];
    generateExamTest(hskLevel, testNumber, seed, prevPrompts)
      .then((data) => {
        setPayload(data);
        setExamNonce((n) => n + 1);
        startTimeRef.current = Date.now();
        console.log('[NEW EXAM]', {
          level: hskLevel,
          testNumber,
          seed,
          first3PromptIds: data.questions.slice(0, 3).map((q) => q.id),
        });
        const firstBlank = data.questions.find(
          (q) => q.part_code === 'fill_blank'
        );
        setActiveBlankId(firstBlank ? firstBlank.id : null);
      })
      .catch((err) => {
        setError(String(err));
      })
      .finally(() => {
        setLoading(false);
      });
  };

  useEffect(() => {
    loadNewExam(false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [hskLevel, testNumber]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [onClose]);

  // Countdown timer
  useEffect(() => {
    if (loading || error || result || !payload || payload.questions.length === 0)
      return;
    const timer = setInterval(() => {
      setSecondsLeft((prev) => {
        if (prev <= 1) {
          clearInterval(timer);
          void handleSubmit();
          return 0;
        }
        return prev - 1;
      });
    }, 1000);
    return () => clearInterval(timer);
  });

  const usedBankWords = useMemo(() => {
    if (!payload) return new Set<string>();
    const set = new Set<string>();
    for (const q of payload.questions) {
      if (q.part_code === 'fill_blank' && answers[q.id]) {
        set.add(answers[q.id]);
      }
    }
    return set;
  }, [payload, answers]);

  const handleSubmit = async () => {
    if (!payload || submitting || result) return;
    setSubmitting(true);
    try {
      const durationSec = Math.max(
        1,
        Math.round((Date.now() - startTimeRef.current) / 1000)
      );
      const formatted = payload.questions.map((q) => ({
        question_id: q.id,
        answer: answers[q.id] || '',
      }));
      const res = await submitExamAttempt(
        hskLevel,
        testNumber,
        formatted,
        durationSec
      );
      setResult(res);
      onCompleted(res);
    } catch (err) {
      setError(`Lỗi chấm bài: ${String(err)}`);
    } finally {
      setSubmitting(false);
    }
  };

  const handleSelectBlankWord = (word: string) => {
    if (!payload) return;
    const fillQs = payload.questions.filter((q) => q.part_code === 'fill_blank');
    const targetId =
      activeBlankId ?? fillQs.find((q) => !answers[q.id])?.id ?? fillQs[0]?.id;
    if (!targetId) return;

    setAnswers((prev) => {
      const next = { ...prev };
      // Prevent one bank word from being placed into multiple blanks
      for (const fq of fillQs) {
        if (fq.id !== targetId && next[fq.id] === word) {
          delete next[fq.id];
        }
      }
      next[targetId] = word;
      return next;
    });
    // Move focus to next empty blank
    const curPos = fillQs.findIndex((q) => q.id === targetId);
    const nextEmpty =
      fillQs.slice(curPos + 1).find((q) => !answers[q.id]) ||
      fillQs.find((q) => q.id !== targetId && !answers[q.id]);
    if (nextEmpty) setActiveBlankId(nextEmpty.id);
  };

  const handleToggleOrderChip = (q: ExamQuestion, optionLabel: string) => {
    const letter = optionLabel.split('.')[0].trim();
    const cur = (answers[q.id] || '').split(/\s+/).filter(Boolean);
    if (cur.includes(letter)) return;
    setAnswers((prev) => ({ ...prev, [q.id]: [...cur, letter].join(' ') }));
  };

  const answeredCount = payload
    ? payload.questions.filter((q) => (answers[q.id] || '').trim().length > 0)
        .length
    : 0;

  const displayNo = (qid: number): number => {
    const idx = payload?.questions.findIndex((x) => x.id === qid) ?? -1;
    return idx >= 0 ? idx + 1 : 1;
  };

  return (
    <div className="fixed inset-0 z-50 bg-[#3E322C]/45 backdrop-blur-xs flex items-center justify-center p-4">
      <div className="w-full max-w-4xl max-h-[92vh] flex flex-col rounded-3xl bg-[#FFFBF5] border border-[#EDE2D3] shadow-xl overflow-hidden">
        {/* Sticky Top Bar */}
        <div className="px-6 py-4 bg-white border-b border-[#EDE2D3] flex flex-wrap items-center justify-between gap-3 shrink-0">
          <div className="min-w-0 flex-1">
            <div className="text-xs font-extrabold uppercase tracking-wide text-[#B83B5E]">
              HSK {hskLevel} • {meta.title} • Đậu ≥ {meta.threshold}%
            </div>
            <div className="text-xs font-semibold text-[#7C6E66]">
              {meta.subtitle}
            </div>
          </div>

          <div className="flex items-center gap-2.5 shrink-0">
            <button
              onClick={() => loadNewExam(true)}
              disabled={loading || submitting}
              className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#CFE8FF] hover:bg-[#B5DBFF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E89] cursor-pointer disabled:opacity-50"
              title="Sinh ngẫu nhiên một bộ đề mới"
            >
              <RefreshCw className={`w-3.5 h-3.5 ${loading ? 'animate-spin' : ''}`} />
              Tạo đề mới
            </button>
            {!result && (
              <span
                className={`inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full border text-xs font-extrabold ${
                  secondsLeft <= 120
                    ? 'bg-[#FFD6E0] border-[#F6ADC0] text-[#9D174D]'
                    : 'bg-[#FFF3B0] border-[#EED874] text-[#8A6200]'
                }`}
              >
                <Clock className="w-3.5 h-3.5" />
                {formatClock(secondsLeft)}
              </span>
            )}
            <button
              onClick={onClose}
              className="p-2 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] hover:bg-[#FFD6E0] cursor-pointer"
              title="Đóng"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Scrollable Body */}
        <div className="flex-1 overflow-y-auto p-5 md:p-6 space-y-5">
          {loading && (
            <div className="py-12 text-center text-sm font-bold text-[#7C6E66]">
              Đang tải đề thi chuẩn HSK {hskLevel}...
            </div>
          )}

          {error && (
            <div className="rounded-2xl bg-[#FFD6E0] border border-[#F6ADC0] p-4 text-sm font-bold text-[#9D174D]">
              {error}
            </div>
          )}

          {!loading && !error && payload && !result && (
            <div key={examNonce}>
              {/* TEST 1 */}
              {testNumber === 1 && (
                <div className="space-y-6">
                  {/* Part V: Reading TF */}
                  {payload.passages.map((p) => {
                    const pQs = payload.questions.filter(
                      (q) => q.part_code === 'reading_tf' && q.passage_id === p.id
                    );
                    return (
                      <div
                        key={p.id}
                        className="rounded-2xl bg-white border border-[#EDE2D3] p-5 space-y-4"
                      >
                        <div className="text-xs font-extrabold uppercase tracking-wide text-[#2B7DE9]">
                          {p.title}
                        </div>
                        <p className="w-full min-w-0 whitespace-normal break-words leading-relaxed text-base md:text-lg text-[#3E322C] bg-[#FFFBF5] border border-[#EDE2D3] rounded-xl p-4">
                          <RubyText
                            hanzi={p.content_zh}
                            pinyin={p.content_pinyin}
                            showPinyin={pinyinVisible}
                          />
                        </p>
                        <div className="space-y-3">
                          {pQs.map((q) => (
                            <div
                              key={q.id}
                              className="flex flex-col sm:flex-row sm:items-center justify-between gap-3 p-3 rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] min-w-0"
                            >
                              <div className="w-full min-w-0 flex-1 whitespace-normal break-words leading-relaxed text-base font-bold text-[#3E322C]">
                                {displayNo(q.id)}.{' '}
                                <RubyText
                                  hanzi={q.prompt_zh}
                                  pinyin={q.prompt_pinyin}
                                  showPinyin={pinyinVisible}
                                />
                              </div>
                              <div className="flex items-center gap-2 shrink-0">
                                {q.options.map((opt) => {
                                  const active = answers[q.id] === opt;
                                  return (
                                    <button
                                      key={opt}
                                      onClick={() =>
                                        setAnswers((prev) => ({
                                          ...prev,
                                          [q.id]: opt,
                                        }))
                                      }
                                      className={`px-3.5 py-1.5 rounded-full border text-xs font-extrabold cursor-pointer transition ${
                                        active
                                          ? 'bg-[#CFE8FF] border-[#8EC2F8] text-[#1D4E89]'
                                          : 'bg-white border-[#EDE2D3] text-[#5C4E46] hover:bg-[#F5FAFF]'
                                      }`}
                                    >
                                      {opt}
                                    </button>
                                  );
                                })}
                              </div>
                            </div>
                          ))}
                        </div>
                      </div>
                    );
                  })}

                  {/* Part VI: Grammar Error */}
                  <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 space-y-4">
                    <div className="text-xs font-extrabold uppercase tracking-wide text-[#B83B5E]">
                      Phần II — Chọn câu sai ngữ pháp (Câu 11–20)
                    </div>
                    {payload.questions
                      .filter((q) => q.part_code === 'grammar_error')
                      .map((q) => (
                        <div
                          key={q.id}
                          className="p-4 rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] space-y-2.5"
                        >
                          <div className="text-sm font-extrabold text-[#3E322C] w-full min-w-0 whitespace-normal break-words">
                            Câu {displayNo(q.id)}. {q.prompt_vi}
                          </div>
                          <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
                            {q.options.map((opt, optIdx) => {
                              const active = answers[q.id] === opt;
                              const optPy = q.options_pinyin?.[optIdx] || '';
                              return (
                                <button
                                  key={opt}
                                  onClick={() =>
                                    setAnswers((prev) => ({
                                      ...prev,
                                      [q.id]: opt,
                                    }))
                                  }
                                  className={`text-left px-3.5 py-2.5 rounded-xl border text-sm md:text-base font-bold cursor-pointer transition break-words ${
                                    active
                                      ? 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7D223D]'
                                      : 'bg-white border-[#EDE2D3] text-[#3E322C] hover:bg-[#FFF5F7]'
                                  }`}
                                >
                                  <RubyText
                                    hanzi={opt}
                                    pinyin={optPy}
                                    showPinyin={pinyinVisible}
                                  />
                                </button>
                              );
                            })}
                          </div>
                        </div>
                      ))}
                  </div>
                </div>
              )}

              {/* TEST 2 */}
              {testNumber === 2 && (
                <div className="space-y-6">
                  {/* Shared 10-word bank */}
                  {payload.word_bank && (
                    <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 space-y-3">
                      <div className="text-xs font-extrabold uppercase tracking-wide text-[#2E9E5B]">
                        Phần II — Ngân hàng 10 từ gợi ý (Bấm chọn để điền vào câu đang chọn)
                      </div>
                      <div className="flex flex-wrap gap-2">
                        {payload.word_bank.words.map((w, wIdx) => {
                          const isUsed = usedBankWords.has(w);
                          const wPy = payload.word_bank?.words_pinyin?.[wIdx] || '';
                          return (
                            <button
                              key={w}
                              onClick={() => handleSelectBlankWord(w)}
                              className={`px-3.5 py-1.5 rounded-full border text-base font-bold cursor-pointer transition ${
                                isUsed
                                  ? 'bg-[#F5EFE6] border-[#E2D6C5] text-[#9C8B7E] opacity-50'
                                  : 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332] hover:scale-105'
                              }`}
                            >
                              <RubyText
                                hanzi={w}
                                pinyin={wPy}
                                showPinyin={pinyinVisible}
                              />
                            </button>
                          );
                        })}
                      </div>

                      <div className="space-y-2.5 pt-2">
                        {payload.questions
                          .filter((q) => q.part_code === 'fill_blank')
                          .map((q) => {
                            const isFocused = activeBlankId === q.id;
                            const chosen = answers[q.id];
                            return (
                              <div
                                key={q.id}
                                onClick={() => setActiveBlankId(q.id)}
                                className={`p-3.5 rounded-xl border cursor-pointer transition space-y-1 ${
                                  isFocused
                                    ? 'bg-[#F7FCF8] border-[#52B788] ring-2 ring-[#52B788]/20'
                                    : 'bg-[#FFFBF5] border-[#EDE2D3]'
                                }`}
                              >
                                <div className="flex flex-wrap items-center justify-between gap-2">
                                  <span className="w-full min-w-0 flex-1 whitespace-normal break-words leading-relaxed text-base font-bold text-[#3E322C]">
                                    {displayNo(q.id)}.{' '}
                                    <RubyText
                                      hanzi={q.prompt_zh}
                                      pinyin={q.prompt_pinyin}
                                      showPinyin={pinyinVisible}
                                    />
                                  </span>
                                  {chosen && (
                                    <span className="px-3 py-0.5 rounded-full bg-[#D8F3DC] border border-[#A7DFB2] font-hanzi text-sm font-extrabold text-[#1B4332]">
                                      {chosen}
                                    </span>
                                  )}
                                </div>
                              </div>
                            );
                          })}
                      </div>
                    </div>
                  )}

                  {/* Part IV: Sentence Order */}
                  <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 space-y-4">
                    <div className="text-xs font-extrabold uppercase tracking-wide text-[#D97706]">
                      Phần II — Sắp xếp cụm từ thành câu hoàn chỉnh (Câu 11–20)
                    </div>
                    {payload.questions
                      .filter((q) => q.part_code === 'sentence_order')
                      .map((q) => {
                        const chosenLetters = (answers[q.id] || '')
                          .split(/\s+/)
                          .filter(Boolean);
                        return (
                          <div
                            key={q.id}
                            className="p-4 rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] space-y-2.5"
                          >
                            <div className="flex flex-wrap items-center justify-between gap-2">
                              <span className="text-sm font-extrabold text-[#3E322C]">
                                Câu {displayNo(q.id)}. Bấm theo thứ tự đúng:
                              </span>
                              {chosenLetters.length > 0 && (
                                <button
                                  onClick={() =>
                                    setAnswers((prev) => ({ ...prev, [q.id]: '' }))
                                  }
                                  className="inline-flex items-center gap-1 text-xs font-bold text-[#B83B5E] hover:underline cursor-pointer"
                                >
                                  <RotateCcw className="w-3 h-3" />
                                  Chọn lại
                                </button>
                              )}
                            </div>

                            <div className="flex flex-wrap gap-2">
                              {q.options.map((opt) => {
                                const letter = opt.split('.')[0].trim();
                                const used = chosenLetters.includes(letter);
                                return (
                                  <button
                                    key={opt}
                                    disabled={used}
                                    onClick={() => handleToggleOrderChip(q, opt)}
                                    className={`px-3.5 py-2 rounded-xl border font-hanzi text-sm md:text-base font-bold transition ${
                                      used
                                        ? 'bg-[#FFF3B0] border-[#EED874] text-[#8A6200] opacity-60 cursor-default'
                                        : 'bg-white border-[#EDE2D3] text-[#3E322C] hover:bg-[#FFF9D6] cursor-pointer'
                                    }`}
                                  >
                                    {opt}
                                  </button>
                                );
                              })}
                            </div>

                            <div className="text-xs font-bold text-[#5C4E46]">
                              Thứ tự đã chọn:{' '}
                              <span className="text-[#2B7DE9] font-extrabold">
                                {chosenLetters.length > 0
                                  ? chosenLetters.join(' → ')
                                  : '(Chưa chọn)'}
                              </span>
                            </div>
                          </div>
                        );
                      })}
                  </div>
                </div>
              )}

              {/* TEST 3 */}
              {testNumber === 3 && (
                <div className="space-y-6">
                  {/* Phần I — Trả lời tình huống */}
                  <div className="space-y-4">
                    <div className="text-xs font-extrabold uppercase tracking-wide text-[#4C1D95] px-1">
                      Phần I — Trả lời tình huống (Câu 1–10)
                    </div>
                    {payload.questions
                      .filter((q) => q.part_code === 'open_qa')
                      .map((q) => (
                        <div
                          key={q.id}
                          className="rounded-2xl bg-white border border-[#EDE2D3] p-5 space-y-3"
                        >
                          <div className="flex flex-wrap items-center justify-between gap-2">
                            <span className="px-2.5 py-0.5 rounded-full bg-[#E9D8FD] text-xs font-extrabold text-[#4C1D95]">
                              Phần I — Câu {displayNo(q.id)}
                            </span>
                            {q.required_keywords.length > 0 && (
                              <span className="text-xs font-bold text-[#7C6E66]">
                                Từ khóa gợi ý:{' '}
                                <span className="font-hanzi text-[#B83B5E]">
                                  {q.required_keywords.join(' • ')}
                                </span>
                              </span>
                            )}
                          </div>

                          <div className="text-lg font-bold text-[#3E322C] w-full min-w-0 whitespace-normal break-words">
                            <RubyText
                              hanzi={q.prompt_zh}
                              pinyin={q.prompt_pinyin}
                              showPinyin={pinyinVisible}
                            />
                          </div>
                          {q.prompt_vi && (
                            <div className="text-xs md:text-sm font-semibold text-[#7C6E66] leading-relaxed">
                              {q.prompt_vi}
                            </div>
                          )}

                          <input
                            type="text"
                            value={answers[q.id] || ''}
                            onChange={(e) =>
                              setAnswers((prev) => ({
                                ...prev,
                                [q.id]: e.target.value,
                              }))
                            }
                            onCompositionStart={() => {
                              isComposingRef.current = true;
                            }}
                            onCompositionEnd={(e) => {
                              isComposingRef.current = false;
                              const val = e.currentTarget.value;
                              setAnswers((prev) => ({ ...prev, [q.id]: val }));
                            }}
                            placeholder="Gõ câu trả lời tiếng Trung hoàn chỉnh bằng bộ gõ Pinyin IME..."
                            className="w-full px-4 py-2.5 rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] focus:border-[#9CCBFF] font-hanzi text-base font-bold text-[#3E322C] outline-none placeholder:font-sans placeholder:text-xs"
                          />
                        </div>
                      ))}
                  </div>

                  {/* Phần II — Đặt câu theo gợi ý */}
                  <div className="space-y-4">
                    <div className="text-xs font-extrabold uppercase tracking-wide text-[#B83B5E] px-1">
                      Phần II — Đặt câu theo gợi ý (Câu 11–20)
                    </div>
                    {payload.questions
                      .filter((q) => q.part_code === 'picture_sentence')
                      .map((q) => {
                        const scene = q.image_path
                          ? SCENE_BADGES[q.image_path]
                          : undefined;
                        return (
                          <div
                            key={q.id}
                            className="rounded-2xl bg-white border border-[#EDE2D3] p-5 space-y-3"
                          >
                            <div className="flex flex-wrap items-center justify-between gap-2">
                              <span className="px-2.5 py-0.5 rounded-full bg-[#FFEBF0] text-xs font-extrabold text-[#B83B5E]">
                                Phần II — Câu {displayNo(q.id)}
                              </span>
                              {q.required_keywords.length > 0 && (
                                <span className="text-xs font-bold text-[#7C6E66]">
                                  Từ khóa bắt buộc:{' '}
                                  <span className="font-hanzi text-[#B83B5E]">
                                    {q.required_keywords.join(' • ')}
                                  </span>
                                </span>
                              )}
                            </div>

                            {scene && (
                              <div className="inline-flex items-center gap-2.5 px-4 py-2.5 rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3]">
                                <span className="text-2xl">{scene.emoji}</span>
                                <span className="text-xs font-extrabold text-[#5C4E46]">
                                  Minh họa: {scene.label}
                                </span>
                              </div>
                            )}

                            <div className="text-lg font-bold text-[#3E322C] w-full min-w-0 whitespace-normal break-words">
                              <RubyText
                                hanzi={q.prompt_zh}
                                pinyin={q.prompt_pinyin}
                                showPinyin={pinyinVisible}
                              />
                            </div>
                            {q.prompt_vi && (
                              <div className="text-xs md:text-sm font-semibold text-[#7C6E66] leading-relaxed">
                                {q.prompt_vi}
                              </div>
                            )}

                            <input
                              type="text"
                              value={answers[q.id] || ''}
                              onChange={(e) =>
                                setAnswers((prev) => ({
                                  ...prev,
                                  [q.id]: e.target.value,
                                }))
                              }
                              onCompositionStart={() => {
                                isComposingRef.current = true;
                              }}
                              onCompositionEnd={(e) => {
                                isComposingRef.current = false;
                                const val = e.currentTarget.value;
                                setAnswers((prev) => ({ ...prev, [q.id]: val }));
                              }}
                              placeholder="Gõ câu tiếng Trung hoàn chỉnh bằng bộ gõ Pinyin IME..."
                              className="w-full px-4 py-2.5 rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] focus:border-[#9CCBFF] font-hanzi text-base font-bold text-[#3E322C] outline-none placeholder:font-sans placeholder:text-xs"
                            />
                          </div>
                        );
                      })}
                  </div>
                </div>
              )}
            </div>
          )}

          {/* Result Summary */}
          {result && (
            <div className="space-y-4">
              <div
                className={`rounded-2xl border p-5 text-center space-y-2 ${
                  result.passed
                    ? 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]'
                    : 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7D223D]'
                }`}
              >
                <div className="text-3xl font-extrabold">
                  {result.score_percent.toFixed(0)}% ({result.correct_count}/
                  {result.total_questions} câu)
                </div>
                <div className="text-sm font-extrabold">
                  {result.passed
                    ? `Chúc mừng! Bạn đã đậu ${meta.title}`
                    : `Chưa đạt ngưỡng ${meta.threshold}%. Hãy ôn tập thêm và thử lại nhé!`}
                </div>
              </div>

              {result.unlocked_next_level && (
                <div className="rounded-2xl bg-[#FFF3B0] border border-[#EED874] p-4 flex flex-wrap items-center justify-between gap-3">
                  <div className="flex items-center gap-2.5">
                    <Crown className="w-6 h-6 text-[#D97706] shrink-0" />
                    <div>
                      <div className="text-sm font-extrabold text-[#3E322C]">
                        Panda chúc mừng! Bạn đã mở khóa HSK{' '}
                        {result.unlocked_next_level} 🎉
                      </div>
                      <div className="text-xs font-semibold text-[#7A5600]">
                        Toàn bộ từ vựng & bài thi của cấp mới đã sẵn sàng.
                      </div>
                    </div>
                  </div>
                  <button
                    onClick={() => {
                      onGoToLevel(result.unlocked_next_level!);
                      onClose();
                    }}
                    className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-white border border-[#E5C95C] text-xs font-extrabold text-[#3E322C] hover:bg-[#FFFBF5] cursor-pointer"
                  >
                    <Sparkles className="w-3.5 h-3.5 text-[#D97706]" />
                    Chuyển sang HSK {result.unlocked_next_level}
                  </button>
                </div>
              )}

              <div className="space-y-2">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <span className="text-xs font-extrabold text-[#3E322C]">
                    Chi tiết từng câu & Giải thích lỗi sai
                  </span>
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      onClick={() => setReviewFilter('wrong')}
                      className={`px-3 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer transition ${
                        reviewFilter === 'wrong'
                          ? 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7D223D]'
                          : 'bg-white border-[#EDE2D3] text-[#7C6E66]'
                      }`}
                    >
                      Chỉ câu sai ({result.results.filter((x) => !x.is_correct).length})
                    </button>
                    <button
                      type="button"
                      onClick={() => setReviewFilter('all')}
                      className={`px-3 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer transition ${
                        reviewFilter === 'all'
                          ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
                          : 'bg-white border-[#EDE2D3] text-[#7C6E66]'
                      }`}
                    >
                      Tất cả ({result.results.length})
                    </button>
                  </div>
                </div>

                <div className="rounded-2xl bg-white border border-[#EDE2D3] divide-y divide-[#F2E9DD] max-h-96 overflow-y-auto">
                  {(() => {
                    const items =
                      reviewFilter === 'wrong'
                        ? result.results.filter((x) => !x.is_correct)
                        : result.results;
                    if (items.length === 0) {
                      return (
                        <div className="p-6 text-center text-xs font-extrabold text-[#1B4332]">
                          Tuyệt vời! Bạn không làm sai câu nào trong bài thi này 🎉
                        </div>
                      );
                    }
                    return items.map((r) => {
                      const qObj = payload?.questions.find((q) => q.id === r.question_id);
                      const errHighlight = r.error_highlight || qObj?.error_highlight || '';
                      const transVi = r.translation_vi || qObj?.translation_vi || qObj?.prompt_vi || '';
                      const corrZh = r.corrected_zh || qObj?.corrected_zh || r.sample_answer_zh || '';
                      const corrPy = r.corrected_pinyin || qObj?.corrected_pinyin || '';
                      const tip = r.grammar_tip || qObj?.grammar_tip || '';
                      const wrongDisplay =
                        qObj?.part_code === 'grammar_error'
                          ? r.correct_answer
                          : r.user_answer || qObj?.prompt_zh || '';

                      return (
                        <div
                          key={r.question_id}
                          className={`p-4 flex items-start gap-3 text-xs leading-relaxed ${
                            !r.is_correct ? 'bg-[#FFF9FA]' : ''
                          }`}
                        >
                          {r.is_correct ? (
                            <CheckCircle2 className="w-4 h-4 text-[#2E9E5B] shrink-0 mt-0.5" />
                          ) : (
                            <XCircle className="w-4 h-4 text-[#E11D48] shrink-0 mt-0.5" />
                          )}
                          <div className="min-w-0 flex-1 space-y-2 break-words">
                            <div className="font-extrabold text-[#3E322C]">
                              Câu {displayNo(r.question_id)}:{' '}
                              <span className={r.is_correct ? 'text-[#1B4332]' : 'text-[#9D174D]'}>
                                {r.feedback}
                              </span>
                            </div>

                            {/* 1) Câu sai / bạn chọn + highlight lỗi */}
                            {(!r.is_correct || errHighlight) && (
                              <div className="rounded-xl bg-[#FFEBF0]/75 border border-[#F6ADC0] px-3 py-2 text-[#7D223D] space-y-1">
                                <div className="text-[11px] font-extrabold uppercase tracking-wide text-[#9D174D]">
                                  {qObj?.part_code === 'grammar_error'
                                    ? 'Câu sai ngữ pháp (đáp án)'
                                    : 'Câu sai / bạn chọn'}
                                </div>
                                <div className="font-hanzi text-sm font-bold text-[#3E322C] break-words">
                                  {renderHighlightedZh(
                                    wrongDisplay || qObj?.prompt_zh || '',
                                    errHighlight
                                  )}
                                </div>
                                {!r.is_correct && r.user_answer && qObj?.part_code === 'grammar_error' && (
                                  <div className="text-[11px] font-semibold text-[#9D174D]">
                                    Bạn đã chọn: <span className="font-hanzi font-bold">{r.user_answer}</span>
                                  </div>
                                )}
                              </div>
                            )}

                            {/* 2) Dịch nghĩa */}
                            {transVi && (
                              <div className="rounded-xl bg-[#F8FAFC] border border-[#E2E8F0] px-3 py-2 text-[#475569] leading-relaxed">
                                <strong className="text-[#334155]">Dịch nghĩa: </strong>
                                {transVi}
                              </div>
                            )}

                            {/* 3) Vì sao đúng / sai */}
                            {r.explanation_vi && (
                              <div className="rounded-xl bg-[#FFF8EE] border border-[#EDE2D3] px-3 py-2 text-[#5C4E46] leading-relaxed">
                                <strong className="text-[#7A5600]">
                                  {qObj?.part_code === 'grammar_error'
                                    ? `Vì sao câu ${r.correct_answer.trim().match(/^([A-D])\./)?.[1] ?? r.correct_answer.trim().slice(0, 1)} sai ngữ pháp: `
                                    : r.is_correct
                                      ? 'Vì sao đúng: '
                                      : 'Vì sao sai: '}
                                </strong>
                                {r.explanation_vi}
                              </div>
                            )}

                            {/* 4) Câu đúng chuẩn + Pinyin + Audio 0.75x/1.0x + Mẹo nhớ */}
                            {(corrZh || tip) && (
                              <div className="rounded-xl bg-[#EAF7EC] border border-[#A7DFB2] px-3 py-2.5 text-[#1B4332] space-y-1.5">
                                {corrZh && (
                                  <div className="flex flex-wrap items-start justify-between gap-2">
                                    <div className="min-w-0 flex-1 space-y-0.5">
                                      <div className="text-[11px] font-extrabold uppercase tracking-wide text-[#2E7D32]">
                                        Câu đúng chuẩn
                                      </div>
                                      <div className="font-hanzi text-sm font-extrabold text-[#1B4332] break-words">
                                        {corrZh}
                                      </div>
                                      {corrPy && (
                                        <div className="text-[11px] font-semibold text-[#2E7D32] break-words">
                                          {corrPy}
                                        </div>
                                      )}
                                    </div>
                                    <div className="flex items-center gap-1 shrink-0">
                                      <button
                                        type="button"
                                        onClick={() => void playAudio(undefined, corrZh, 0.75)}
                                        className="inline-flex items-center gap-1 px-2 py-1 rounded-lg bg-white border border-[#A7DFB2] hover:bg-[#D8F3DC] text-[10px] font-extrabold text-[#1B4332] cursor-pointer"
                                        title="Nghe chậm 0.75x"
                                      >
                                        <Volume2 className="w-3 h-3" />
                                        0.75x
                                      </button>
                                      <button
                                        type="button"
                                        onClick={() => void playAudio(undefined, corrZh, 1.0)}
                                        className="inline-flex items-center gap-1 px-2 py-1 rounded-lg bg-white border border-[#A7DFB2] hover:bg-[#D8F3DC] text-[10px] font-extrabold text-[#1B4332] cursor-pointer"
                                        title="Nghe chuẩn 1.0x"
                                      >
                                        <Volume2 className="w-3 h-3" />
                                        1.0x
                                      </button>
                                    </div>
                                  </div>
                                )}
                                {tip && (
                                  <div className="inline-flex items-start gap-1.5 px-2.5 py-1 rounded-lg bg-[#FFF3B0] border border-[#E5C95C] text-[11px] font-extrabold text-[#7A5600] leading-relaxed">
                                    <span>Mẹo nhớ: {tip}</span>
                                  </div>
                                )}
                              </div>
                            )}
                          </div>
                        </div>
                      );
                    });
                  })()}
                </div>
              </div>
            </div>
          )}
        </div>

        {/* Sticky Footer */}
        <div className="px-6 py-3.5 bg-white border-t border-[#EDE2D3] flex flex-wrap items-center justify-between gap-3 shrink-0">
          {!result && payload ? (
            <>
              <span className="text-xs font-bold text-[#7C6E66]">
                Đã làm: {answeredCount}/{payload.questions.length} câu
              </span>
              <button
                disabled={submitting}
                onClick={() => void handleSubmit()}
                className="px-6 py-2.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#A7DFB2] text-sm font-extrabold text-[#1B4332] cursor-pointer disabled:opacity-50"
              >
                {submitting ? 'Đang chấm...' : 'Nộp bài & Chấm điểm'}
              </button>
            </>
          ) : (
            <button
              onClick={onClose}
              className="ml-auto px-5 py-2 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] hover:bg-[#FFF3E3] text-xs font-extrabold text-[#3E322C] cursor-pointer"
            >
              Đóng
            </button>
          )}
        </div>
      </div>
    </div>
  );
};
