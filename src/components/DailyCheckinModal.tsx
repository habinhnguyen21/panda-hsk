import React, { useEffect, useState } from 'react';
import { Check, Flame, Trophy, X } from 'lucide-react';
import { getStudyHeatmap } from '../api/tauri';
import type { HeatmapDay, StudyHeatmapResponse } from '../types';

interface DailyCheckinModalProps {
  isOpen: boolean;
  onClose: () => void;
}

const WEEK_LABELS = ['T2', 'T3', 'T4', 'T5', 'T6', 'T7', 'CN'];

export const DailyCheckinModal: React.FC<DailyCheckinModalProps> = ({
  isOpen,
  onClose,
}) => {
  const [data, setData] = useState<StudyHeatmapResponse | null>(null);

  useEffect(() => {
    if (!isOpen) return;
    void getStudyHeatmap(14)
      .then((res) => setData(res))
      .catch(() => setData(null));
  }, [isOpen]);

  useEffect(() => {
    if (!isOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Enter' || e.key === 'Escape') {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  // Build Monday..Sunday slots for the current week
  const now = new Date();
  const mondayOffset = (now.getDay() + 6) % 7;
  const monday = new Date(now);
  monday.setDate(now.getDate() - mondayOffset);

  const dayMap = new Map<string, HeatmapDay>();
  for (const d of data?.days ?? []) {
    dayMap.set(d.date, d);
  }

  const todayIso = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`;

  const weekSlots = WEEK_LABELS.map((label, idx) => {
    const d = new Date(monday);
    d.setDate(monday.getDate() + idx);
    const iso = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
    const info = dayMap.get(iso);
    const isToday = iso === todayIso;
    const isFuture = iso > todayIso;
    const studied = Boolean(info && (info.reviewed_count > 0 || info.lessons_completed > 0));
    return { label, iso, isToday, isFuture, studied };
  });

  return (
    <div className="fixed inset-0 z-[105] flex items-center justify-center p-4 bg-[#2C2018]/45 backdrop-blur-xs">
      <div className="relative w-full max-w-md rounded-3xl bg-[#FFFDF7] border-2 border-[#A7DFB2] shadow-2xl p-6 text-center space-y-4">
        <button
          type="button"
          aria-label="Đóng"
          onClick={onClose}
          className="absolute top-3.5 right-3.5 p-1.5 rounded-full bg-white border border-[#EDE2D3] text-[#7C6E66] hover:bg-[#F3EBE1] cursor-pointer"
        >
          <X className="w-4 h-4" />
        </button>

        <div className="w-14 h-14 mx-auto rounded-2xl bg-[#D8F3DC] border border-[#8AD39B] flex items-center justify-center text-[#1B4332]">
          <Flame className="w-8 h-8 text-[#2E9E5B]" />
        </div>

        <div className="space-y-1">
          <h2 className="text-xl font-extrabold text-[#3E322C]">
            Điểm danh ngày thứ {Math.max(1, data?.current_streak ?? 1)}!
          </h2>
          <p className="text-xs font-semibold text-[#7C6E66]">
            Duy trì thói quen mỗi ngày để giữ chuỗi bứt phá HSK 3.0
          </p>
        </div>

        {/* 7-day Monday -> Sunday strip */}
        <div className="grid grid-cols-7 gap-2 pt-1">
          {weekSlots.map((slot) => (
            <div key={slot.label} className="flex flex-col items-center gap-1.5">
              <span
                className={`text-[11px] font-extrabold ${
                  slot.isToday ? 'text-[#2E9E5B]' : 'text-[#7C6E66]'
                }`}
              >
                {slot.label}
              </span>
              <div
                className={`w-10 h-10 rounded-2xl border-2 flex items-center justify-center transition ${
                  slot.studied
                    ? 'bg-[#D8F3DC] border-[#52B788] text-[#1B4332]'
                    : slot.isFuture
                    ? 'bg-[#F5EFE6]/60 border-[#EDE2D3] text-[#C2B5A7]'
                    : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#B8A99A]'
                } ${slot.isToday ? 'ring-2 ring-[#52B788]/45 scale-105' : ''}`}
              >
                {slot.studied ? (
                  <Check className="w-4 h-4 stroke-[3]" />
                ) : (
                  <span className="w-2 h-2 rounded-full bg-current opacity-40" />
                )}
              </div>
            </div>
          ))}
        </div>

        <div className="flex items-center justify-center gap-3 text-xs font-extrabold text-[#5C4E46]">
          <span className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#FFF3B0] border border-[#EED874] text-[#7A5600]">
            <Trophy className="w-3.5 h-3.5" />
            Kỷ lục: {data?.longest_streak ?? 0} ngày
          </span>
        </div>

        <button
          type="button"
          onClick={onClose}
          className="w-full py-3 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-sm font-extrabold shadow-sm cursor-pointer transition"
        >
          Tuyệt vời!
        </button>
      </div>
    </div>
  );
};
