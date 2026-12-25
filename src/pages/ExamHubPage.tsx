import React, { useCallback, useEffect, useState } from 'react';
import {
  CheckCircle2,
  Circle,
  Clock,
  Eye,
  History,
  Lock,
  Play,
  Trophy,
} from 'lucide-react';
import { getRecentExamAttempts } from '../api/tauri';
import { ExamHistoryModal } from '../components/ExamHistoryModal';
import { Hsk30MockExamModal } from '../components/Hsk30MockExamModal';
import { LevelTestModal } from '../components/LevelTestModal';
import { useActiveLevel } from '../context/ActiveLevelContext';
import type { LevelProgressState, RecentExamAttempt } from '../types';

interface ExamHubPageProps {
  progression: LevelProgressState[];
  devMode: boolean;
  onStartTest3Sprint: (level: string, targetCorrect: number) => void;
  onOpenStudyTab: (
    level: string,
    tab: 'main' | 'dictation' | 'sprint' | 'measure_quiz' | 'picture_quiz'
  ) => void;
  onSelectLevelAndLearn: (level: string) => void;
  onProgressionUpdated: (
    next: LevelProgressState[],
    unlockedNext?: string | null
  ) => void;
}

const EXAM_LEVELS = ['1', '2', '3', '4', '5', '6'];

