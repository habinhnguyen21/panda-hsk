import React from 'react';
import {
  AlertTriangle,
  AudioLines,
  BookOpen,
  Crown,
  FolderSearch,
  Home,
  Languages,
  Settings,
  Sparkles,
  Trophy,
} from 'lucide-react';
import type { LevelProgressState, NavTab, PandaProfile } from '../types';
import { isTest3ReadyForLevel } from '../utils/test3Ready';
import { useAppVersion } from '../utils/useAppVersion';
import { PandaLogo } from './PandaLogo';

interface SidebarProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  selectedLevel: string;
  onSelectLevel: (level: string) => void;
  progression: LevelProgressState[];
  devMode: boolean;
  reviewedToday: number;
  dailyGoal?: number;
  dueToday?: number;
  streak: number;
  weakWordsCount: number;
  pandaProfile: PandaProfile;
  onOpenPandaShop: () => void;
  onOpenSettings: () => void;
}

const NAV_ITEMS: {
  id: NavTab;
  label: string;
  icon: React.FC<{ className?: string }>;
  activeBg: string;
  activeBorder: string;
  idleBg: string;
}[] = [
  {
    id: 'overview',
    label: 'Tổng quan',
    icon: Home,
    activeBg: 'bg-[#FFE8CC]',
    activeBorder: 'border-[#F3C998]',
    idleBg: 'hover:bg-[#FFF3E3]',
  },
  {
    id: 'learn_type',
    label: 'Học tập',
    icon: BookOpen,
    activeBg: 'bg-[#D8F3DC]',
    activeBorder: 'border-[#A7DFB2]',
    idleBg: 'hover:bg-[#EAF9ED]',
  },
  {
    id: 'translation',
    label: 'Luyện dịch',
    icon: Languages,
    activeBg: 'bg-[#FFE8CC]',
    activeBorder: 'border-[#F3C998]',
    idleBg: 'hover:bg-[#FFF6EB]',
  },
  {
    id: 'pinyin',
    label: 'Ghép âm',
    icon: AudioLines,
    activeBg: 'bg-[#E9D8FD]',
    activeBorder: 'border-[#C9A9F2]',
    idleBg: 'hover:bg-[#F3EBFF]',
  },
  {
    id: 'dictionary',
    label: 'Kho từ',
    icon: FolderSearch,
    activeBg: 'bg-[#FFF3B0]',
    activeBorder: 'border-[#EED874]',
    idleBg: 'hover:bg-[#FFF9D6]',
  },
  {
    id: 'exam',
    label: 'Thi lên cấp',
    icon: Trophy,
    activeBg: 'bg-[#FFE8CC]',
    activeBorder: 'border-[#F3C998]',
    idleBg: 'hover:bg-[#FFF3E3]',
  },
  {
    id: 'weak_words',
    label: 'Từ hay sai',
    icon: AlertTriangle,
    activeBg: 'bg-[#FFD6E0]',
    activeBorder: 'border-[#F6ADC0]',
    idleBg: 'hover:bg-[#FFEBF0]',
  },
];

const HSK_FILTER_LEVELS = [
  { value: 'all', label: 'Tất cả' },
  { value: '1', label: 'HSK 1' },
  { value: '2', label: 'HSK 2' },
  { value: '3', label: 'HSK 3' },
  { value: '4', label: 'HSK 4' },
  { value: '5', label: 'HSK 5' },
  { value: '6', label: 'HSK 6' },
  { value: '7-9', label: 'HSK 7–9' },
];

