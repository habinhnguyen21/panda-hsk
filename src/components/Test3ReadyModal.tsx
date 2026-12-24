import React from 'react';
import { Sparkles, Trophy, X } from 'lucide-react';
import pandaGoldenTicketImg from '../assets/panda_golden_ticket.png';
import { nextHskLevelLabel } from '../utils/test3Ready';

interface Test3ReadyModalProps {
  level: string | null;
  displayName?: string;
  onGoToExam: () => void;
  onDismiss: () => void;
}

export const Test3ReadyModal: React.FC<Test3ReadyModalProps> = ({
  level,
  displayName,
  onGoToExam,
  onDismiss,
}) => {
  if (!level) return null;

  const learner = displayName?.trim() || 'bạn';
  const nextLabel = nextHskLevelLabel(level);

  return (
    <div className="fixed inset-0 z-[115] flex items-center justify-center p-4 bg-[#2C2018]/45 backdrop-blur-xs">
      <div className="relative max-w-md w-full rounded-3xl bg-gradient-to-b from-[#FFFDF7] via-[#FFF8DE] to-[#EBF9EE] border-2 border-[#EED874] shadow-2xl px-6 pt-20 pb-6 text-center mt-10">
        {/* Soft golden glow */}
        <div
          aria-hidden="true"
          className="absolute -top-16 left-1/2 -translate-x-1/2 w-40 h-40 rounded-full bg-[#FDE68A]/55 blur-xl pointer-events-none"
        />

        {/* Golden Ticket Panda Sticker */}
        <img
          src={pandaGoldenTicketImg}
          alt="Panda Golden Ticket"
          className="absolute -top-24 left-1/2 -translate-x-1/2 z-20 w-40 h-40 object-contain opacity-100 mix-blend-normal drop-shadow-[0_6px_12px_rgba(0,0,0,0.18)] select-none pointer-events-none"
          draggable={false}
        />

        <button
          type="button"
          aria-label="Đóng"
          onClick={onDismiss}
          className="absolute top-3.5 right-3.5 p-1.5 rounded-full bg-white/85 hover:bg-white border border-[#EDE2D3] text-[#7C6E66] cursor-pointer"
        >
          <X className="w-4 h-4" />
        </button>

        {/* Small decorative stars */}
        <div className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[#FFF3B0] border border-[#EED874] text-[11px] font-extrabold text-[#7A5600] mb-2">
          <Sparkles className="w-3.5 h-3.5 text-[#D97706]" />
          VÉ VÀNG THI NÂNG CẤP
        </div>

        <h2 className="text-xl font-extrabold text-[#3E322C]">
          Đã đủ điều kiện thi nâng cấp!
        </h2>

        <p className="text-xs sm:text-sm font-semibold text-[#5C4E46] mt-2 leading-relaxed">
          Chúc mừng <strong className="text-[#1B4332]">{learner}</strong>! Bạn đã hoàn
          thành đủ mọi điều kiện của <strong>HSK {level}</strong> — sẵn sàng chinh
          phục <strong>Test 3</strong> để mở khóa <strong>{nextLabel}</strong> chưa?
        </p>

        <div className="mt-5 flex flex-col sm:flex-row items-center gap-2.5">
          <button
            type="button"
            onClick={onGoToExam}
            className="w-full sm:flex-1 inline-flex items-center justify-center gap-1.5 px-5 py-2.5 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-xs sm:text-sm font-extrabold shadow-sm cursor-pointer transition"
          >
            <Trophy className="w-4 h-4" />
            Thi Test 3 ngay →
          </button>
          <button
            type="button"
            onClick={onDismiss}
            className="w-full sm:w-auto px-5 py-2.5 rounded-full bg-white hover:bg-[#FFFBF5] border border-[#EDE2D3] text-xs sm:text-sm font-extrabold text-[#7C6E66] cursor-pointer transition"
          >
            Để sau
          </button>
        </div>
      </div>
    </div>
  );
};
