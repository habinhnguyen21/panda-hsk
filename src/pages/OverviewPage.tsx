import React, { useEffect, useState } from 'react';
import {
  Check,
  Crown,
  Flame,
  Lock,
  Star,
  Trophy,
  Zap,
} from 'lucide-react';
import { getStudyHeatmap } from '../api/tauri';
import { useActiveLevel } from '../context/ActiveLevelContext';
import type {
  DailyQuestState,
  LevelProgressState,
  RoadmapSummary,
  StudyHeatmapResponse,
  StudyModeKey,
  UserProfile,
} from '../types';

type StudyTabKey = 'main' | 'dictation' | 'sprint' | 'measure_quiz' | 'picture_quiz';

const QUEST_META: Record<
  StudyModeKey,
  { label: string; desc: string; tab: StudyTabKey }
> = {
  main_lesson: {
    label: 'Bài học chính',
    desc: 'Hoàn thành 1 bài lô 5 từ',
    tab: 'main',
  },
  dictation: {
    label: 'Nghe chép chính tả',
    desc: 'Hoàn thành ≥ 5 câu nghe chép',
    tab: 'dictation',
  },
  sprint: {
    label: 'Đua tốc độ 60s',
    desc: 'Gõ nhanh 60 giây',
    tab: 'sprint',
  },
  measure_quiz: {
    label: 'Phản xạ 10 giây',
    desc: 'Đạt ≥ 7/10 câu lượng từ',
    tab: 'measure_quiz',
  },
  picture_quiz: {
    label: 'Nhìn hình đoán chữ',
    desc: 'Đạt ≥ 7/10 câu chủ đề',
    tab: 'picture_quiz',
  },
};

interface OverviewPageProps {
  summary: RoadmapSummary | null;
  progression: LevelProgressState[];
  devMode: boolean;
  userProfile?: UserProfile | null;
  dailyQuests?: DailyQuestState | null;
  weakWordsCount: number;
  activeLessonNumber: number;
  activeStageReview: boolean;
  onOpenLesson: (level: string, lessonNumber: number, isStageReview: boolean) => void;
  onStartTest3Sprint: (level: string, targetCorrect: number) => void;
  onOpenStudyTab?: (level: string, tab: StudyTabKey) => void;
  onOpenWeakWords: () => void;
  onOpenHsk79?: () => void;
  onOpenPandaShop?: () => void;
  onOpenCheckin?: () => void;
  onStartQuickReview?: () => void;
  onOpenLeaderboard?: () => void;
  onOpenExamHub?: () => void;
  onSelectLevelAndLearn: (level: string) => void;
  onProgressionUpdated?: (next: LevelProgressState[], unlockedNext?: string | null) => void;
}

const LEVEL_COLORS: Record<string, string> = {
  '1': 'bg-[#FFD6E0]/70 border-[#F6ADC0]',
  '2': 'bg-[#D8F3DC]/70 border-[#A7DFB2]',
  '3': 'bg-[#FFF3B0]/70 border-[#EED874]',
  '4': 'bg-[#FFE8CC]/70 border-[#F3C998]',
  '5': 'bg-[#E9D8FD]/70 border-[#C9A9F2]',
  '6': 'bg-[#D8F3DC]/80 border-[#95D5B2]',
  '7-9': 'bg-[#CFE8FF]/70 border-[#9CCBFF]',
};

const PREV_LEVEL_LABEL: Record<string, string> = {
  '2': 'HSK 1',
  '3': 'HSK 2',
  '4': 'HSK 3',
  '5': 'HSK 4',
  '6': 'HSK 5',
  '7-9': 'HSK 6',
};

