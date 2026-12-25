import React, { useEffect, useRef, useState } from 'react';
import {
  BookOpen,
  CheckCircle2,
  Clock,
  Headphones,
  Mic,
  PenTool,
  Volume2,
  X,
  XCircle,
} from 'lucide-react';
import { getHsk30MockExam, submitHsk30MockExam } from '../api/tauri';
import type {
  ExamSubmitResponse,
  Hsk30MockExamPayload,
  TtsScriptTurn,
} from '../types';
import { playAudio } from '../utils/tts';
import { RubyText } from './RubyText';

interface Hsk30MockExamModalProps {
  hskLevel: string;
  onClose: () => void;
  onCompleted: (res: ExamSubmitResponse) => void;
}

const SKILL_META: Record<
  string,
  { label: string; bg: string; text: string; icon: React.ReactNode }
> = {
  listening: {
    label: 'Nghe (听力)',
    bg: 'bg-[#E6F2FF] border-[#9CCBFF]',
    text: 'text-[#1D4E78]',
    icon: <Headphones className="w-3.5 h-3.5" />,
  },
  reading: {
    label: 'Đọc (阅读)',
    bg: 'bg-[#D8F3DC] border-[#8AD39B]',
    text: 'text-[#1B4332]',
    icon: <BookOpen className="w-3.5 h-3.5" />,
  },
  speaking: {
    label: 'Nói (口语)',
    bg: 'bg-[#FFF3B0] border-[#E5C95C]',
    text: 'text-[#7A5600]',
    icon: <Mic className="w-3.5 h-3.5" />,
  },
  writing: {
    label: 'Viết (书写)',
    bg: 'bg-[#E9D8FD] border-[#C4B5FD]',
    text: 'text-[#4C1D95]',
    icon: <PenTool className="w-3.5 h-3.5" />,
  },
};

const DIFF_LABEL: Record<string, { label: string; cls: string }> = {
  easy: { label: 'Dễ', cls: 'bg-[#EAF7EC] text-[#1B4332]' },
  medium: { label: 'Trung bình', cls: 'bg-[#FFF3DF] text-[#7A5600]' },
  hard: { label: 'Khó', cls: 'bg-[#FFEBF0] text-[#9D174D]' },
};

function countCjk(text: string): number {
  return (text.match(/[\u4e00-\u9fff]/g) || []).length;
}

