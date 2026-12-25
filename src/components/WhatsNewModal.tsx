import React, { useEffect } from 'react';
import { CheckCircle2, Sparkles, X } from 'lucide-react';
import appIcon from '../assets/app_icon.png';
import changelogData from '../data/changelog.json';

interface ChangelogEntry {
  date: string;
  title: string;
  items: string[];
}

const CHANGELOG = changelogData as Record<string, ChangelogEntry>;

interface WhatsNewModalProps {
  isOpen: boolean;
  version: string;
  onClose: () => void;
}

export const WhatsNewModal: React.FC<WhatsNewModalProps> = ({
  isOpen,
  version,
  onClose,
}) => {
  useEffect(() => {
    if (!isOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' || e.key === 'Enter') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  const entry = CHANGELOG[version] ?? CHANGELOG['0.1.1'];
  if (!entry) return null;

  return (
    <div className="fixed inset-0 z-[120] flex items-center justify-center p-4 bg-[#2C2018]/45 backdrop-blur-xs">
      <div className="relative max-w-lg w-full rounded-3xl bg-[#FFFDF8] border-2 border-[#EDE2D3] shadow-2xl overflow-hidden flex flex-col max-h-[86vh]">
        {/* Header */}
        <div className="px-6 py-4 bg-gradient-to-r from-[#EAF7EC] via-[#FFF8EE] to-[#FFF3B0]/60 border-b border-[#EDE2D3] flex items-center justify-between gap-3 shrink-0">
          <div className="flex items-center gap-3 min-w-0">
            <img
              src={appIcon}
              alt="Panda HSK 3.0"
              className="w-10 h-10 rounded-2xl object-contain shrink-0"
            />
            <div className="min-w-0">
              <div className="flex items-center gap-2 flex-wrap">
                <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full bg-[#D8F3DC] border border-[#8AD39B] text-[11px] font-extrabold text-[#1B4332]">
                  <Sparkles className="w-3 h-3" />
                  Có gì mới ở v{version}?
                </span>
                <span className="text-[11px] font-bold text-[#8C7B70]">
                  {entry.date}
                </span>
              </div>
              <h2 className="text-base font-extrabold text-[#3E322C] mt-1 truncate">
                {entry.title}
              </h2>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="p-1.5 rounded-full bg-white/80 border border-[#EDE2D3] hover:bg-[#FFEBF0] text-[#7C6E66] cursor-pointer shrink-0"
            aria-label="Đóng"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Body */}
        <div className="p-5 overflow-y-auto space-y-2.5">
          {entry.items.map((item, idx) => (
            <div
              key={idx}
              className="rounded-2xl bg-white border border-[#EDE2D3] px-3.5 py-2.5 flex items-start gap-2.5 text-xs font-semibold text-[#3E322C] leading-relaxed"
            >
              <CheckCircle2 className="w-4 h-4 text-[#2E9E5B] shrink-0 mt-0.5" />
              <span className="min-w-0 flex-1">{item}</span>
            </div>
          ))}
        </div>

        {/* Footer */}
        <div className="px-6 py-3.5 bg-[#FBF4E9]/60 border-t border-[#EDE2D3] flex justify-end shrink-0">
          <button
            type="button"
            onClick={onClose}
            className="px-5 py-2 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-xs font-extrabold text-[#1B4332] cursor-pointer"
          >
            Tuyệt vời, bắt đầu học!
          </button>
        </div>
      </div>
    </div>
  );
};
