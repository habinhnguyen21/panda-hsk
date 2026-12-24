import React, { useState } from 'react';
import { Check, Flag, Lock, Star, X } from 'lucide-react';
import appIcon from '../assets/app_icon.png';
import type { LessonSummary } from '../types';

interface LessonTrackModalProps {
  isOpen: boolean;
  onClose: () => void;
  hskLevel: string;
  lessons: LessonSummary[];
  activeLessonNumber: number;
  activeStageReview: boolean;
  devMode?: boolean;
  onSelectLesson: (lessonNumber: number, isStageReview: boolean) => void;
}

const LANE_THEMES = [
  { laneBg: '#EAF4FF', dashColor: '#93C5FD', pillBg: '#7FB8F2' },
  { laneBg: '#F0EEFF', dashColor: '#B4ABF5', pillBg: '#A59BE8' },
  { laneBg: '#FFF0EC', dashColor: '#F5B09E', pillBg: '#F29D87' },
];

export const LessonTrackModal: React.FC<LessonTrackModalProps> = ({
  isOpen,
  onClose,
  hskLevel,
  lessons,
  activeLessonNumber,
  activeStageReview,
  devMode = false,
  onSelectLesson,
}) => {
  const [showAllLessons, setShowAllLessons] = useState(false);

  if (!isOpen) return null;

  const regularLessons = lessons.filter((l) => !l.is_stage_review);
  const stageReviews = lessons.filter((l) => l.is_stage_review);
  const defaultTarget = hskLevel === '1' || hskLevel === '2' ? 8 : 10;

  const stages: Array<{
    stageNumber: number;
    startNum: number;
    endNum: number;
    lessons: LessonSummary[];
    stageReview: LessonSummary | null;
    hasCurrent: boolean;
  }> = [];

  for (let i = 0; i < regularLessons.length; i += 5) {
    const chunk = regularLessons.slice(i, i + 5);
    const startNum = chunk[0].lesson_number;
    const endNum = chunk[chunk.length - 1].lesson_number;
    const stageReview =
      stageReviews.find((sr) => sr.lesson_number === endNum) ??
      stageReviews[stages.length] ??
      null;
    const hasCurrent =
      chunk.some(
        (l) => l.lesson_number === activeLessonNumber && !activeStageReview
      ) ||
      (stageReview !== null &&
        stageReview.lesson_number === activeLessonNumber &&
        activeStageReview);

    stages.push({
      stageNumber: stages.length + 1,
      startNum,
      endNum,
      lessons: chunk,
      stageReview,
      hasCurrent,
    });
  }

  const currentStageIdx = Math.max(
    0,
    stages.findIndex((s) => s.hasCurrent)
  );
  const canCollapse = stages.length > 4;
  const visibleStages =
    !canCollapse || showAllLessons
      ? stages
      : (() => {
          const start = Math.max(
            0,
            Math.min(currentStageIdx - 1, stages.length - 3)
          );
          return stages.slice(start, start + 3);
        })();

  const completedLessonsCount = regularLessons.filter(
    (l) => l.is_completed
  ).length;

  return (
    <div className="fixed inset-0 z-[105] flex items-center justify-center p-4 bg-[#2C2018]/45 backdrop-blur-xs">
      <div className="relative max-w-4xl w-full max-h-[88vh] rounded-3xl bg-white border-2 border-[#EDE2D3] shadow-2xl overflow-hidden flex flex-col">
        {/* Header */}
        <div className="px-5 py-4 bg-[#FFFBF5] border-b border-[#EDE2D3] flex flex-wrap items-center justify-between gap-2 shrink-0">
          <div>
            <h2 className="text-base font-extrabold text-[#3E322C]">
              Lộ trình bài học — HSK {hskLevel} ({regularLessons.length} bài)
            </h2>
            <p className="text-[11px] font-semibold text-[#7C6E66]">
              Mỗi bài{' '}
              {hskLevel === '1' || hskLevel === '2'
                ? '15'
                : hskLevel === '7-9'
                ? '25'
                : '20'}{' '}
              từ mới + 25% từ ôn lại theo độ ưu tiên
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <span className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[#FFF9D6] border border-[#EED874] text-xs font-extrabold text-[#7A5600]">
              <Star className="w-3.5 h-3.5 fill-[#F59E0B] text-[#D97706]" />
              Tiến độ: {completedLessonsCount}/{regularLessons.length} bài
            </span>
            {canCollapse && (
              <button
                type="button"
                onClick={() => setShowAllLessons((v) => !v)}
                className="px-3.5 py-1 rounded-full bg-[#FFE8CC] hover:bg-[#FFD9AD] border border-[#F3C998] text-xs font-extrabold text-[#7A4B12] cursor-pointer transition"
              >
                {showAllLessons
                  ? 'Thu gọn chặng'
                  : `Xem tất cả chặng (${stages.length}) >`}
              </button>
            )}
            <button
              type="button"
              onClick={onClose}
              className="p-1.5 rounded-full hover:bg-[#F3EBE1] text-[#7C6E66] cursor-pointer"
              aria-label="Đóng"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Lanes */}
        <div className="p-4 sm:p-5 space-y-3 overflow-y-auto">
          {visibleStages.map((st) => {
            const lane = LANE_THEMES[(st.stageNumber - 1) % LANE_THEMES.length];
            const isLastStage = st.stageNumber === stages.length;
            const sr = st.stageReview;
            const srLocked = sr ? !devMode && sr.is_locked : true;
            const srPassed = sr?.stage_sprint_passed ?? false;
            const srTarget = sr?.stage_sprint_target ?? defaultTarget;
            const srCurrent =
              sr !== null &&
              sr.lesson_number === activeLessonNumber &&
              activeStageReview;

            return (
              <div
                key={st.stageNumber}
                style={{ backgroundColor: lane.laneBg }}
                className={`rounded-2xl px-3 sm:px-4 pb-4 flex flex-col sm:flex-row sm:items-center gap-3 sm:gap-4 ${
                  st.stageNumber === 1 || st.hasCurrent ? 'pt-6' : 'pt-4'
                }`}
              >
                <div
                  style={{ backgroundColor: lane.pillBg }}
                  className="w-full sm:w-40 shrink-0 whitespace-nowrap px-4 py-1.5 rounded-full text-white text-xs font-extrabold text-center shadow-2xs"
                >
                  Chặng {st.stageNumber} ·{' '}
                  {st.startNum === st.endNum
                    ? `Bài ${st.startNum}`
                    : `Bài ${st.startNum}–${st.endNum}`}
                </div>

                <div className="flex-1 min-w-0 relative grid grid-cols-6 gap-1.5 sm:gap-2 items-start">
                  {st.stageNumber === 1 ? (
                    <svg
                      aria-hidden="true"
                      viewBox="0 0 600 40"
                      preserveAspectRatio="none"
                      className="absolute left-0 right-0 top-1.5 w-full h-10 pointer-events-none"
                    >
                      <path
                        d="M 50 22 Q 100 7, 150 22 T 250 22 T 350 22 T 450 22 T 550 22"
                        stroke={lane.dashColor}
                        strokeWidth="2.5"
                        strokeDasharray="5 5"
                        strokeLinecap="round"
                        fill="none"
                      />
                    </svg>
                  ) : (
                    <div
                      aria-hidden="true"
                      style={{ borderColor: lane.dashColor }}
                      className="absolute left-[8%] right-[8%] top-7 border-t-2 border-dashed pointer-events-none"
                    />
                  )}

                  {Array.from({ length: 5 }, (_, slotIdx) => {
                    const l = st.lessons[slotIdx];
                    if (!l) {
                      return (
                        <div
                          key={`empty-${st.stageNumber}-${slotIdx}`}
                          aria-hidden="true"
                        />
                      );
                    }
                    const isCurrent =
                      l.lesson_number === activeLessonNumber &&
                      !activeStageReview;
                    const locked = !devMode && l.is_locked;

                    return (
                      <div
                        key={`les-${l.lesson_number}`}
                        className="relative z-10 flex flex-col items-center gap-1.5 min-w-0 pt-0.5"
                      >
                        {isCurrent && (
                          <img
                            src={appIcon}
                            alt="Đang học"
                            className="w-9 h-9 rounded-full object-contain mix-blend-multiply absolute -top-6 left-1/2 -translate-x-1/2 drop-shadow-xs pointer-events-none select-none z-20"
                          />
                        )}
                        <button
                          type="button"
                          disabled={locked}
                          onClick={() => {
                            onSelectLesson(l.lesson_number, false);
                            onClose();
                          }}
                          title={`Bài ${l.lesson_number} (${l.mastered_count}/${l.new_words_count} từ đã thuộc)${
                            locked ? ' — Hoàn thành Chốt chặng 60s trước để mở' : ''
                          }`}
                          className={`w-12 h-12 rounded-full border flex items-center justify-center font-extrabold text-sm shadow-[inset_0_2px_0_rgba(255,255,255,0.7),0_3px_0_rgba(180,155,120,0.35),0_6px_12px_rgba(0,0,0,0.06)] active:translate-y-0.5 transition-all ${
                            locked
                              ? 'bg-[#EDE7DD] border-[#D4C9B8] text-[#9C8B7E] cursor-not-allowed'
                              : l.is_completed
                              ? 'bg-gradient-to-b from-[#8CE0A0] to-[#46AC70] border-[#36925C] text-white cursor-pointer'
                              : isCurrent
                              ? 'bg-gradient-to-b from-[#8FD1FF] to-[#469EE5] border-[#3285C8] text-white ring-2 ring-[#7CC4FA]/45 cursor-pointer'
                              : 'bg-gradient-to-b from-[#FFFDF7] to-[#F5E8C8] hover:to-[#FFEFC6] border-[#E0CFAF] text-[#7A5600] cursor-pointer'
                          }`}
                        >
                          {locked ? (
                            <Lock className="w-4 h-4" />
                          ) : l.is_completed ? (
                            <Check className="w-5 h-5 stroke-[3]" />
                          ) : (
                            <span>{l.lesson_number}</span>
                          )}
                        </button>
                        <span className="text-[10px] sm:text-[11px] font-extrabold text-[#5C4E46] leading-tight text-center truncate max-w-full">
                          {isCurrent
                            ? `Bài ${l.lesson_number} · ${l.mastered_count}/${l.new_words_count}`
                            : `${l.mastered_count}/${l.new_words_count}`}
                        </span>
                      </div>
                    );
                  })}

                  {sr ? (
                    <div className="relative z-10 col-start-6 flex flex-col items-center gap-1 min-w-0">
                      <div className="relative">
                        <Star className="w-4 h-4 fill-[#F59E0B] text-[#D97706] absolute -top-2.5 left-1/2 -translate-x-1/2 pointer-events-none z-20 drop-shadow-2xs" />
                        {isLastStage && (
                          <Flag className="w-3.5 h-3.5 fill-[#52B788] text-[#1B4332] absolute -top-2 -right-0.5 rotate-12 pointer-events-none z-20" />
                        )}
                        <button
                          type="button"
                          disabled={srLocked}
                          onClick={() => {
                            onSelectLesson(sr.lesson_number, true);
                            onClose();
                          }}
                          title={`Chốt chặng 60s (${
                            st.startNum === st.endNum
                              ? `Bài ${st.startNum}`
                              : `Bài ${st.startNum}–${st.endNum}`
                          }) — Đạt ≥${srTarget} từ đúng / 60s để mở khóa chặng tiếp theo`}
                          className={`w-14 h-14 rounded-full border flex flex-col items-center justify-center text-[11px] font-extrabold leading-tight shadow-[inset_0_2px_0_rgba(255,255,255,0.7),0_3px_0_rgba(180,155,120,0.35),0_6px_12px_rgba(0,0,0,0.06)] active:translate-y-0.5 transition-all ${
                            srLocked
                              ? 'bg-[#EDE7DD] border-[#D4C9B8] text-[#9C8B7E] cursor-not-allowed'
                              : srPassed
                              ? 'bg-gradient-to-b from-[#8CE0A0] to-[#46AC70] border-[#36925C] text-white cursor-pointer'
                              : srCurrent
                              ? 'bg-gradient-to-b from-[#FFEC99] to-[#F4C13C] border-[#D99B26] text-[#5C3D00] ring-2 ring-[#F59E0B]/50 cursor-pointer'
                              : 'bg-gradient-to-b from-[#FFEC99] to-[#F4C13C] border-[#D99B26] text-[#5C3D00] hover:brightness-105 cursor-pointer'
                          }`}
                        >
                          {srLocked ? (
                            <Lock className="w-4 h-4" />
                          ) : srPassed ? (
                            <Check className="w-5 h-5 stroke-[3]" />
                          ) : (
                            <>
                              <span>Chốt</span>
                              <span>60s</span>
                            </>
                          )}
                        </button>
                      </div>
                      <span className="text-[10px] sm:text-[11px] font-extrabold text-[#5C4E46] leading-tight text-center">
                        {srPassed ? 'Đã đạt' : `≥${srTarget} từ`}
                      </span>
                    </div>
                  ) : null}
                </div>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
};