export const Hsk30MockExamModal: React.FC<Hsk30MockExamModalProps> = ({
  hskLevel,
  onClose,
  onCompleted,
}) => {
  const [payload, setPayload] = useState<Hsk30MockExamPayload | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [answers, setAnswers] = useState<Record<number, string>>({});
  const [elapsedSec, setElapsedSec] = useState(0);
  const [submitting, setSubmitting] = useState(false);
  const [result, setResult] = useState<ExamSubmitResponse | null>(null);
  const [reviewFilter, setReviewFilter] = useState<'wrong' | 'all'>('wrong');
  const [playingQid, setPlayingQid] = useState<number | null>(null);

  const isComposingRef = useRef(false);
  const showPinyin = hskLevel === '1' || hskLevel === '2';

  useEffect(() => {
    let alive = true;
    (async () => {
      setLoading(true);
      setError(null);
      try {
        const data = await getHsk30MockExam(hskLevel);
        if (!alive) return;
        setPayload(data);
      } catch (err) {
        if (alive) setError(String(err));
      } finally {
        if (alive) setLoading(false);
      }
    })();
    return () => {
      alive = false;
    };
  }, [hskLevel]);

  useEffect(() => {
    if (!payload || result) return;
    const t = setInterval(() => setElapsedSec((s) => s + 1), 1000);
    return () => clearInterval(t);
  }, [payload, result]);

  const playScript = async (
    qid: number,
    turns: TtsScriptTurn[],
    rate: number
  ) => {
    if (turns.length === 0) return;
    setPlayingQid(qid);
    try {
      for (const turn of turns) {
        if (turn.text_zh.trim()) {
          await playAudio(undefined, turn.text_zh, rate);
        }
        const pause = Math.max(250, Math.min(1200, turn.pause_ms || 500));
        await new Promise((r) => setTimeout(r, pause));
      }
    } finally {
      setPlayingQid(null);
    }
  };

  const handleSubmit = async () => {
    if (!payload || submitting) return;
    setSubmitting(true);
    try {
      const list = payload.questions.map((q) => ({
        question_id: q.id,
        answer: answers[q.id] || '',
      }));
      const res = await submitHsk30MockExam(hskLevel, list, elapsedSec);
      setResult(res);
      const wrongCount = res.results.filter((x) => !x.is_correct).length;
      setReviewFilter(wrongCount > 0 ? 'wrong' : 'all');
      onCompleted(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const answeredCount = payload
    ? payload.questions.filter((q) => (answers[q.id] || '').trim().length > 0)
        .length
    : 0;

  return (
    <div className="fixed inset-0 z-[100] bg-black/45 backdrop-blur-xs flex items-center justify-center p-4">
      <div className="w-full max-w-4xl max-h-[88vh] rounded-3xl bg-[#FFFDF8] border border-[#EDE2D3] shadow-2xl flex flex-col overflow-hidden">
        {/* Header */}
        <div className="px-6 py-4 bg-white border-b border-[#EDE2D3] flex flex-wrap items-center justify-between gap-3 shrink-0">
          <div>
            <div className="flex items-center gap-2">
              <span className="px-2.5 py-0.5 rounded-full bg-[#FFE4EC] border border-[#F8C4D4] text-[11px] font-extrabold text-[#B83B5E]">
                Chuẩn HSK 3.0 • 4 kỹ năng
              </span>
              <h3 className="text-base sm:text-lg font-extrabold text-[#3E322C]">
                Thi thử tổng hợp — HSK {hskLevel}
              </h3>
            </div>
            <p className="text-xs font-semibold text-[#7C6E66] mt-0.5">
              Nghe TTS • Đọc hiểu • Nói &amp; Viết chấm theo tiêu chí Rubric (40% Dễ / 40% TB / 20% Khó)
            </p>
          </div>

          <div className="flex items-center gap-2.5">
            <span className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] tabular-nums">
              <Clock className="w-3.5 h-3.5" />
              {String(Math.floor(elapsedSec / 60)).padStart(2, '0')}:
              {String(elapsedSec % 60).padStart(2, '0')}
            </span>
            <button
              type="button"
              onClick={onClose}
              className="w-8 h-8 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] hover:bg-[#FFEBF0] flex items-center justify-center text-[#5C4E46] cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Body */}
        <div className="flex-1 min-h-0 overflow-y-auto p-5 space-y-5">
          {loading ? (
            <div className="py-16 text-center text-sm font-bold text-[#7C6E66]">
              Đang tải đề thi chuẩn HSK 3.0 (4 kỹ năng)...
            </div>
          ) : error ? (
            <div className="rounded-2xl bg-[#FFEBF0] border border-[#F6ADC0] p-5 text-sm font-bold text-[#7D223D]">
              {error}
            </div>
          ) : !result && payload ? (
            <>
              {/* Passages Reference */}
              {payload.passages.length > 0 && (
                <div className="space-y-3">
                  <div className="text-xs font-extrabold uppercase tracking-wide text-[#7C6E66]">
                    Bài đọc tham chiếu (HSK {hskLevel})
                  </div>
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                    {payload.passages.map((p) => (
                      <div
                        key={p.id}
                        className="rounded-2xl bg-white border border-[#EDE2D3] p-4 space-y-1.5"
                      >
                        <div className="text-xs font-extrabold text-[#1B4332]">
                          {p.title}
                        </div>
                        <div className="font-hanzi text-sm font-bold text-[#3E322C] leading-relaxed">
                          <RubyText
                            hanzi={p.content_zh}
                            pinyin={p.content_pinyin}
                            showPinyin={showPinyin}
                          />
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {/* Questions */}
              <div className="space-y-4">
                {payload.questions.map((q, idx) => {
                  const sk = SKILL_META[q.skill] ?? SKILL_META.reading;
                  const diff = DIFF_LABEL[q.difficulty] ?? DIFF_LABEL.medium;
                  const isSubjective =
                    q.part_code !== 'writing_pinyin' &&
                    (q.skill === 'speaking' || q.skill === 'writing');
                  const cjkCount = countCjk(answers[q.id] || '');

                  return (
                    <div
                      key={q.id}
                      className="rounded-2xl bg-white border border-[#EDE2D3] p-4 sm:p-5 space-y-3"
                    >
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="flex items-center gap-2 flex-wrap">
                          <span className="text-xs font-extrabold text-[#3E322C]">
                            Câu {idx + 1}.
                          </span>
                          <span
                            className={`inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full border text-[11px] font-extrabold ${sk.bg} ${sk.text}`}
                          >
                            {sk.icon}
                            {sk.label}
                          </span>
                          <span
                            className={`px-2 py-0.5 rounded-full text-[10px] font-extrabold ${diff.cls}`}
                          >
                            {diff.label}
                          </span>
                        </div>
                        {q.required_keywords.length > 0 && (
                          <span className="text-[11px] font-bold text-[#7C6E66]">
                            Từ khóa:{' '}
                            <span className="font-hanzi text-[#B83B5E]">
                              {q.required_keywords.join(' • ')}
                            </span>
                          </span>
                        )}
                      </div>

                      {/* Listening TTS Controls */}
                      {q.skill === 'listening' && q.tts_script.length > 0 && (
                        <div className="rounded-xl bg-[#EAF4FF] border border-[#9CCBFF] px-3.5 py-2.5 flex flex-wrap items-center justify-between gap-2">
                          <span className="text-xs font-extrabold text-[#1D4E78]">
                            Bấm để nghe băng đọc ({q.tts_script.length} lượt thoại)
                          </span>
                          <div className="flex items-center gap-1.5">
                            <button
                              type="button"
                              disabled={playingQid === q.id}
                              onClick={() =>
                                void playScript(q.id, q.tts_script, 0.85)
                              }
                              className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-white border border-[#9CCBFF] hover:bg-[#D7EAFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer disabled:opacity-50"
                            >
                              <Volume2 className="w-3.5 h-3.5" />
                              0.85x
                            </button>
                            <button
                              type="button"
                              disabled={playingQid === q.id}
                              onClick={() =>
                                void playScript(q.id, q.tts_script, 1.0)
                              }
                              className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#1D4E78] hover:bg-[#163B5C] text-xs font-extrabold text-white cursor-pointer disabled:opacity-50"
                            >
                              <Volume2 className="w-3.5 h-3.5" />
                              {playingQid === q.id ? 'Đang phát...' : 'Nghe 1.0x'}
                            </button>
                          </div>
                        </div>
                      )}

                      <div className="text-base sm:text-lg font-bold text-[#3E322C] leading-relaxed">
                        <RubyText
                          hanzi={q.prompt_zh}
                          pinyin={q.prompt_pinyin}
                          showPinyin={showPinyin && q.skill !== 'listening'}
                        />
                      </div>
                      {q.prompt_vi && (
                        <div className="text-xs font-semibold text-[#7C6E66]">
                          {q.prompt_vi}
                        </div>
                      )}

                      {/* Multiple Choice Options */}
                      {q.options.length > 0 ? (
                        <div className="grid grid-cols-1 sm:grid-cols-3 gap-2">
                          {q.options.map((opt, optIdx) => {
                            const selected = answers[q.id] === opt;
                            const optPy = q.options_pinyin[optIdx] || '';
                            return (
                              <button
                                key={optIdx}
                                type="button"
                                onClick={() =>
                                  setAnswers((prev) => ({
                                    ...prev,
                                    [q.id]: opt,
                                  }))
                                }
                                className={`px-3.5 py-2.5 rounded-xl border text-left transition cursor-pointer ${
                                  selected
                                    ? 'bg-[#EAF4FF] border-[#7FB8F2] text-[#1D4E78] ring-2 ring-[#7FB8F2]/30'
                                    : 'bg-[#FFFBF5] border-[#EDE2D3] hover:bg-[#FFF3E3] text-[#3E322C]'
                                }`}
                              >
                                <div className="font-hanzi text-sm font-extrabold">
                                  {opt}
                                </div>
                                {showPinyin && optPy && (
                                  <div className="text-[11px] font-semibold text-[#7C6E66]">
                                    {optPy}
                                  </div>
                                )}
                              </button>
                            );
                          })}
                        </div>
                      ) : (
                        <div className="space-y-1.5">
                          <textarea
                            rows={isSubjective ? 3 : 1}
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
                            placeholder={
                              q.part_code === 'writing_pinyin'
                                ? 'Gõ chữ Hán tương ứng với Pinyin...'
                                : 'Gõ câu / đoạn tiếng Trung hoàn chỉnh bằng bộ gõ Pinyin IME...'
                            }
                            className="w-full px-4 py-2.5 rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] focus:border-[#9CCBFF] font-hanzi text-base font-bold text-[#3E322C] outline-none placeholder:font-sans placeholder:text-xs"
                          />
                          {isSubjective && (
                            <div className="flex flex-wrap items-center justify-between gap-2 text-[11px] font-bold text-[#7C6E66]">
                              <span>
                                Số chữ Hán hiện tại:{' '}
                                <strong
                                  className={
                                    cjkCount >= (q.rubric.min_chars || 4)
                                      ? 'text-[#1B4332]'
                                      : 'text-[#B83B5E]'
                                  }
                                >
                                  {cjkCount}/{q.rubric.min_chars || 4}+ chữ
                                </strong>
                              </span>
                              {q.rubric.criteria.length > 0 && (
                                <span>
                                  Tiêu chí: {q.rubric.criteria.join(' • ')}
                                </span>
                              )}
                            </div>
                          )}
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            </>
          ) : (
            result && (
              <div className="space-y-4">
                <div
                  className={`rounded-2xl border p-5 text-center space-y-1.5 ${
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
                      ? `Đạt chuẩn HSK 3.0 (${result.score_percent.toFixed(0)}%)!`
                      : 'Chưa đạt ngưỡng 80%. Xem lại giải thích chi tiết và thử lại nhé!'}
                  </div>
                </div>

                <div className="flex flex-wrap items-center justify-between gap-2">
                  <span className="text-xs font-extrabold text-[#3E322C]">
                    Chi tiết đáp án &amp; Tiêu chí chấm
                  </span>
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      onClick={() => setReviewFilter('wrong')}
                      className={`px-3 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer ${
                        reviewFilter === 'wrong'
                          ? 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7D223D]'
                          : 'bg-white border-[#EDE2D3] text-[#7C6E66]'
                      }`}
                    >
                      Chỉ câu sai (
                      {result.results.filter((x) => !x.is_correct).length})
                    </button>
                    <button
                      type="button"
                      onClick={() => setReviewFilter('all')}
                      className={`px-3 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer ${
                        reviewFilter === 'all'
                          ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
                          : 'bg-white border-[#EDE2D3] text-[#7C6E66]'
                      }`}
                    >
                      Tất cả ({result.results.length})
                    </button>
                  </div>
                </div>

                <div className="rounded-2xl bg-white border border-[#EDE2D3] divide-y divide-[#F2E9DD]">
                  {(reviewFilter === 'wrong'
                    ? result.results.filter((x) => !x.is_correct)
                    : result.results
                  ).map((r) => {
                    const qNo =
                      (payload?.questions.findIndex(
                        (q) => q.id === r.question_id
                      ) ?? 0) + 1;
                    const corrZh =
                      r.corrected_zh ||
                      r.sample_answer_zh ||
                      r.correct_answer;
                    return (
                      <div
                        key={r.question_id}
                        className="p-4 flex items-start gap-2.5 text-xs leading-relaxed"
                      >
                        {r.is_correct ? (
                          <CheckCircle2 className="w-4 h-4 text-[#2E9E5B] shrink-0 mt-0.5" />
                        ) : (
                          <XCircle className="w-4 h-4 text-[#E11D48] shrink-0 mt-0.5" />
                        )}
                        <div className="min-w-0 flex-1 space-y-2 break-words">
                          <div className="font-extrabold text-[#3E322C]">
                            Câu {qNo}:{' '}
                            <span
                              className={
                                r.is_correct
                                  ? 'text-[#1B4332]'
                                  : 'text-[#9D174D]'
                              }
                            >
                              {r.feedback}
                            </span>
                          </div>
                          {r.explanation_vi && (
                            <div className="rounded-xl bg-[#FFF8EE] border border-[#EDE2D3] px-3 py-2 text-[#5C4E46]">
                              <strong className="text-[#7A5600]">
                                {r.is_correct
                                  ? 'Vì sao đúng: '
                                  : 'Vì sao sai: '}
                              </strong>
                              {r.explanation_vi}
                            </div>
                          )}
                          {corrZh && (
                            <div className="rounded-xl bg-[#EAF7EC] border border-[#A7DFB2] px-3 py-2 text-[#1B4332] flex flex-wrap items-center justify-between gap-2">
                              <div className="font-hanzi text-sm font-extrabold">
                                Đáp án / Câu mẫu chuẩn: {corrZh}
                              </div>
                              <div className="flex items-center gap-1">
                                <button
                                  type="button"
                                  onClick={() =>
                                    void playAudio(undefined, corrZh, 0.75)
                                  }
                                  className="inline-flex items-center gap-1 px-2 py-1 rounded-lg bg-white border border-[#A7DFB2] text-[10px] font-extrabold cursor-pointer"
                                >
                                  <Volume2 className="w-3 h-3" /> 0.75x
                                </button>
                                <button
                                  type="button"
                                  onClick={() =>
                                    void playAudio(undefined, corrZh, 1.0)
                                  }
                                  className="inline-flex items-center gap-1 px-2 py-1 rounded-lg bg-white border border-[#A7DFB2] text-[10px] font-extrabold cursor-pointer"
                                >
                                  <Volume2 className="w-3 h-3" /> 1.0x
                                </button>
                              </div>
                            </div>
                          )}
                          {r.grammar_tip && (
                            <div className="inline-block px-2.5 py-1 rounded-lg bg-[#FFF3B0] border border-[#E5C95C] text-[11px] font-extrabold text-[#7A5600]">
                              {r.grammar_tip}
                            </div>
                          )}
                        </div>
                      </div>
                    );
                  })}
                </div>
              </div>
            )
          )}
        </div>

        {/* Footer */}
        <div className="px-6 py-3.5 bg-white border-t border-[#EDE2D3] flex items-center justify-between gap-3 shrink-0">
          {!result && payload ? (
            <>
              <span className="text-xs font-bold text-[#7C6E66]">
                Đã làm: {answeredCount}/{payload.questions.length} câu
              </span>
              <button
                type="button"
                disabled={submitting}
                onClick={() => void handleSubmit()}
                className="px-6 py-2.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#A7DFB2] text-sm font-extrabold text-[#1B4332] cursor-pointer disabled:opacity-50"
              >
                {submitting ? 'Đang chấm...' : 'Nộp bài & Chấm điểm'}
              </button>
            </>
          ) : (
            <button
              type="button"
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