export const Sidebar: React.FC<SidebarProps> = ({
  activeTab,
  onSelectTab,
  selectedLevel,
  onSelectLevel,
  progression,
  devMode,
  reviewedToday,
  dailyGoal = 10,
  dueToday = 0,
  streak,
  weakWordsCount,
  pandaProfile,
  onOpenPandaShop,
  onOpenSettings,
}) => {
  const pct = Math.min(100, Math.round((reviewedToday / dailyGoal) * 100));
  const isHsk6Completed = Boolean(
    progression.find((p) => p.hsk_level === '7-9')?.is_unlocked
  );
  const showHsk79Tab = devMode || isHsk6Completed;
  const visibleFilterLevels = showHsk79Tab
    ? HSK_FILTER_LEVELS
    : HSK_FILTER_LEVELS.filter((l) => l.value !== '7-9');

  const appVersion = useAppVersion();
  const activeProg = progression.find((p) => p.hsk_level === selectedLevel);
  const showExamReadyDot =
    Boolean(activeProg) &&
    !activeProg?.test3_passed &&
    isTest3ReadyForLevel(activeProg, selectedLevel);

  return (
    <aside className="w-56 xl:w-64 h-full shrink-0 bg-[#FBF4E9] border-r border-[#EDE2D3] flex flex-col justify-between gap-2 p-3 overflow-hidden select-none">
      <div className="flex flex-col gap-3 min-h-0 flex-1">
        <div data-tour="panda-logo">
          <PandaLogo
            bambooLeaves={pandaProfile.bamboo_leaves}
            onClick={onOpenPandaShop}
          />
        </div>

        {/* Navigation Items */}
        <nav className="space-y-1.5 min-h-0 overflow-y-auto pr-0.5">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const isActive = activeTab === item.id;

  return (
              <button
                key={item.id}
                data-tour={`nav-${item.id}`}
                onClick={() => onSelectTab(item.id)}
                className={`w-full flex items-center gap-2.5 px-3 py-2 rounded-2xl border text-[14px] font-bold transition-all cursor-pointer ${
                  isActive
                    ? `${item.activeBg} ${item.activeBorder} text-[#3E322C] shadow-xs`
                    : `bg-white/75 border-[#EDE2D3] text-[#5C4E46] ${item.idleBg}`
                }`}
              >
                <span className="p-1.5 rounded-xl bg-white/80 border border-[#EDE2D3]/80 shrink-0">
                  <Icon className="w-4 h-4 text-[#3E322C]" />
                </span>
                <span className="flex-1 text-left whitespace-nowrap shrink-0">{item.label}</span>
                {item.id === 'learn_type' && dueToday > 0 && (
                  <span className="px-2 py-0.5 rounded-full bg-[#2E9E5B] text-white text-[10px] font-extrabold leading-tight shrink-0">
                    {dueToday > 99 ? '99+' : dueToday}
                  </span>
                )}
                {item.id === 'exam' && showExamReadyDot && (
                  <span
                    title={`Test 3 (HSK ${selectedLevel}) đã đủ điều kiện thi!`}
                    className="w-2.5 h-2.5 rounded-full bg-[#2E9E5B] ring-2 ring-[#FFF3B0] animate-pulse shrink-0"
                  />
                )}
                {item.id === 'weak_words' && weakWordsCount > 0 && (
                  <span className="px-2 py-0.5 rounded-full bg-[#E63946] text-white text-[10px] font-extrabold leading-tight shrink-0">
                    {weakWordsCount > 20 ? 'Top 20' : weakWordsCount}
                  </span>
                )}
              </button>
            );
          })}

          {showHsk79Tab && (
            <button
              type="button"
              onClick={() => onSelectTab('hsk79')}
              className={`w-full flex items-center justify-between gap-2 px-3 py-2 rounded-full border text-[13px] font-extrabold transition-all cursor-pointer ${
                activeTab === 'hsk79'
                  ? 'bg-[#F8EED8] border-[#D9A441] text-[#614920] shadow-xs'
                  : 'bg-[#FDF8EE]/80 border-[#E5C77B] text-[#7A5600] hover:bg-[#F8EED8]'
              }`}
            >
              <span className="flex items-center gap-2 min-w-0 whitespace-nowrap">
                <Crown className="w-4 h-4 shrink-0 text-[#D9A441]" />
                <span className="whitespace-nowrap">HSK 7–9</span>
              </span>
              <span className="px-1.5 py-0.5 rounded-full bg-[#FFF3B0] border border-[#E5C77B] text-[9px] font-extrabold text-[#7A5600]">
                VIP
              </span>
            </button>
          )}
        </nav>

        {/* Compact 1-line Active HSK Level Selector */}
        <div className="bg-white/80 rounded-2xl border border-[#EDE2D3] px-3 py-2 flex items-center justify-between gap-2 shrink-0">
          <span className="text-[11px] font-extrabold uppercase tracking-wider text-[#8C7B70] whitespace-nowrap">
            Đang học:
          </span>
          <select
            value={selectedLevel}
            onChange={(e) => onSelectLevel(e.target.value)}
            className="flex-1 min-w-0 rounded-full bg-[#FFF3B0]/70 border border-[#E5C95C] px-2.5 py-1 text-xs font-extrabold text-[#3E322C] outline-none cursor-pointer"
          >
            {visibleFilterLevels.map((lvl) => {
              const isUnlocked =
                lvl.value === 'all' ||
                lvl.value === '1' ||
                devMode ||
                Boolean(progression.find((p) => p.hsk_level === lvl.value)?.is_unlocked);

  return (
                <option key={lvl.value} value={lvl.value} disabled={!isUnlocked}>
                  {isUnlocked ? lvl.label : `${lvl.label} (Khóa)`}
                </option>
              );
            })}
          </select>
        </div>
      </div>

      {/* Daily Goal Card + Compact Settings Button */}
      <div className="bg-white rounded-2xl border border-[#EDE2D3] p-3 shadow-2xs shrink-0 space-y-2">
        <div className="flex items-center justify-between gap-1">
          <span className="text-[12px] font-extrabold text-[#3E322C]">
            Mục tiêu hôm nay
          </span>
          <span className="inline-flex items-center gap-1 rounded-full bg-[#FFF3B0] px-2 py-0.5 text-[10px] font-extrabold text-[#8A6200] border border-[#F0D975]">
            <Sparkles className="w-3 h-3" />
            Combo x{streak}
          </span>
        </div>

        <div className="w-full h-2 rounded-full bg-[#F3E9DC] overflow-hidden">
          <div
            className="h-full rounded-full bg-gradient-to-r from-[#8CD790] to-[#52B788] transition-all duration-300"
            style={{ width: `${pct}%` }}
          />
        </div>

        <div className="flex items-center justify-between text-[11px] font-bold">
          <span className="text-[#7C6E66]">
            {reviewedToday}/{dailyGoal} từ
          </span>
          <span className="text-[#2E9E5B]">{pct}%</span>
        </div>

        <button
          data-tour="btn-settings"
          onClick={onOpenSettings}
          className="w-full flex items-center justify-center gap-1.5 px-3 py-1.5 rounded-full bg-[#FFFBF5] hover:bg-[#CFE8FF]/50 border border-[#EDE2D3] text-[12px] font-bold text-[#5C4E46] transition cursor-pointer"
        >
          <Settings className="w-3.5 h-3.5" />
          Cài đặt
        </button>

        <div className="text-[10px] opacity-60 text-center font-bold text-[#7C6E66]">
          v{appVersion}
        </div>
      </div>
    </aside>
  );
};
