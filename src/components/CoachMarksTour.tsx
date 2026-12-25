import React, { useEffect, useState } from 'react';
import { ArrowLeft, ArrowRight, Sparkles, X } from 'lucide-react';

interface CoachMarksTourProps {
  isOpen: boolean;
  onFinish: () => void;
}

interface TourStep {
  target: string;
  title: string;
  desc: string;
}

const TOUR_STEPS: TourStep[] = [
  {
    target: 'panda-logo',
    title: '1. Bé Gấu Trúc & Chọn Giao Diện',
    desc: 'Bấm vào bé gấu trúc để mở bảng Chọn giao diện (8 chủ đề) miễn phí và đổi màu nền theo sở thích của bạn.',
  },
  {
    target: 'nav-learn_type',
    title: '2. Học tập (Lô 5 từ xen kẽ)',
    desc: 'Mỗi bài học chia thành các lô 5 từ với 3 vòng: Nạp lý thuyết → Gõ kiểm tra → Nghe chép, tự động lưu SRS.',
  },
  {
    target: 'nav-translation',
    title: '3. Luyện dịch song chiều',
    desc: 'Luyện dịch Trung ↔ Việt từ câu ví dụ thực tế theo đúng cấp độ của bạn, hỗ trợ nghe chậm 0.75x.',
  },
  {
    target: 'nav-dictionary',
    title: '4. Kho từ & Cặp dễ nhầm',
    desc: 'Tra cứu 11.000 từ siêu tốc bằng FTS5, lọc theo chủ đề và xem thẻ so sánh Cặp từ dễ nhầm / Bẫy Hán-Việt.',
  },
  {
    target: 'btn-settings',
    title: '5. Cài đặt & Sao lưu',
    desc: 'Nạp thêm từ JSON, sao lưu/khôi phục tiến độ (user.db), quản lý audio offline hoặc xem lại hướng dẫn tại đây.',
  },
];

export const CoachMarksTour: React.FC<CoachMarksTourProps> = ({
  isOpen,
  onFinish,
}) => {
  const [stepIdx, setStepIdx] = useState(0);
  const [rect, setRect] = useState<DOMRect | null>(null);

  useEffect(() => {
    if (!isOpen) return;
    setStepIdx(0);
  }, [isOpen]);

  useEffect(() => {
    if (!isOpen) return;
    const updatePos = () => {
      const step = TOUR_STEPS[stepIdx];
      const el = document.querySelector(`[data-tour="${step.target}"]`);
      if (el) {
        setRect(el.getBoundingClientRect());
      } else {
        setRect(null);
      }
    };
    updatePos();
    window.addEventListener('resize', updatePos);
    return () => window.removeEventListener('resize', updatePos);
  }, [isOpen, stepIdx]);

  if (!isOpen) return null;

  const step = TOUR_STEPS[stepIdx];
  const topPos = rect
    ? Math.min(Math.max(16, rect.top), window.innerHeight - 220)
    : 80;
  const leftPos = rect ? Math.min(rect.right + 16, window.innerWidth - 340) : 260;

  return (
    <div className="fixed inset-0 z-50 pointer-events-auto">
      <div className="absolute inset-0 bg-black/30" onClick={onFinish} />

      {/* Highlight Box */}
      {rect && (
        <div
          className="fixed rounded-2xl border-2 border-[#FFD166] ring-4 ring-[#FFD166]/35 pointer-events-none transition-all duration-200"
          style={{
            top: rect.top - 4,
            left: rect.left - 4,
            width: rect.width + 8,
            height: rect.height + 8,
          }}
        />
      )}

      {/* Pastel Coach Mark Card */}
      <div
        className="fixed w-80 max-w-[90vw] rounded-3xl bg-[#FFFBF5] border-2 border-[#EED874] p-4 shadow-xl space-y-3 transition-all duration-200"
        style={{ top: topPos, left: leftPos }}
      >
        <div className="flex items-start justify-between gap-2">
          <div className="flex items-center gap-1.5 text-sm font-extrabold text-[#3E322C]">
            <Sparkles className="w-4 h-4 text-[#D97706] shrink-0" />
            <span>{step.title}</span>
          </div>
          <button
            type="button"
            onClick={onFinish}
            className="p-1 rounded-full hover:bg-[#F3EBE1] text-[#7C6E66] cursor-pointer"
            title="Bỏ qua tour"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <p className="text-xs font-semibold text-[#5C4E46] leading-relaxed">
          {step.desc}
        </p>

        <div className="flex items-center justify-between pt-1">
          <button
            type="button"
            onClick={onFinish}
            className="text-[11px] font-bold text-[#8C7B70] hover:text-[#3E322C] cursor-pointer"
          >
            Bỏ qua tour
          </button>

          <div className="flex items-center gap-1.5">
            {stepIdx > 0 && (
              <button
                type="button"
                onClick={() => setStepIdx((i) => i - 1)}
                className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-white border border-[#EDE2D3] text-xs font-bold text-[#5C4E46] cursor-pointer"
              >
                <ArrowLeft className="w-3 h-3" />
                Lùi
              </button>
            )}
            {stepIdx + 1 < TOUR_STEPS.length ? (
              <button
                type="button"
                onClick={() => setStepIdx((i) => i + 1)}
                className="inline-flex items-center gap-1 px-3.5 py-1 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-xs font-extrabold text-[#1B4332] cursor-pointer"
              >
                Tiếp <ArrowRight className="w-3 h-3" />
              </button>
            ) : (
              <button
                type="button"
                onClick={onFinish}
                className="px-3.5 py-1 rounded-full bg-[#FFF3B0] hover:bg-[#FCEB8A] border border-[#E5C95C] text-xs font-extrabold text-[#7A5600] cursor-pointer"
              >
                Xong! Bắt đầu học
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
