import React, { useState } from 'react';
import { Check, Lock, Palette, Sparkles, X } from 'lucide-react';
import { applyPandaTheme, unlockPandaTheme } from '../api/tauri';
import type { PandaProfile } from '../types';
import { PandaLogo } from './PandaLogo';

interface PandaShopModalProps {
  isOpen: boolean;
  onClose: () => void;
  profile: PandaProfile;
  devMode?: boolean;
  onProfileUpdated: (next: PandaProfile) => void;
}

export interface ThemeDef {
  id: string;
  name: string;
  cost: number;
  desc: string;
  bg: string;
  sidebar: string;
  card: string;
  border: string;
  accent: string;
  text: string;
  isDark?: boolean;
}

const THEMES: ThemeDef[] = [
  {
    id: 'cream',
    name: 'Kem Ấm',
    cost: 0,
    desc: 'Mặc định dịu nhẹ, xanh matcha',
    bg: '#FFFBF5',
    sidebar: '#FBF4E9',
    card: '#FFFFFF',
    border: '#EDE2D3',
    accent: '#A7DFB0',
    text: '#3E322C',
  },
  {
    id: 'matcha',
    name: 'Vườn Tre Matcha',
    cost: 50,
    desc: 'Mát mắt, học lâu không mỏi',
    bg: '#EFF8F0',
    sidebar: '#E4F3E6',
    card: '#FFFFFF',
    border: '#CBE5CF',
    accent: '#6BBF82',
    text: '#233B2A',
  },
  {
    id: 'sakura',
    name: 'Hồng Anh Đào',
    cost: 80,
    desc: 'Hồng phấn ngọt ngào, cánh hoa mờ',
    bg: '#FFF1F5',
    sidebar: '#FCE7EE',
    card: '#FFFFFF',
    border: '#F7D1DD',
    accent: '#F49AB1',
    text: '#4A2631',
  },
  {
    id: 'sky',
    name: 'Mây Xanh Dịu',
    cost: 120,
    desc: 'Tươi sáng, tăng sự tập trung',
    bg: '#EFF6FF',
    sidebar: '#E3EEFE',
    card: '#FFFFFF',
    border: '#C8DDFB',
    accent: '#7EB6F5',
    text: '#1E324A',
  },
  {
    id: 'sunny',
    name: 'Vàng Nắng Ấm',
    cost: 180,
    desc: 'Ấm áp, tràn đầy năng lượng',
    bg: '#FFFBEB',
    sidebar: '#FEF3C7',
    card: '#FFFFFF',
    border: '#F4DE9A',
    accent: '#F5C451',
    text: '#473514',
  },
  {
    id: 'lavender',
    name: 'Tím Oải Hương',
    cost: 250,
    desc: 'Êm dịu, thư giãn đầu óc',
    bg: '#F5F2FF',
    sidebar: '#ECE6FE',
    card: '#FFFFFF',
    border: '#D9CEF9',
    accent: '#B29AF5',
    text: '#31264D',
  },
  {
    id: 'peach_sunset',
    name: 'Cam Đào Hoàng Hôn',
    cost: 350,
    desc: 'Pastel cam đào ấm áp, dễ đọc',
    bg: '#FFF1E8',
    sidebar: '#FFE8DB',
    card: '#FFFFFF',
    border: '#F59A6E',
    accent: '#F59A6E',
    text: '#3F2E28',
  },
  {
    id: 'gold',
    name: 'Hoàng Kim HSK 9',
    cost: 500,
    desc: 'Ánh kem vàng champagne đỉnh cao',
    bg: '#FDF8EE',
    sidebar: '#F8EED8',
    card: '#FFFDF7',
    border: '#E5C77B',
    accent: '#D9A441',
    text: '#423012',
  },
];

