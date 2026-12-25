import React, { useEffect, useState } from 'react';
import {
  CheckCircle2,
  Clock,
  Eye,
  Volume2,
  X,
  XCircle,
} from 'lucide-react';
import { getExamAttemptDetail, getExamHistory } from '../api/tauri';
import type { ExamAttemptDetail, RecentExamAttempt } from '../types';
import { playAudio } from '../utils/tts';
import appIcon from '../assets/app_icon.png';

interface ExamHistoryModalProps {
  initialAttemptId?: number | null;
  onClose: () => void;
}

const PAGE_SIZE = 5;

function formatDateTime(iso: string): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso.slice(0, 16);
  const hh = String(d.getHours()).padStart(2, '0');
  const mm = String(d.getMinutes()).padStart(2, '0');
  const dd = String(d.getDate()).padStart(2, '0');
  const mo = String(d.getMonth() + 1).padStart(2, '0');
  return `${hh}:${mm} • ${dd}/${mo}`;
}

function formatDuration(sec?: number): string {
  if (!sec || sec <= 0) return '—';
  const m = Math.floor(sec / 60);
  const s = sec % 60;
  return `${m}p${String(s).padStart(2, '0')}s`;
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

export const ExamHistoryModal: React.FC<ExamHistoryModalProps> = ({
  initialAttemptId,
  onClose,
}) => {
  const [history, setHistory] = useState<RecentExamAttempt[]>([]);
  const [loadingList, setLoadingList] = useState(true);
  const [page, setPage] = useState(1);

  const [selectedId, setSelectedId] = useState<number | null>(
    initialAttemptId ?? null
  );
  const [detail, setDetail] = useState<ExamAttemptDetail | null>(null);
  const [loadingDetail, setLoadingDetail] = useState(false);
  const [reviewFilter, setReviewFilter] = useState<'all' | 'wrong'>('wrong');

  useEffect(() => {
    let alive = true;
    (async () => {
      setLoadingList(true);
      try {
        const rows = await getExamHistory(30);
        if (!alive) return;
        setHistory(rows);
        if (initialAttemptId) {
          setSelectedId(initialAttemptId);
        } else {
          const firstWithDetail = rows.find((r) => r.has_detail);
          if (firstWithDetail) setSelectedId(firstWithDetail.id);
        }
      } catch (e) {
        console.error('getExamHistory failed:', e);
      } finally {
        if (alive) setLoadingList(false);
      }
    })();
    return () => {
      alive = false;
    };
  }, [initialAttemptId]);

  useEffect(() => {
    if (!selectedId) {
      setDetail(null);
      return;
    }
    let alive = true;
    (async () => {
      setLoadingDetail(true);
      try {
        const res = await getExamAttemptDetail(selectedId);
        if (!alive) return;
        setDetail(res);
        const wrongCount = res.items.filter((i) => !i.is_correct).length;
        setReviewFilter(wrongCount > 0 ? 'wrong' : 'all');
      } catch (e) {
        console.error('getExamAttemptDetail failed:', e);
        if (alive) setDetail(null);
      } finally {
        if (alive) setLoadingDetail(false);
      }
    })();
    return () => {
      alive = false;
    };
  }, [selectedId]);

  const totalPages = Math.max(1, Math.ceil(history.length / PAGE_SIZE));
  const safePage = Math.min(page, totalPages);
  const pagedRows = history.slice(
    (safePage - 1) * PAGE_SIZE,
    safePage * PAGE_SIZE
  );

  const visibleItems = detail
    ? reviewFilter === 'wrong'
      ? detail.items.filter((x) => !x.is_correct)
      : detail.items
    : [];

  return (
    <div className="fixed inset-0 z-[100] bg-black/45 backdrop-blur-xs flex items-center justify-center p-4">
      <div className="w-full max-w-5xl max-h-[82vh] rounded-3xl bg-[#FFFDF8] border border-[#EDE2D3] shadow-2xl flex flex-col overflow-hidden">
        {/* Header */}
        <div className="px-5 py-3.5 bg-white border-b border-[#EDE2D3] flex items-center justify-between gap-3 shrink-0">
          <div className="flex items-center gap-2.5 min-w-0">
            <img
              src={appIcon}
              alt="Panda"
              className="w-7 h-7 rounded-lg object-contain shrink-0"
            />
            <div className="flex flex-wrap items-center gap-2 min-w-0">
              <h3 className="text-base font-extrabold text-[#3E322C]">
                Lịch sử thi nâng bậc
              </h3>
              <span className="px-2.5 py-0.5 rounded-full bg-[#FFF3DF] border border-[#EDE2D3] text-[11px] font-extrabold text-[#7C6E66]">
                Giữ chi tiết 10 đề gần nhất
              </span>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="w-8 h-8 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] hover:bg-[#FFEBF0] flex items-center justify-center text-[#5C4E46] cursor-pointer shrink-0"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* 2-Column Body */}
        <div className="flex-1 min-h-0 grid grid-cols-1 md:grid-cols-12 overflow-hidden">
          {/* Left Column: Attempts List */}
          <div className="md:col-span-5 border-b md:border-b-0 md:border-r border-[#EDE2D3] bg-[#FFFBF5] p-4 flex flex-col min-h-0">
            <div className="flex items-center gap-1.5 text-xs font-extrabold text-[#5C4E46] mb-3 shrink-0">
              <Clock className="w-3.5 h-3.5 text-[#8C7B70]" />
              <span>Các lượt thi gần đây ({history.length})</span>
            </div>

            {loadingList ? (
              <div className="flex-1 flex items-center justify-center text-xs font-bold text-[#8C7B70]">
                Đang tải lịch sử...
              </div>
            ) : history.length === 0 ? (
              <div className="flex-1 flex items-center justify-center text-xs font-bold text-[#8C7B70]">
                Chưa có lượt thi nào được lưu.
              </div>
            ) : (
              <div className="flex-1 min-h-0 overflow-y-auto space-y-2 pr-1">
                {pagedRows.map((a) => {
                  const isSelected = selectedId === a.id;
                  return (
                    <div
                      key={a.id}
                      onClick={() => {
                        if (a.has_detail) setSelectedId(a.id);
                      }}
                      className={`rounded-2xl border p-3 transition ${
                        isSelected
                          ? 'bg-[#EAF4FF] border-[#7FB8F2] shadow-xs'
                          : a.has_detail
                            ? 'bg-white border-[#EDE2D3] hover:border-[#C5DDF7] cursor-pointer'
                            : 'bg-[#F8F5F0] border-[#E7DFD3] opacity-80'
                      }`}
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-xs font-extrabold text-[#3E322C]">
                          HSK {a.hsk_level} •{' '}
                          {a.test_number === 99
                            ? 'HSK 3.0 (4 kỹ năng)'
                            : `Test ${a.test_number}`}
                        </span>
                        <span className="text-[11px] font-bold text-[#8C7B70] tabular-nums">
                          {formatDateTime(a.created_at)}
                        </span>
                      </div>

                      <div className="mt-2 flex items-center justify-between gap-2">
                        <div className="flex items-center gap-1.5 flex-wrap">
                          <span
                            className={`px-2 py-0.5 rounded-full text-[11px] font-extrabold ${
                              a.passed
                                ? 'bg-[#D8F3DC] text-[#1B4332]'
                                : 'bg-[#FFD6E0] text-[#9D174D]'
                            }`}
                          >
                            {a.score_percent.toFixed(0)}% {a.passed ? 'Đậu' : 'Chưa đậu'}
                          </span>
                          <span className="text-[11px] font-bold text-[#7C6E66] tabular-nums">
                            {formatDuration(a.duration_sec)}
                          </span>
                        </div>

                        {a.has_detail ? (
                          <button
                            type="button"
                            onClick={(e) => {
                              e.stopPropagation();
                              setSelectedId(a.id);
                            }}
                            className={`inline-flex items-center gap-1 px-2.5 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer transition ${
                              isSelected
                                ? 'bg-white border-[#7FB8F2] text-[#1E5699]'
                                : 'bg-[#EAF4FF] border-[#9CCBFF] text-[#1E5699] hover:bg-[#D7EAFF]'
                            }`}
                          >
                            {isSelected ? (
                              <>✓ Đang xem</>
                            ) : (
                              <>
                                <Eye className="w-3 h-3" />
                                Xem lại đề
                              </>
                            )}
                          </button>
                        ) : (
                          <span className="px-2 py-0.5 rounded-full bg-[#EDE7DD] text-[10px] font-bold text-[#7C6E66]">
                            Đã dọn chi tiết
                          </span>
                        )}
                      </div>
                    </div>
                  );
                })}
              </div>
            )}

            {totalPages > 1 && (
              <div className="pt-3 mt-2 border-t border-[#EDE2D3] flex items-center justify-between text-[11px] font-extrabold text-[#5C4E46] shrink-0">
                <button
                  type="button"
                  disabled={safePage <= 1}
                  onClick={() => setPage((p) => Math.max(1, p - 1))}
                  className="px-2.5 py-1 rounded-full bg-white border border-[#EDE2D3] disabled:opacity-40 cursor-pointer"
                >
                  ← Trước
                </button>
                <span>
                  Trang {safePage} / {totalPages}
                </span>
                <button
                  type="button"
                  disabled={safePage >= totalPages}
                  onClick={() => setPage((p) => Math.min(totalPages, p + 1))}
                  className="px-2.5 py-1 rounded-full bg-white border border-[#EDE2D3] disabled:opacity-40 cursor-pointer"
                >
                  Sau →
                </button>
              </div>
            )}
          </div>

          {/* Right Column: Review Detail */}
          <div className="md:col-span-7 p-4 flex flex-col min-h-0 bg-white">
            {!selectedId ? (
              <div className="flex-1 flex items-center justify-center text-xs font-bold text-[#8C7B70] text-center px-6">
                Chọn một lượt thi có nút &ldquo;Xem lại đề&rdquo; ở cột bên trái để xem chi tiết từng câu và lời giải thích.
              </div>
            ) : loadingDetail ? (
              <div className="flex-1 flex items-center justify-center text-xs font-bold text-[#8C7B70]">
                Đang tải chi tiết đề thi...
              </div>
            ) : !detail || detail.items.length === 0 ? (
              <div className="flex-1 flex items-center justify-center text-xs font-bold text-[#8C7B70] text-center px-6">
                Đề thi này đã được dọn phần chi tiết (chỉ lưu 10 lượt gần nhất) hoặc chưa có snapshot câu hỏi.
              </div>
            ) : (
              <>
                <div className="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-[#EDE2D3] shrink-0">
                  <div className="text-xs font-extrabold text-[#3E322C]">
                    Xem lại chi tiết — HSK {detail.attempt.hsk_level} •{' '}
                    {detail.attempt.test_number === 99
                      ? 'HSK 3.0 (4 kỹ năng)'
                      : `Test ${detail.attempt.test_number}`}{' '}
                    ({detail.attempt.score_percent.toFixed(0)}%)
                  </div>
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      onClick={() => setReviewFilter('all')}
                      className={`px-3 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer transition ${
                        reviewFilter === 'all'
                          ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
                          : 'bg-white border-[#EDE2D3] text-[#7C6E66]'
                      }`}
                    >
                      Tất cả ({detail.items.length})
                    </button>
                    <button
                      type="button"
                      onClick={() => setReviewFilter('wrong')}
                      className={`px-3 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer transition ${
                        reviewFilter === 'wrong'
                          ? 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7D223D]'
                          : 'bg-white border-[#EDE2D3] text-[#7C6E66]'
                      }`}
                    >
                      Chỉ câu sai (
                      {detail.items.filter((x) => !x.is_correct).length})
                    </button>
                  </div>
                </div>

                <div className="flex-1 min-h-0 overflow-y-auto divide-y divide-[#F2E9DD] pr-1">
                  {visibleItems.length === 0 ? (
                    <div className="p-8 text-center text-xs font-extrabold text-[#1B4332]">
                      Tuyệt vời! Bạn không làm sai câu nào trong lượt thi này 🎉
                    </div>
                  ) : (
                    visibleItems.map((item) => {
                      const qNo =
                        detail.items.findIndex(
                          (x) => x.question_id === item.question_id
                        ) + 1;
                      const errHighlight = item.error_highlight || '';
                      const transVi =
                        item.translation_vi || item.prompt_vi || '';
                      const corrZh =
                        item.corrected_zh || item.sample_answer_zh || '';
                      const corrPy = item.corrected_pinyin || '';
                      const tip = item.grammar_tip || '';
                      const wrongDisplay =
                        item.part_code === 'grammar_error'
                          ? item.correct_answer
                          : item.user_answer || item.prompt_zh || '';

                      return (
                        <div
                          key={item.question_id}
                          className={`py-3.5 px-2 flex items-start gap-2.5 text-xs leading-relaxed ${
                            !item.is_correct ? 'bg-[#FFF9FA]/60' : ''
                          }`}
                        >
                          {item.is_correct ? (
                            <CheckCircle2 className="w-4 h-4 text-[#2E9E5B] shrink-0 mt-0.5" />
                          ) : (
                            <XCircle className="w-4 h-4 text-[#E11D48] shrink-0 mt-0.5" />
                          )}
                          <div className="min-w-0 flex-1 space-y-2 break-words">
                            <div className="font-extrabold text-[#3E322C]">
                              Câu {qNo}:{' '}
                              <span
                                className={
                                  item.is_correct
                                    ? 'text-[#1B4332]'
                                    : 'text-[#9D174D]'
                                }
                              >
                                {item.feedback}
                              </span>
                            </div>

                            {(!item.is_correct || errHighlight) && (
                              <div className="rounded-xl bg-[#FFEBF0]/75 border border-[#F6ADC0] px-3 py-2 text-[#7D223D] space-y-1">
                                <div className="text-[11px] font-extrabold uppercase tracking-wide text-[#9D174D]">
                                  {item.part_code === 'grammar_error'
                                    ? 'Câu sai ngữ pháp (đáp án)'
                                    : 'Câu sai / bạn chọn'}
                                </div>
                                <div className="font-hanzi text-sm font-bold text-[#3E322C] break-words">
                                  {renderHighlightedZh(
                                    wrongDisplay || item.prompt_zh,
                                    errHighlight
                                  )}
                                </div>
                                {!item.is_correct &&
                                  item.user_answer &&
                                  item.part_code === 'grammar_error' && (
                                    <div className="text-[11px] font-semibold text-[#9D174D]">
                                      Bạn đã chọn:{' '}
                                      <span className="font-hanzi font-bold">
                                        {item.user_answer}
                                      </span>
                                    </div>
                                  )}
                              </div>
                            )}

                            {transVi && (
                              <div className="rounded-xl bg-[#F8FAFC] border border-[#E2E8F0] px-3 py-2 text-[#475569] leading-relaxed">
                                <strong className="text-[#334155]">
                                  Dịch nghĩa:{' '}
                                </strong>
                                {transVi}
                              </div>
                            )}

                            {item.explanation_vi && (
                              <div className="rounded-xl bg-[#FFF8EE] border border-[#EDE2D3] px-3 py-2 text-[#5C4E46] leading-relaxed">
                                <strong className="text-[#7A5600]">
                                  {item.part_code === 'grammar_error'
                                    ? `Vì sao câu ${item.correct_answer.trim().match(/^([A-D])\./)?.[1] ?? item.correct_answer.trim().slice(0, 1)} sai ngữ pháp: `
                                    : item.is_correct
                                      ? 'Vì sao đúng: '
                                      : 'Vì sao sai: '}
                                </strong>
                                {item.explanation_vi}
                              </div>
                            )}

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
                                        onClick={() =>
                                          void playAudio(undefined, corrZh, 0.75)
                                        }
                                        className="inline-flex items-center gap-1 px-2 py-1 rounded-lg bg-white border border-[#A7DFB2] hover:bg-[#D8F3DC] text-[10px] font-extrabold text-[#1B4332] cursor-pointer"
                                        title="Nghe chậm 0.75x"
                                      >
                                        <Volume2 className="w-3 h-3" />
                                        0.75x
                                      </button>
                                      <button
                                        type="button"
                                        onClick={() =>
                                          void playAudio(undefined, corrZh, 1.0)
                                        }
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
                    })
                  )}
                </div>
              </>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