export const OverviewPage: React.FC<OverviewPageProps> = ({
  summary,
  progression,
  devMode,
  userProfile = null,
  dailyQuests = null,
  weakWordsCount: _weakWordsCount,
  activeLessonNumber,
  activeStageReview,
  onOpenLesson,
  onStartTest3Sprint: _onStartTest3Sprint,
  onOpenStudyTab,
  onOpenWeakWords: _onOpenWeakWords,
  onOpenHsk79,
  onOpenPandaShop: _onOpenPandaShop,
  onOpenCheckin,
  onStartQuickReview,
  onOpenLeaderboard,
  onOpenExamHub: _onOpenExamHub,
  onSelectLevelAndLearn,
  onProgressionUpdated: _onProgressionUpdated,
}) => {
  const { activeLevel, setActiveLevel } = useActiveLevel();
  const [lockedPreview, setLockedPreview] = useState<string | null>(null);
  const focusedLevel =
    lockedPreview ?? (activeLevel === 'all' ? '1' : activeLevel);
  const [streakMeta, setStreakMeta] = useState<StudyHeatmapResponse | null>(null);
  const [now, setNow] = useState<Date>(() => new Date());

  useEffect(() => {
    void getStudyHeatmap(14)
      .then((res) => setStreakMeta(res))
      .catch(() => setStreakMeta(null));
  }, [summary?.reviewed_today]);

  useEffect(() => {
    const timer = setInterval(() => setNow(new Date()), 1000);
    return () => clearInterval(timer);
  }, []);

  useEffect(() => {
    setLockedPreview(null);
  }, [activeLevel]);

  if (!summary) {
    return (
      <div className="p-8 text-center text-[#7C6E66] font-semibold">
        Đang tải dữ liệu lộ trình HSK 3.0...
      </div>
    );
  }

  const getProg = (lvl: string): LevelProgressState =>
    progression.find((p) => p.hsk_level === lvl) ?? {
      hsk_level: lvl,
      is_unlocked: lvl === '1',
      test1_best_score: 0,
      test1_passed: false,
      test2_best_score: 0,
      test2_passed: false,
      test3_best_score: 0,
      test3_passed: false,
      unlocked_at: null,
      exam_question_count: 0,
    };

  return (
    <div className="flex-1 min-h-0 flex flex-col justify-between gap-3.5 min-w-0">
      {/* Khối 1 — Header chào & Hành động chính (1 hàng) */}
      <div className="shrink-0 flex flex-wrap items-center justify-between gap-3">
        <div className="min-w-0">
          <h1 className="text-xl sm:text-2xl font-extrabold text-[#3E322C] truncate">
            {userProfile?.display_name
              ? `${userProfile.is_vip_oanh ? '🌸 ' : '🐼 '}Chào ${userProfile.display_name}, cùng Panda học nhé!`
              : 'Tổng quan lộ trình HSK 3.0'}
          </h1>
          <p className="text-xs sm:text-sm text-[#7C6E66] font-semibold mt-0.5 tabular-nums">
            {(() => {
              const days = ['Chủ Nhật', 'Thứ Hai', 'Thứ Ba', 'Thứ Tư', 'Thứ Năm', 'Thứ Sáu', 'Thứ Bảy'];
              const hh = String(now.getHours()).padStart(2, '0');
              const mm = String(now.getMinutes()).padStart(2, '0');
              const dd = String(now.getDate()).padStart(2, '0');
              const mo = String(now.getMonth() + 1).padStart(2, '0');
              const yyyy = now.getFullYear();
              return `${hh}:${mm} • ${days[now.getDay()]}, ${dd}/${mo}/${yyyy}`;
            })()}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={onOpenCheckin}
            title="Bấm để xem bảng điểm danh 7 ngày"
            className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#A7DFB2] text-xs font-extrabold text-[#1B4332] cursor-pointer transition"
          >
            <Flame className="w-3.5 h-3.5 text-[#2E9E5B]" />
            Chuỗi: {streakMeta?.current_streak ?? 0} ngày
          </button>
          <span className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-full bg-[#FFF3B0] border border-[#EED874] text-xs font-extrabold text-[#7A5600]">
            <Trophy className="w-3.5 h-3.5" />
            Kỷ lục: {streakMeta?.longest_streak ?? 0} ngày
          </span>
          {onOpenLeaderboard && (
            <button
              type="button"
              onClick={onOpenLeaderboard}
              className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full bg-white hover:bg-[#FFF8EE] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer transition"
            >
              Thi đua tuần
            </button>
          )}
          <button
            type="button"
            onClick={() =>
              onOpenLesson(focusedLevel, activeLessonNumber, activeStageReview)
            }
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-xs sm:text-sm font-extrabold shadow-2xs cursor-pointer transition"
          >
            Học tiếp Bài {activeLessonNumber} →
          </button>
        </div>
      </div>

      {/* Khối 2 — Nhiệm vụ hôm nay (3 ô ngang siêu gọn) */}
      {dailyQuests && dailyQuests.quest_modes.length > 0 && (
        <div className="shrink-0 rounded-2xl bg-white border border-[#EDE2D3] p-3.5 shadow-2xs space-y-2.5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-2">
              <span className="text-sm font-extrabold text-[#3E322C]">
                Nhiệm vụ hôm nay
              </span>
              <span className="px-2 py-0.5 rounded-full bg-[#FFF3B0] border border-[#EED874] text-[11px] font-extrabold text-[#7A5600]">
                {dailyQuests.completed_modes.filter((m) => dailyQuests.quest_modes.includes(m)).length}/{dailyQuests.quest_modes.length}
              </span>
              {onStartQuickReview && (
                <button
                  type="button"
                  onClick={onStartQuickReview}
                  className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-[#FFF3B0]/70 hover:bg-[#FCEB8A] border border-[#E5C95C] text-[11px] font-extrabold text-[#7A5600] cursor-pointer transition"
                >
                  <Zap className="w-3 h-3 text-[#D97706]" />
                  Ôn nhanh 3 phút
                </button>
              )}
            </div>
            <span
              className={`px-2.5 py-0.5 rounded-full border text-[11px] font-extrabold ${
                dailyQuests.reward_claimed
                  ? 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]'
                  : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#7C6E66]'
              }`}
            >
              {dailyQuests.reward_claimed ? '✓ Đã nhận +30 lá tre' : '+30 lá tre khi đủ 3/3'}
            </span>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
            {dailyQuests.quest_modes.map((mode) => {
              const meta = QUEST_META[mode] ?? QUEST_META.main_lesson;
              const done = dailyQuests.completed_modes.includes(mode);
              return (
                <button
                  key={mode}
                  type="button"
                  onClick={() => {
                    if (onOpenStudyTab) {
                      onOpenStudyTab(focusedLevel, meta.tab);
                    } else {
                      onSelectLevelAndLearn(focusedLevel);
                    }
                  }}
                  className={`min-w-0 rounded-xl border px-3 py-2 text-left flex items-center justify-between gap-2 transition cursor-pointer ${
                    done
                      ? 'bg-[#D8F3DC]/45 border-[#A7DFB2] hover:bg-[#D8F3DC]/70'
                      : 'bg-[#FFFBF5] border-[#EDE2D3] hover:bg-[#FFF3E3]'
                  }`}
                >
                  <div className="min-w-0">
                    <div className="text-xs font-extrabold text-[#3E322C] truncate">
                      {meta.label}
                    </div>
                    <div className="text-[11px] font-semibold text-[#7C6E66] truncate">
                      {meta.desc}
                    </div>
                  </div>
                  {done ? (
                    <span className="w-6 h-6 rounded-full bg-[#2E9E5B] text-white inline-flex items-center justify-center shrink-0">
                      <Check className="w-3.5 h-3.5" />
                    </span>
                  ) : (
                    <span className="px-2 py-0.5 rounded-full bg-white border border-[#EDE2D3] text-[10px] font-extrabold text-[#5C4E46] shrink-0">
                      Làm →
                    </span>
                  )}
                </button>
              );
            })}
          </div>
        </div>
      )}

      {/* Khối 3 — Lưới 6 cấp HSK 1 → HSK 6 */}
      <div className="flex-1 min-h-0 flex flex-col justify-between gap-2.5">
        <div className="grid grid-cols-2 lg:grid-cols-3 gap-3.5 items-stretch auto-rows-fr flex-1 min-h-0">
          {summary.levels
            .filter((lvl) => lvl.level !== '7-9')
            .map((lvl) => {
              const prog = getProg(lvl.level);
              const unlocked = prog.is_unlocked || devMode;
              const allPassed =
                prog.test1_passed && prog.test2_passed && prog.test3_passed;
              const isSelected = focusedLevel === lvl.level;
              const cardStyle = unlocked
                ? LEVEL_COLORS[lvl.level] || 'bg-white border-[#EDE2D3]'
                : 'bg-[#F5EFE6] border-[#E2D6C5] opacity-85';

              return (
                <button
                  key={lvl.level}
                  onClick={() => {
                    if (unlocked) {
                      setLockedPreview(null);
                      void setActiveLevel(lvl.level);
                      onSelectLevelAndLearn(lvl.level);
                    } else {
                      setLockedPreview(lvl.level);
                    }
                  }}
                  className={`min-w-0 h-full flex flex-col justify-between text-left rounded-2xl border p-3.5 transition-all cursor-pointer ${cardStyle} ${
                    isSelected ? 'ring-2 ring-[#3E322C]/35 shadow-sm' : 'hover:shadow-xs'
                  }`}
                >
                  <div className="flex flex-wrap items-center justify-between gap-2 w-full">
                    <span className="inline-flex items-center gap-1.5 px-3 py-0.5 rounded-full bg-white/90 border border-[#EDE2D3] text-xs sm:text-sm font-extrabold text-[#3E322C]">
                      {!unlocked && <Lock className="w-3.5 h-3.5 text-[#9C8B7E]" />}
                      {allPassed && <Crown className="w-3.5 h-3.5 text-[#D97706]" />}
                      {lvl.label}
                    </span>

                    <div className="flex items-center gap-1" title="Tiến độ 3 bài test">
                      {[prog.test1_passed, prog.test2_passed, prog.test3_passed].map(
                        (passed, idx) => (
                          <Star
                            key={idx}
                            className={`w-4 h-4 ${
                              passed
                                ? 'fill-[#F59E0B] text-[#D97706]'
                                : 'text-[#C2B5A7]'
                            }`}
                          />
                        )
                      )}
                    </div>
                  </div>

                  {!unlocked ? (
                    <div className="rounded-xl bg-white/75 border border-[#E5D9C8] px-3 py-2 text-xs font-bold text-[#7C6E66] w-full">
                      Đậu 3 bài test {PREV_LEVEL_LABEL[lvl.level] || 'cấp trước'} để mở
                    </div>
                  ) : (
                    <div className="grid grid-cols-3 gap-2 bg-white/75 rounded-xl p-2 border border-white/80 w-full">
                      <div>
                        <div className="text-[11px] font-bold text-[#7C6E66]">
                          Tổng từ
                        </div>
                        <div className="text-sm font-extrabold text-[#3E322C]">
                          {lvl.cumulative_words.toLocaleString('vi-VN')}
                        </div>
                      </div>
                      <div>
                        <div className="text-[11px] font-bold text-[#7C6E66]">
                          Nhận diện
                        </div>
                        <div className="text-sm font-extrabold text-[#2B7DE9]">
                          {lvl.recognition_chars.toLocaleString('vi-VN')}
                        </div>
                      </div>
                      <div>
                        <div className="text-[11px] font-bold text-[#7C6E66]">
                          Viết tay
                        </div>
                        <div className="text-sm font-extrabold text-[#2E9E5B]">
                          {lvl.handwriting_chars.toLocaleString('vi-VN')}
                        </div>
                      </div>
                    </div>
                  )}
                </button>
              );
            })}
        </div>

        {(devMode || Boolean(progression.find((p) => p.hsk_level === '7-9')?.is_unlocked)) && (
          <div className="shrink-0 rounded-2xl bg-gradient-to-r from-[#FDF8EE] to-[#FAF0D7] border border-[#E5C77B] px-4 py-2 flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-2 min-w-0">
              <Crown className="w-4 h-4 text-[#D9A441] shrink-0" />
              <div className="text-xs font-extrabold text-[#423012] truncate">
                Đã mở khóa <span className="text-[#9A6B13]">HSK 7–9</span>! Khám phá không gian học 5.600 từ nâng cao.
              </div>
            </div>
            {onOpenHsk79 && (
              <button
                type="button"
                onClick={onOpenHsk79}
                className="px-3.5 py-1 rounded-full bg-[#D9A441] hover:bg-[#C48F2D] text-white text-xs font-extrabold cursor-pointer shrink-0"
              >
                Mở tab HSK 7–9 →
              </button>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