export const PandaShopModal: React.FC<PandaShopModalProps> = ({
  isOpen,
  onClose,
  profile,
  devMode = false,
  onProfileUpdated,
}) => {
  const [busyId, setBusyId] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  if (!isOpen) return null;

  const handleAction = async (theme: ThemeDef) => {
    setErrorMsg(null);
    setBusyId(theme.id);
    try {
      const unlocked = profile.unlocked_themes.includes(theme.id);
      if (!unlocked) {
        const next = await unlockPandaTheme(theme.id, devMode);
        onProfileUpdated(next);
      } else if (profile.active_theme !== theme.id) {
        const next = await applyPandaTheme(theme.id, devMode);
        onProfileUpdated(next);
      }
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setBusyId(null);
    }
  };

  return (
    <div className="fixed inset-0 z-50 bg-black/40 backdrop-blur-[2px] flex items-center justify-center p-4">
      <div className="w-full max-w-3xl max-h-[86vh] flex flex-col rounded-3xl bg-[#FFFBF5] border-2 border-[#EDE2D3] shadow-xl overflow-hidden">
        {/* Header */}
        <div className="px-5 py-3.5 bg-[#FBF4E9] border-b border-[#EDE2D3] flex items-center justify-between gap-3">
          <div className="flex items-center gap-3 min-w-0">
            <div className="hidden sm:block w-52 shrink-0">
              <PandaLogo bambooLeaves={profile.bamboo_leaves} />
            </div>
            <div className="min-w-0">
              <h2 className="text-base sm:text-lg font-extrabold text-[#3E322C] flex items-center gap-2">
                <Palette className="w-5 h-5 text-[#E85D75] shrink-0" />
                <span className="truncate">Bộ sưu tập Hình nền & Giao diện</span>
              </h2>
              <p className="text-xs font-semibold text-[#7C6E66]">
                Mở khóa các bảng màu dịu mắt bằng lá tre tích lũy khi học
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2 shrink-0">
            <div className="px-3 py-1.5 rounded-full bg-[#D8F3DC] border border-[#A7DFB2] text-xs font-extrabold text-[#1B4332]">
              Hiện có: {profile.bamboo_leaves} lá tre
            </div>
            <button
              type="button"
              onClick={onClose}
              className="p-2 rounded-full bg-white border border-[#EDE2D3] text-[#7C6E66] hover:bg-[#F3EBE1] cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Body */}
        <div className="p-5 overflow-y-auto space-y-4">
          <div className="rounded-2xl bg-[#FFF9D6]/80 border border-[#EED874] px-4 py-2.5 text-xs font-bold text-[#6B5000] flex items-center gap-2">
            <Sparkles className="w-4 h-4 shrink-0 text-[#D97706]" />
            <span>
              {devMode
                ? 'Chế độ xem trước đang bật: Bạn có thể bấm dùng thử MIỄN PHÍ toàn bộ 8 giao diện!'
                : 'Kiếm lá tre: Học từ (+2), Đạt mục tiêu ngày (+15), Gõ đúng (+2, Combo x5 thêm +5), Đậu Test 1/2/3 (+30/+40/+80).'}
            </span>
          </div>

          {errorMsg && (
            <div className="rounded-xl bg-[#FFD6E0] border border-[#F6ADC0] px-3.5 py-2 text-xs font-extrabold text-[#7A1C35]">
              {errorMsg}
            </div>
          )}

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
            {THEMES.map((theme) => {
              const unlocked = profile.unlocked_themes.includes(theme.id);
              const isActive = profile.active_theme === theme.id;
              const canAfford = devMode || profile.bamboo_leaves >= theme.cost;

              return (
                <div
                  key={theme.id}
                  className={`rounded-2xl border p-3.5 flex items-center justify-between gap-3 transition ${
                    isActive
                      ? 'bg-[#D8F3DC]/45 border-[#52B788] ring-2 ring-[#52B788]/30'
                      : 'bg-white border-[#EDE2D3]'
                  }`}
                >
                  <div className="flex items-center gap-3 min-w-0">
                    {/* Mini Theme Swatch Preview */}
                    <div
                      style={{
                        backgroundColor: theme.bg,
                        borderColor: theme.border,
                      }}
                      className="w-16 h-12 rounded-xl border-2 shrink-0 overflow-hidden flex shadow-2xs"
                    >
                      <div
                        style={{
                          backgroundColor: theme.sidebar,
                          borderColor: theme.border,
                        }}
                        className="w-4 h-full border-r"
                      />
                      <div className="flex-1 p-1.5 flex flex-col justify-between">
                        <div
                          style={{
                            backgroundColor: theme.card,
                            borderColor: theme.border,
                          }}
                          className="w-full h-4 rounded-sm border flex items-center px-1 gap-0.5"
                        >
                          <span
                            style={{ backgroundColor: theme.text }}
                            className="w-4 h-1 rounded-full opacity-70"
                          />
                        </div>
                        <div className="flex items-center justify-end gap-1">
                          <span
                            style={{ backgroundColor: theme.accent }}
                            className="w-3.5 h-2 rounded-full"
                          />
                        </div>
                      </div>
                    </div>

                    <div className="min-w-0">
                      <div className="text-sm font-extrabold text-[#3E322C] truncate">
                        {theme.name}
                      </div>
                      <div className="text-[11px] font-semibold text-[#7C6E66] truncate">
                        {theme.desc}
                      </div>
                    </div>
                  </div>

                  <button
                    type="button"
                    disabled={busyId === theme.id || isActive || (!unlocked && !canAfford)}
                    onClick={() => void handleAction(theme)}
                    className={`px-3 py-1.5 rounded-full border text-xs font-extrabold shrink-0 transition cursor-pointer disabled:cursor-not-allowed ${
                      isActive
                        ? 'bg-[#1B4332] border-[#1B4332] text-white'
                        : unlocked
                        ? 'bg-[#CFE8FF] hover:bg-[#B8DCFF] border-[#9CCBFF] text-[#1D4E78]'
                        : canAfford
                        ? 'bg-[#FFF3B0] hover:bg-[#FCEB8A] border-[#E5C95C] text-[#5C4E46]'
                        : 'bg-[#F3EBE1] border-[#DFD2C3] text-[#8C7B70] opacity-75'
                    }`}
                  >
                    {isActive ? (
                      <span className="inline-flex items-center gap-1">
                        <Check className="w-3.5 h-3.5" /> Đang dùng
                      </span>
                    ) : unlocked ? (
                      'Áp dụng'
                    ) : devMode ? (
                      'Dùng thử'
                    ) : (
                      <span className="inline-flex items-center gap-1">
                        {!canAfford && <Lock className="w-3 h-3" />}
                        {theme.cost} lá tre
                      </span>
                    )}
                  </button>
                </div>
              );
            })}
          </div>
        </div>
      </div>
    </div>
  );
};
