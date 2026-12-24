import React, { useEffect, useState } from 'react';
import {
  Award,
  BookOpen,
  Check,
  Crown,
  FolderSearch,
  Languages,
  Lock,
  Play,
  Star,
} from 'lucide-react';
import { getLessonsForLevel } from '../api/tauri';
import { LevelTestModal } from '../components/LevelTestModal';
import type {
  LessonSummary,
  LevelProgressState,
  RoadmapSummary,
} from '../types';

interface Hsk79PageProps {
  summary: RoadmapSummary | null;
  progression: LevelProgressState[];
  devMode: boolean;
  onOpenLesson: (level: string, lessonNumber: number, isStageReview: boolean) => void;
  onStartLearn: () => void;
  onStartTranslation: () => void;
  onStartDictionary: () => void;
  onProgressionUpdated: (next: LevelProgressState[], unlockedNext?: string | null) => void;
}

export const Hsk79Page: React.FC<Hsk79PageProps> = ({
  summary,
  progression,
  devMode,
  onOpenLesson,
  onStartLearn,
  onStartTranslation,
  onStartDictionary,
  onProgressionUpdated,
}) => {
  const [lessons, setLessons] = useState<LessonSummary[]>([]);
  const [activeTest, setActiveTest] = useState<1 | 2 | 3 | null>(null);

  useEffect(() => {
    void getLessonsForLevel('7-9')
      .then((res) => setLessons(res))
      .catch(() => setLessons([]));
  }, []);

  const lvlInfo = summary?.levels.find((l) => l.level === '7-9');
  const prog = progression.find((p) => p.hsk_level === '7-9') ?? {
    hsk_level: '7-9',
    is_unlocked: false,
    test1_best_score: 0,
    test1_passed: false,
    test2_best_score: 0,
    test2_passed: false,
    test3_best_score: 0,
    test3_passed: false,
    unlocked_at: null,
  };

  const regularLessons = lessons.filter((l) => !l.is_stage_review);
  const perStage = Math.max(1, Math.ceil(regularLessons.length / 3));
  const stages = [
    { num: 7, title: 'Chặng 7 · Khởi đầu Cao cấp', list: regularLessons.slice(0, perStage) },
    { num: 8, title: 'Chặng 8 · Học thuật & Chuyên sâu', list: regularLessons.slice(perStage, perStage * 2) },
    { num: 9, title: 'Chặng 9 · Tinh thông HSK 9', list: regularLessons.slice(perStage * 2) },
  ];

  return (
    <div className="space-y-5">
      {/* Header Banner */}
      <div className="rounded-3xl bg-gradient-to-r from-[#FDF8EE] via-[#FAF0D7] to-[#F8E7C0] border-2 border-[#E5C77B] p-5 shadow-xs flex flex-wrap items-center justify-between gap-4">
        <div className="space-y-1.5 min-w-0">
          <div className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-white/90 border border-[#E5C77B] text-xs font-extrabold text-[#7A5600]">
            <Crown className="w-3.5 h-3.5 text-[#D9A441]" />
            <span>Chương trình Cao cấp · HSK 7–9</span>
          </div>
          <h1 className="text-2xl font-extrabold text-[#423012]">
            Chinh phục đỉnh cao HSK 7–9
          </h1>
          <p className="text-xs sm:text-sm font-semibold text-[#7D6231]">
            5.600 từ mới nâng cao (11.000 từ tổng tích lũy) · 3.088 chữ nhận diện · 1.200 chữ viết tay
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={onStartLearn}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-[#D9A441] hover:bg-[#C48F2D] text-white text-xs font-extrabold shadow-xs cursor-pointer"
          >
            <BookOpen className="w-4 h-4" />
            Học tập HSK 7–9
          </button>
          <button
            type="button"
            onClick={onStartTranslation}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-white hover:bg-[#FFFBF5] border border-[#E5C77B] text-[#614920] text-xs font-extrabold cursor-pointer"
          >
            <Languages className="w-4 h-4" />
            Luyện dịch
          </button>
          <button
            type="button"
            onClick={onStartDictionary}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-white hover:bg-[#FFFBF5] border border-[#E5C77B] text-[#614920] text-xs font-extrabold cursor-pointer"
          >
            <FolderSearch className="w-4 h-4" />
            Kho từ 7–9
          </button>
        </div>
      </div>

      {/* 3 Stats Cards */}
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-3.5">
        <div className="rounded-2xl bg-[#FFFDF7] border border-[#E5C77B] p-4">
          <div className="text-xs font-bold text-[#7D6231]">Từ mới / Tổng tích lũy</div>
          <div className="text-2xl font-extrabold text-[#423012] mt-1">
            5.600 <span className="text-sm font-bold text-[#7D6231]">/ {(lvlInfo?.cumulative_words ?? 11000).toLocaleString('vi-VN')} từ</span>
          </div>
        </div>
        <div className="rounded-2xl bg-[#FFFDF7] border border-[#E5C77B] p-4">
          <div className="text-xs font-bold text-[#7D6231]">Chữ Hán nhận diện</div>
          <div className="text-2xl font-extrabold text-[#2B7DE9] mt-1">
            {(lvlInfo?.recognition_chars ?? 3088).toLocaleString('vi-VN')} chữ
          </div>
        </div>
        <div className="rounded-2xl bg-[#FFFDF7] border border-[#E5C77B] p-4">
          <div className="text-xs font-bold text-[#7D6231]">Chữ Hán viết tay</div>
          <div className="text-2xl font-extrabold text-[#2E9E5B] mt-1">
            {(lvlInfo?.handwriting_chars ?? 1200).toLocaleString('vi-VN')} chữ
          </div>
        </div>
      </div>

      {/* 3 Stages (Chặng 7, 8, 9) */}
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 space-y-3">
        <div className="flex items-center justify-between gap-2">
          <div>
            <h2 className="text-sm font-extrabold text-[#3E322C]">
              Lộ trình 3 Chặng Cao cấp ({regularLessons.length} bài · 25 từ mới/bài)
            </h2>
            <p className="text-[11px] font-semibold text-[#7C6E66]">
              Bấm trực tiếp vào bài học bất kỳ để vào chế độ Học & Gõ
            </p>
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          {stages.map((st) => {
            const completedCount = st.list.filter((l) => l.is_completed).length;
            const firstOpen = st.list.find((l) => !l.is_completed && (!l.is_locked || devMode)) ?? st.list[0];
            return (
              <div
                key={st.num}
                className="rounded-2xl bg-[#FDF8EE]/70 border border-[#E5C77B]/70 p-3.5 flex flex-col justify-between gap-3"
              >
                <div>
                  <div className="text-xs font-extrabold text-[#7A5600]">{st.title}</div>
                  <div className="text-[11px] font-semibold text-[#7D6231] mt-0.5">
                    {st.list.length} bài • Đã xong {completedCount}/{st.list.length}
                  </div>
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {st.list.slice(0, 8).map((l) => {
                    const locked = !devMode && l.is_locked;
                    return (
                      <button
                        key={l.lesson_number}
                        type="button"
                        disabled={locked}
                        onClick={() => onOpenLesson('7-9', l.lesson_number, false)}
                        className={`px-2.5 py-1 rounded-full border text-[11px] font-extrabold transition ${
                          locked
                            ? 'bg-[#F5EFE6] border-[#E2D6C7] text-[#9C8B7E] cursor-not-allowed'
                            : l.is_completed
                            ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332] cursor-pointer'
                            : 'bg-white hover:bg-[#FFF3B0] border-[#E5C77B] text-[#423012] cursor-pointer'
                        }`}
                      >
                        B{l.lesson_number}
                      </button>
                    );
                  })}
                  {st.list.length > 8 && (
                    <span className="px-2 py-1 text-[11px] font-bold text-[#7D6231]">
                      +{st.list.length - 8} bài
                    </span>
                  )}
                </div>
                {firstOpen && (
                  <button
                    type="button"
                    onClick={() => onOpenLesson('7-9', firstOpen.lesson_number, false)}
                    className="w-full py-1.5 rounded-full bg-[#F8EED8] hover:bg-[#F3DFB5] border border-[#E5C77B] text-xs font-extrabold text-[#614920] cursor-pointer"
                  >
                    Học Bài {firstOpen.lesson_number} →
                  </button>
                )}
              </div>
            );
          })}
        </div>
      </div>

      {/* HSK 7-9 Level Tests */}
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 space-y-3">
        <div className="flex items-center gap-2">
          <Award className="w-4 h-4 text-[#D9A441]" />
          <h2 className="text-sm font-extrabold text-[#3E322C]">
            Thi đánh giá năng lực HSK 7–9 (3 bài test chuẩn)
          </h2>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          {[
            { num: 1 as const, title: 'Test 1: Đọc hiểu & Ngữ pháp', req: 80, passed: prog.test1_passed, best: prog.test1_best_score, canStart: true },
            { num: 2 as const, title: 'Test 2: Từ vựng & Sắp xếp câu', req: 85, passed: prog.test2_passed, best: prog.test2_best_score, canStart: prog.test1_passed || devMode },
            { num: 3 as const, title: 'Test 3: Thực chiến gõ câu', req: 85, passed: prog.test3_passed, best: prog.test3_best_score, canStart: prog.test2_passed || devMode },
          ].map((t) => (
            <div
              key={t.num}
              className="rounded-2xl bg-[#FDF8EE]/75 border border-[#E5C77B] p-3.5 flex flex-col justify-between gap-2.5"
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-xs font-extrabold text-[#423012]">{t.title}</span>
                {t.passed ? (
                  <Check className="w-4 h-4 text-[#2E9E5B] shrink-0" />
                ) : (
                  <Star className="w-4 h-4 text-[#C2B5A7] shrink-0" />
                )}
              </div>
              <div className="text-[11px] font-bold text-[#7D6231]">
                Điểm cao nhất: {t.best > 0 ? `${t.best.toFixed(0)}%` : 'Chưa thi'} • Đậu ≥ {t.req}%
              </div>
              <button
                type="button"
                disabled={!t.canStart}
                onClick={() => setActiveTest(t.num)}
                className={`w-full inline-flex items-center justify-center gap-1.5 py-2 rounded-full border text-xs font-extrabold transition ${
                  t.canStart
                    ? 'bg-white hover:bg-[#FFF3B0] border-[#E5C77B] text-[#423012] cursor-pointer'
                    : 'bg-[#F5EFE6] border-[#E2D6C7] text-[#9C8B7E] cursor-not-allowed'
                }`}
              >
                {t.canStart ? <Play className="w-3.5 h-3.5" /> : <Lock className="w-3.5 h-3.5" />}
                {t.passed ? 'Thi lại' : 'Bắt đầu thi'}
              </button>
            </div>
          ))}
        </div>
      </div>

      {activeTest && (
        <LevelTestModal
          hskLevel="7-9"
          testNumber={activeTest}
          onClose={() => setActiveTest(null)}
          onCompleted={(res) => {
            onProgressionUpdated(res.progress, res.unlocked_next_level);
          }}
          onGoToLevel={() => setActiveTest(null)}
        />
      )}
    </div>
  );
};