export const ExamHubPage: React.FC<ExamHubPageProps> = ({
  progression,
  devMode,
  onStartTest3Sprint,
  onOpenStudyTab,
  onSelectLevelAndLearn,
  onProgressionUpdated,
}) => {
  const { activeLevel, setActiveLevel } = useActiveLevel();
  const hsk79Unlocked =
    devMode ||
    (progression.find((p) => p.hsk_level === '7-9')?.is_unlocked ?? false);
  const focusedLevel =
    activeLevel === 'all'
      ? '1'
      : activeLevel === '7-9' && !hsk79Unlocked
        ? '1'
        : activeLevel;

  const [activeTest, setActiveTest] = useState<{
    level: string;
    num: 1 | 2 | 3;
  } | null>(null);
  const [recentAttempts, setRecentAttempts] = useState<RecentExamAttempt[]>([]);
  const [historyModalAttemptId, setHistoryModalAttemptId] = useState<
    number | null | undefined
  >(undefined);
  const [showHsk30Mock, setShowHsk30Mock] = useState(false);

  const loadRecent = useCallback(async () => {
    try {
      const rows = await getRecentExamAttempts(focusedLevel, 3);
      setRecentAttempts(rows);
    } catch {
      setRecentAttempts([]);
    }
  }, [focusedLevel]);

  useEffect(() => {
    void loadRecent();
  }, [loadRecent]);

  const prog: LevelProgressState = progression.find(
    (p) => p.hsk_level === focusedLevel
  ) ?? {
    hsk_level: focusedLevel,
    is_unlocked: focusedLevel === '1',
    test1_best_score: 0,
    test1_passed: false,
    test2_best_score: 0,
    test2_passed: false,
    test3_best_score: 0,
    test3_passed: false,
    unlocked_at: null,
    exam_question_count: 60,
  };

  const needPicture = ['1', '2', '3'].includes(focusedLevel);
  const sprintReq =
    prog.test3_sprint_threshold ??
    (focusedLevel === '1' || focusedLevel === '2' ? 10 : 12);
  const vocabReq = prog.test3_vocab_threshold ?? 0;

  const test2Unlocked = devMode || prog.test1_passed;
  const test3Unlocked =
    devMode ||
    (prog.test2_passed &&
      (prog.test3_unlocked_by_vocab ?? true) &&
      (prog.sprint_passed ?? false) &&
      (prog.dictation_passed ?? false) &&
      (prog.measure_quiz_passed ?? false) &&
      (!needPicture || (prog.picture_quiz_passed ?? false)));

  return (
    <div className="flex-1 min-h-0 flex flex-col gap-3.5 min-w-0">
      {/* Header */}
      <div className="shrink-0 flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-2xl font-extrabold text-[#3E322C] flex items-center gap-2">
            <Trophy className="w-6 h-6 text-[#D97706]" />
            Thi lên cấp — HSK {focusedLevel}
          </h1>
          <p className="text-xs sm:text-sm font-semibold text-[#7C6E66] mt-0.5">
            Vượt qua 3 bài test (60 câu · 90 phút) để mở khóa cấp tiếp theo
          </p>
        </div>

        {/* Quick Level Selector HSK 1 -> HSK 6 (+ 7-9 if unlocked) + HSK 3.0 4-skill Mock */}
        <div className="flex flex-wrap items-center gap-1.5">
          <button
            type="button"
            onClick={() => setShowHsk30Mock(true)}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#FFE4EC] hover:bg-[#FFD0DF] border border-[#F6ADC0] text-xs font-extrabold text-[#9D174D] cursor-pointer mr-1"
          >
            <Play className="w-3 h-3" />
            Thi thử HSK 3.0 ({focusedLevel === '7-9' ? '5 kỹ năng' : '4 kỹ năng'})
          </button>
          {(hsk79Unlocked ? [...EXAM_LEVELS, '7-9'] : EXAM_LEVELS).map((lvl) => {
            const lvlProg = progression.find((p) => p.hsk_level === lvl);
            const unlocked = devMode || (lvlProg?.is_unlocked ?? lvl === '1');
            const selected = focusedLevel === lvl;
            return (
              <button
                key={lvl}
                type="button"
                disabled={!unlocked}
                onClick={() => void setActiveLevel(lvl)}
                className={`px-3 py-1.5 rounded-full border text-xs font-extrabold transition whitespace-nowrap ${
                  selected
                    ? 'bg-[#FFE8CC] border-[#F3C998] text-[#7C3D12] shadow-2xs cursor-pointer'
                    : unlocked
                    ? 'bg-white border-[#EDE2D3] text-[#5C4E46] hover:bg-[#FFF8EE] cursor-pointer'
                    : 'bg-white/50 border-[#EDE2D3] text-[#B8AAA0] cursor-not-allowed'
                }`}
              >
                {!unlocked && <Lock className="w-3 h-3 inline mr-1 -mt-0.5" />}
                HSK {lvl}
              </button>
            );
          })}
        </div>
      </div>

      {/* 3 Equal-Height Test Cards */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4 items-stretch flex-1 min-h-0">
        {/* Card 1: Test 1 */}
        <div className="rounded-3xl border border-[#9CCBFF] bg-[#EAF4FF] p-5 flex flex-col justify-between gap-3 h-full shadow-2xs">
          <div className="space-y-2.5">
            <div className="flex items-center justify-between gap-2">
              <span className="px-2.5 py-0.5 rounded-full bg-white/85 border border-[#9CCBFF] text-[10px] font-extrabold text-[#1D4E78] uppercase tracking-wide">
                20 CÂU · 20 PHÚT
              </span>
              {prog.test1_passed && (
                <span className="px-2.5 py-0.5 rounded-full bg-[#D8F3DC] border border-[#8AD39B] text-[11px] font-extrabold text-[#1B4332]">
                  Đã đậu ✓
                </span>
              )}
            </div>

            <h2 className="text-base font-extrabold text-[#1E3A5F]">
              Test 1: Đọc hiểu & Ngữ pháp
            </h2>

            <p className="text-xs font-semibold text-[#3B5B7E] leading-relaxed">
              10 câu Đọc đúng/sai · 10 câu Sửa lỗi ngữ pháp A/B/C/D.
            </p>

            <div className="flex flex-wrap items-center gap-2 pt-1">
              <span className="px-2.5 py-1 rounded-full bg-white/80 border border-[#9CCBFF]/80 text-[11px] font-extrabold text-[#1D4E78]">
                Cần ≥ 80%
              </span>
              <span className="text-xs font-bold text-[#3B5B7E]">
                Cao nhất:{' '}
                <strong className="text-[#1E3A5F]">
                  {prog.test1_best_score > 0
                    ? `${prog.test1_best_score.toFixed(0)}%`
                    : 'Chưa thi'}
                </strong>
              </span>
            </div>
          </div>

          <button
            type="button"
            onClick={() => setActiveTest({ level: focusedLevel, num: 1 })}
            className="mt-auto w-full inline-flex items-center justify-center gap-1.5 px-4 py-2.5 rounded-full bg-white hover:bg-[#F5FAFF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer shadow-2xs transition"
          >
            <Play className="w-3.5 h-3.5" />
            {prog.test1_best_score > 0 ? 'Làm lại Test 1 →' : 'Bắt đầu Test 1 →'}
          </button>
        </div>

        {/* Card 2: Test 2 */}
        <div className="rounded-3xl border border-[#EED874] bg-[#FFF6D6] p-5 flex flex-col justify-between gap-3 h-full shadow-2xs">
          <div className="space-y-2.5">
            <div className="flex items-center justify-between gap-2">
              <span className="px-2.5 py-0.5 rounded-full bg-white/85 border border-[#EED874] text-[10px] font-extrabold text-[#7A5600] uppercase tracking-wide">
                20 CÂU · 25 PHÚT
              </span>
              {prog.test2_passed && (
                <span className="px-2.5 py-0.5 rounded-full bg-[#D8F3DC] border border-[#8AD39B] text-[11px] font-extrabold text-[#1B4332]">
                  Đã đậu ✓
                </span>
              )}
            </div>

            <h2 className="text-base font-extrabold text-[#5C4100]">
              Test 2: Từ vựng & Ghép câu
            </h2>

            <p className="text-xs font-semibold text-[#7A5E14] leading-relaxed">
              10 câu Điền từ theo ngân hàng gợi ý · 10 câu Sắp xếp câu hoàn chỉnh.
            </p>

            <div className="flex flex-wrap items-center gap-2 pt-1">
              <span className="px-2.5 py-1 rounded-full bg-white/80 border border-[#EED874]/90 text-[11px] font-extrabold text-[#7A5600]">
                Cần ≥ 85%
              </span>
              <span className="text-xs font-bold text-[#7A5E14]">
                Cao nhất:{' '}
                <strong className="text-[#5C4100]">
                  {prog.test2_best_score > 0
                    ? `${prog.test2_best_score.toFixed(0)}%`
                    : 'Chưa thi'}
                </strong>
              </span>
            </div>
          </div>

          {test2Unlocked ? (
            <button
              type="button"
              onClick={() => setActiveTest({ level: focusedLevel, num: 2 })}
              className="mt-auto w-full inline-flex items-center justify-center gap-1.5 px-4 py-2.5 rounded-full bg-white hover:bg-[#FFFDF2] border border-[#EED874] text-xs font-extrabold text-[#7A5600] cursor-pointer shadow-2xs transition"
            >
              <Play className="w-3.5 h-3.5" />
              {prog.test2_best_score > 0 ? 'Làm lại Test 2 →' : 'Bắt đầu Test 2 →'}
            </button>
          ) : (
            <div className="mt-auto w-full inline-flex items-center justify-center gap-1.5 px-4 py-2.5 rounded-full bg-white/65 border border-[#EED874]/70 text-xs font-bold text-[#8A6D1B]">
              <Lock className="w-3.5 h-3.5" />
              Đậu Test 1 để mở
            </div>
          )}
        </div>

        {/* Card 3: Test 3 */}
        <div className="rounded-3xl border border-[#F6ADC0] bg-[#FFEBF0] p-5 flex flex-col justify-between gap-3 h-full shadow-2xs">
          <div className="space-y-2">
            <div className="flex items-center justify-between gap-2">
              <span className="px-2.5 py-0.5 rounded-full bg-white/85 border border-[#F6ADC0] text-[10px] font-extrabold text-[#7D223D] uppercase tracking-wide">
                MỞ CẤP MỚI · 45 PHÚT
              </span>
              {prog.test3_passed && (
                <span className="px-2.5 py-0.5 rounded-full bg-[#D8F3DC] border border-[#8AD39B] text-[11px] font-extrabold text-[#1B4332]">
                  Đã đậu ✓
                </span>
              )}
            </div>

            <div className="flex items-center justify-between gap-2">
              <h2 className="text-base font-extrabold text-[#6B1830]">
                Test 3: Thực chiến gõ câu
              </h2>
              <span className="text-[11px] font-bold text-[#7D223D]">
                {prog.test3_best_score > 0
                  ? `${prog.test3_best_score.toFixed(0)}%`
                  : 'Cần ≥ 85%'}
              </span>
            </div>

            {/* Compact Checklist */}
            <div className="rounded-2xl bg-white/80 border border-[#F6ADC0]/70 p-2.5 space-y-1.5 text-[11px] font-bold">
              <ChecklistRow
                done={prog.test2_passed}
                label="Đậu Test 2 (≥85%)"
              />
              {vocabReq > 0 && (
                <ChecklistRow
                  done={Boolean(prog.test3_unlocked_by_vocab)}
                  label={`≥${vocabReq}% vốn từ (${(prog.studied_percent ?? 0).toFixed(0)}%)`}
                  onAction={() => onSelectLevelAndLearn(focusedLevel)}
                />
              )}
              <ChecklistRow
                done={Boolean(prog.sprint_passed)}
                label={`Đua tốc độ 60s (≥${sprintReq} từ)`}
                onAction={() => onStartTest3Sprint(focusedLevel, sprintReq)}
              />
              <ChecklistRow
                done={Boolean(prog.dictation_passed)}
                label="Nghe chép chính tả (≥5 câu)"
                onAction={() => onOpenStudyTab(focusedLevel, 'dictation')}
              />
              <ChecklistRow
                done={Boolean(prog.measure_quiz_passed)}
                label="Phản xạ 10 giây (≥7/10)"
                onAction={() => onOpenStudyTab(focusedLevel, 'measure_quiz')}
              />
              {needPicture && (
                <ChecklistRow
                  done={Boolean(prog.picture_quiz_passed)}
                  label="Nhìn hình đoán chữ (≥7/10)"
                  onAction={() => onOpenStudyTab(focusedLevel, 'picture_quiz')}
                />
              )}
            </div>
          </div>

          {test3Unlocked ? (
            <button
              type="button"
              onClick={() => setActiveTest({ level: focusedLevel, num: 3 })}
              className="mt-auto w-full inline-flex items-center justify-center gap-1.5 px-4 py-2.5 rounded-full bg-white hover:bg-[#FFF5F7] border border-[#F6ADC0] text-xs font-extrabold text-[#7D223D] cursor-pointer shadow-2xs transition"
            >
              <Play className="w-3.5 h-3.5" />
              {prog.test3_best_score > 0 ? 'Làm lại Test 3 →' : 'Bắt đầu Test 3 →'}
            </button>
          ) : (
            <div className="mt-auto w-full inline-flex items-center justify-center gap-1.5 px-4 py-2.5 rounded-full bg-white/65 border border-[#F6ADC0]/70 text-xs font-bold text-[#8E3C54]">
              <Lock className="w-3.5 h-3.5" />
              Hoàn thành checklist để mở
            </div>
          )}
        </div>
      </div>

      {/* Bottom Recent Exam History Bar */}
      <div className="shrink-0 rounded-2xl bg-white border border-[#EDE2D3] px-4 py-2.5 flex flex-wrap items-center justify-between gap-2 text-xs shadow-2xs">
        <div className="flex items-center gap-2 font-extrabold text-[#5C4E46]">
          <Clock className="w-4 h-4 text-[#8C7B70]" />
          <span>Lịch sử thi gần đây (HSK {focusedLevel}):</span>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          {recentAttempts.length === 0 ? (
            <span className="font-semibold text-[#8C7B70]">Chưa có lượt thi</span>
          ) : (
            recentAttempts.map((a) => {
              const dt = new Date(a.created_at);
              const timeStr = Number.isNaN(dt.getTime())
                ? ''
                : `${String(dt.getHours()).padStart(2, '0')}:${String(dt.getMinutes()).padStart(2, '0')} ${String(dt.getDate()).padStart(2, '0')}/${String(dt.getMonth() + 1).padStart(2, '0')}`;
              const durStr =
                a.duration_sec && a.duration_sec > 0
                  ? `${Math.floor(a.duration_sec / 60)}p${String(a.duration_sec % 60).padStart(2, '0')}s`
                  : '';
              return (
                <div
                  key={a.id}
                  className={`inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full border text-[11px] font-extrabold ${
                    a.passed
                      ? 'bg-[#D8F3DC]/60 border-[#A7DFB2] text-[#1B4332]'
                      : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#5C4E46]'
                  }`}
                >
                  {timeStr && (
                    <span className="text-[10px] font-bold text-[#8C7B70] tabular-nums">
                      {timeStr}
                    </span>
                  )}
                  <span>
                    HSK {a.hsk_level} •{' '}
                    {a.test_number === 99 ? 'HSK 3.0 (4 kỹ năng)' : `Test ${a.test_number}`}:
                  </span>
                  <span
                    className={`px-1.5 py-0.2 rounded-full text-[10px] font-extrabold ${
                      a.passed
                        ? 'bg-[#2E9E5B] text-white'
                        : 'bg-[#FFD6E0] text-[#9D174D]'
                    }`}
                  >
                    {a.score_percent.toFixed(0)}% {a.passed ? 'Đậu' : 'Chưa đậu'}
                  </span>
                  {durStr && (
                    <span className="text-[10px] font-bold text-[#8C7B70] tabular-nums">
                      ({durStr})
                    </span>
                  )}
                  {a.has_detail ? (
                    <button
                      type="button"
                      onClick={() => setHistoryModalAttemptId(a.id)}
                      className="inline-flex items-center gap-1 ml-0.5 px-2 py-0.5 rounded-full bg-[#EAF4FF] hover:bg-[#D7EAFF] border border-[#9CCBFF] text-[10px] font-extrabold text-[#1E5699] cursor-pointer"
                    >
                      <Eye className="w-3 h-3" />
                      Xem lại đề
                    </button>
                  ) : (
                    <span className="text-[10px] font-semibold text-[#9C8D82] ml-0.5">
                      Đã dọn chi tiết
                    </span>
                  )}
                </div>
              );
            })
          )}

          <button
            type="button"
            onClick={() => setHistoryModalAttemptId(null)}
            className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#FFF3DF] hover:bg-[#FFE6BC] border border-[#EED29F] text-[11px] font-extrabold text-[#7A5600] cursor-pointer"
          >
            <History className="w-3.5 h-3.5" />
            Xem tất cả
          </button>
        </div>
      </div>

      {historyModalAttemptId !== undefined && (
        <ExamHistoryModal
          initialAttemptId={historyModalAttemptId}
          onClose={() => setHistoryModalAttemptId(undefined)}
        />
      )}

      {showHsk30Mock && (
        <Hsk30MockExamModal
          hskLevel={focusedLevel}
          onClose={() => setShowHsk30Mock(false)}
          onCompleted={(res) => {
            onProgressionUpdated(res.progress, res.unlocked_next_level);
            void loadRecent();
          }}
        />
      )}

      {activeTest && (
        <LevelTestModal
          hskLevel={activeTest.level}
          testNumber={activeTest.num}
          onClose={() => setActiveTest(null)}
          onCompleted={(res) => {
            onProgressionUpdated(res.progress, res.unlocked_next_level);
            void loadRecent();
          }}
          onGoToLevel={(lvl) => {
            void setActiveLevel(lvl);
            onSelectLevelAndLearn(lvl);
          }}
        />
      )}
    </div>
  );
};

const ChecklistRow: React.FC<{
  done: boolean;
  label: string;
  onAction?: () => void;
}> = ({ done, label, onAction }) => (
  <div className="flex items-center justify-between gap-1.5">
    <span
      className={`inline-flex items-center gap-1.5 min-w-0 truncate ${
        done ? 'text-[#1B4332]' : 'text-[#6E5C53]'
      }`}
    >
      {done ? (
        <CheckCircle2 className="w-3.5 h-3.5 text-[#2E9E5B] shrink-0" />
      ) : (
        <Circle className="w-3.5 h-3.5 text-[#B8AAA0] shrink-0" />
      )}
      <span className="truncate">{label}</span>
    </span>
    {!done && onAction && (
      <button
        type="button"
        onClick={onAction}
        className="px-2 py-0.5 rounded-full bg-[#FFEBF0] hover:bg-[#FFD6E0] border border-[#F6ADC0] text-[10px] font-extrabold text-[#7D223D] shrink-0 cursor-pointer"
      >
        Làm →
      </button>
    )}
  </div>
);
