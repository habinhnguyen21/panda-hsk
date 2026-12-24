import React, { useEffect } from 'react';
import { BookOpen, Layers, PenTool, Trophy, X } from 'lucide-react';
import pandaBeginnerImg from '../assets/panda_beginner.png';
import pandaIntermediateImg from '../assets/panda_intermediate.png';
import pandaKingImg from '../assets/panda_king.png';

interface LevelUnlockModalProps {
  level: string | null;
  displayName?: string;
  onEnterLevel: (level: string) => void;
  onStayOverview: () => void;
}

interface LevelMeta {
  newWords: string;
  totalWords: string;
  handwriting: string;
  tier: 'beginner' | 'intermediate' | 'advanced';
}

const LEVEL_META: Record<string, LevelMeta> = {
  '2': { newWords: '+200', totalWords: '500', handwriting: '100', tier: 'beginner' },
  '3': { newWords: '+500', totalWords: '1.000', handwriting: '250', tier: 'beginner' },
  '4': { newWords: '+1.000', totalWords: '2.000', handwriting: '400', tier: 'intermediate' },
  '5': { newWords: '+1.600', totalWords: '3.600', handwriting: '550', tier: 'intermediate' },
  '6': { newWords: '+1.800', totalWords: '5.400', handwriting: '700', tier: 'intermediate' },
  '7-9': { newWords: '+5.600', totalWords: '11.000', handwriting: '1.200', tier: 'advanced' },
};

const CONFETTI_COLORS_BEGINNER = ['#6BBF82', '#8AD39B', '#FBBF24', '#FDE68A', '#F9A8D4'];
const CONFETTI_COLORS_INTERMEDIATE = ['#F59A6E', '#FB7185', '#FBBF24', '#FDBA74', '#FDE68A'];
const CONFETTI_COLORS_GOLD = ['#FBBF24', '#FDE68A', '#F59E0B', '#FFFBEB', '#FCD34D'];

type ParticleKind = 'star' | 'leaf' | 'flower' | 'petal' | 'confetti';

const PARTICLES = Array.from({ length: 50 }, (_, i) => ({
  id: i,
  left: `${(i * 19 + (i % 5) * 3) % 98}%`,
  size: 10 + (i % 8) * 2, // 10px - 24px
  duration: `${3.0 + (i % 7) * 0.45}s`,
  delay: `${-((i % 10) * 0.45)}s`,
  sway: `${(i % 2 === 0 ? 1 : -1) * (16 + (i % 4) * 9)}px`,
  swayEnd: `${(i % 2 === 0 ? -1 : 1) * (12 + (i % 3) * 6)}px`,
  slot: i % 3,
}));

export const LevelUnlockModal: React.FC<LevelUnlockModalProps> = ({
  level,
  displayName,
  onEnterLevel,
  onStayOverview,
}) => {
  const meta = level ? LEVEL_META[level] : null;

  useEffect(() => {
    if (!level) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onStayOverview();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [level, onStayOverview]);

  if (!level || !meta) return null;

  const learner = displayName?.trim() || 'bạn';
  const palette =
    meta.tier === 'advanced'
      ? CONFETTI_COLORS_GOLD
      : meta.tier === 'intermediate'
      ? CONFETTI_COLORS_INTERMEDIATE
      : CONFETTI_COLORS_BEGINNER;

  const kinds: [ParticleKind, ParticleKind, ParticleKind] =
    meta.tier === 'beginner'
      ? ['leaf', 'flower', 'star']
      : meta.tier === 'intermediate'
      ? ['petal', 'confetti', 'star']
      : ['confetti', 'petal', 'star'];

  const fxLayer = (
    <div
      aria-hidden="true"
      className="fixed inset-0 z-[125] pointer-events-none overflow-hidden"
    >
      {PARTICLES.map((p, idx) => {
        const color = palette[idx % palette.length];
        const kind = kinds[p.slot];
        return (
          <span
            key={p.id}
            style={
              {
                left: p.left,
                width: `${p.size}px`,
                height: `${p.size}px`,
                animationDuration: p.duration,
                animationDelay: p.delay,
                '--sway': p.sway,
                '--sway-end': p.swayEnd,
                '--r-start': `${(idx % 5) * 20}deg`,
                '--r-mid': `${(idx % 5) * 40 + 90}deg`,
                '--r-end': `${(idx % 5) * 60 + 220}deg`,
              } as React.CSSProperties
            }
            className="absolute -top-6 select-none animate-heart-fall"
          >
            {kind === 'star' ? (
              <svg viewBox="0 0 24 24" className="w-full h-full" fill={color}>
                <path d="M12 2l2.6 6.4L21 9.3l-4.8 4.4 1.3 6.5L12 17l-5.5 3.2 1.3-6.5L3 9.3l6.4-.9L12 2z" />
              </svg>
            ) : kind === 'leaf' ? (
              <svg viewBox="0 0 24 24" className="w-full h-full" fill={color}>
                <path d="M19.5 3.5C12.5 4.2 6.8 9.2 4.5 16.5c-.3 1 .4 1.8 1.4 1.5 7.3-2.3 12.3-8 13.6-14.5z" />
              </svg>
            ) : kind === 'flower' ? (
              <svg viewBox="0 0 24 24" className="w-full h-full" fill={color}>
                <circle cx="12" cy="6.5" r="3.2" />
                <circle cx="17.2" cy="10.2" r="3.2" />
                <circle cx="15.2" cy="16.2" r="3.2" />
                <circle cx="8.8" cy="16.2" r="3.2" />
                <circle cx="6.8" cy="10.2" r="3.2" />
                <circle cx="12" cy="12" r="2.4" fill="#FFFBEB" />
              </svg>
            ) : kind === 'petal' ? (
              <svg viewBox="0 0 24 24" className="w-full h-full" fill={color}>
                <path d="M12 3C7.5 6.5 6 12 8.5 17.2c1.2 2.4 5.8 2.4 7 0C18 12 16.5 6.5 12 3z" />
              </svg>
            ) : (
              <span
                style={{ backgroundColor: color }}
                className="block w-full h-2/3 rounded-sm opacity-90"
              />
            )}
          </span>
        );
      })}
    </div>
  );

  // TIER 3: HSK 7-9 (Advanced) built 100% with React + Tailwind + panda_king.png
  if (meta.tier === 'advanced') {
    return (
      <>
        {fxLayer}
        <div className="fixed inset-0 z-[120] flex items-center justify-center p-4 bg-[#2C2018]/55 backdrop-blur-md overflow-y-auto">
          <div className="relative max-w-lg w-full rounded-3xl bg-gradient-to-b from-[#FFFDF7] to-[#FFF2CC] border-2 border-[#E6B84C] shadow-2xl px-6 sm:px-7 pt-20 pb-7 text-center mt-14">
            {/* Soft golden halo behind Panda King */}
            <div
              aria-hidden="true"
              className="absolute -top-20 left-1/2 -translate-x-1/2 w-48 h-48 rounded-full bg-radial from-[#FDE68A]/75 via-[#FBBF24]/25 to-transparent blur-md pointer-events-none"
            />

            {/* Crowned Panda Sticker */}
            <img
              src={pandaKingImg}
              alt="Panda King HSK 7-9"
              className="absolute -top-24 left-1/2 -translate-x-1/2 w-40 h-40 object-contain drop-shadow-lg select-none pointer-events-none"
              draggable={false}
            />

            {/* Close button */}
            <button
              type="button"
              aria-label="Đóng"
              onClick={onStayOverview}
              className="absolute top-3.5 right-3.5 p-1.5 rounded-full bg-white/75 hover:bg-white text-[#7D6231] transition cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>

            {/* Red & Gold Ribbon */}
            <div className="inline-flex items-center gap-1.5 px-5 py-1.5 rounded-full bg-gradient-to-r from-[#C83232] via-[#E14646] to-[#C83232] border-2 border-[#F3C65F] text-[#FFF8E1] text-[11px] font-extrabold tracking-wider shadow-md">
              ★ CHINH PHỤC CẤP ĐỘ CAO NHẤT ★
            </div>

            <h2 className="text-2xl sm:text-[26px] font-extrabold text-[#3F2A12] mt-3">
              Mở khóa HSK 7–9
            </h2>
            <p className="text-xs sm:text-sm font-semibold text-[#7D5B32] mt-1">
              Chào mừng <span className="font-extrabold text-[#423012]">{learner}</span> bước vào đấu trường Cao cấp
            </p>

            {/* 3 Real Stat Boxes */}
            <div className="grid grid-cols-3 gap-2.5 sm:gap-3 mt-5">
              <div className="rounded-2xl bg-white/95 border border-[#EAD08A] p-3 shadow-2xs flex flex-col items-center gap-1">
                <BookOpen className="w-4 h-4 text-[#B45309]" />
                <div className="text-base sm:text-lg font-extrabold text-[#3F2A12] leading-tight">
                  +5.600
                </div>
                <div className="text-[11px] font-bold text-[#7D6231]">từ mới</div>
              </div>

              <div className="rounded-2xl bg-white/95 border border-[#EAD08A] p-3 shadow-2xs flex flex-col items-center gap-1">
                <Trophy className="w-4 h-4 text-[#D9A441]" />
                <div className="text-base sm:text-lg font-extrabold text-[#3F2A12] leading-tight">
                  11.000
                </div>
                <div className="text-[11px] font-bold text-[#7D6231]">tổng từ</div>
              </div>

              <div className="rounded-2xl bg-white/95 border border-[#EAD08A] p-3 shadow-2xs flex flex-col items-center gap-1">
                <PenTool className="w-4 h-4 text-[#2E9E5B]" />
                <div className="text-base sm:text-lg font-extrabold text-[#3F2A12] leading-tight">
                  1.200
                </div>
                <div className="text-[11px] font-bold text-[#7D6231]">chữ viết tay</div>
              </div>
            </div>

            <p className="text-xs font-semibold text-[#6B4E23] mt-4">
              Sẵn sàng chinh phục thành ngữ 4 chữ và học thuật cao cấp?
            </p>

            <div className="mt-5 flex flex-col items-center gap-2.5">
              <button
                type="button"
                onClick={() => onEnterLevel('7-9')}
                className="rounded-full bg-gradient-to-b from-[#FBD46D] to-[#E5A93B] text-[#3F2A12] font-bold px-8 py-3 shadow-md hover:brightness-105 active:scale-[0.99] transition cursor-pointer"
              >
                Bước vào HSK 7–9 →
              </button>
              <button
                type="button"
                onClick={onStayOverview}
                className="text-xs font-bold text-[#7D6231] hover:underline cursor-pointer"
              >
                Ở lại Tổng quan
              </button>
            </div>
          </div>
        </div>
      </>
    );
  }

  // TIER 2: Intermediate (HSK 4, 5, 6) with panda_intermediate.png sticker
  if (meta.tier === 'intermediate') {
    return (
      <>
        {fxLayer}
        <div className="fixed inset-0 z-[120] flex items-center justify-center p-4 bg-[#2C2018]/50 backdrop-blur-sm overflow-y-auto">
          <div className="relative max-w-lg w-full rounded-3xl bg-gradient-to-b from-[#FFFDF9] to-[#FFEDE0] border-2 border-[#F4A076] shadow-2xl px-6 sm:px-7 pt-20 pb-7 text-center mt-14">
            {/* Soft peach glow behind Panda */}
            <div
              aria-hidden="true"
              className="absolute -top-20 left-1/2 -translate-x-1/2 w-48 h-48 rounded-full bg-radial from-[#FDBA74]/70 via-[#F59A6E]/25 to-transparent blur-md pointer-events-none"
            />

            {/* Intermediate Panda Sticker */}
            <img
              src={pandaIntermediateImg}
              alt={`Panda HSK ${level}`}
              className="absolute -top-24 left-1/2 -translate-x-1/2 w-40 h-40 object-contain drop-shadow-lg select-none pointer-events-none"
              draggable={false}
            />

            <button
              type="button"
              aria-label="Đóng"
              onClick={onStayOverview}
              className="absolute top-3.5 right-3.5 p-1.5 rounded-full bg-white/80 hover:bg-white text-[#7D5B4F] transition cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>

            <div className="inline-flex items-center gap-1.5 px-5 py-1.5 rounded-full bg-gradient-to-r from-[#EA6A47] via-[#F5825E] to-[#EA6A47] border border-[#FFD1BA] text-white text-[11px] font-extrabold tracking-wider shadow-sm">
              {level === '4'
                ? '✦ CHÍNH THỨC VÀO BẬC TRUNG CẤP ✦'
                : '✦ NÂNG BẬC TRUNG CẤP ✦'}
            </div>

            <h2 className="text-xl sm:text-2xl font-extrabold text-[#3F2E28] mt-3">
              Chúc mừng {learner} lên HSK {level}!
            </h2>

            <div className="grid grid-cols-3 gap-2.5 sm:gap-3 mt-4">
              <div className="rounded-2xl bg-white/95 border border-[#F5C7B0] p-3 shadow-2xs flex flex-col items-center gap-1">
                <BookOpen className="w-4 h-4 text-[#D95B2B]" />
                <div className="text-base sm:text-lg font-extrabold text-[#C2410C] leading-tight">
                  {meta.newWords}
                </div>
                <div className="text-[11px] font-bold text-[#7D5B4F]">từ mới</div>
              </div>

              <div className="rounded-2xl bg-white/95 border border-[#F5C7B0] p-3 shadow-2xs flex flex-col items-center gap-1">
                <Layers className="w-4 h-4 text-[#3F2E28]" />
                <div className="text-base sm:text-lg font-extrabold text-[#3F2E28] leading-tight">
                  {meta.totalWords}
                </div>
                <div className="text-[11px] font-bold text-[#7D5B4F]">tổng tích lũy</div>
              </div>

              <div className="rounded-2xl bg-white/95 border border-[#F5C7B0] p-3 shadow-2xs flex flex-col items-center gap-1">
                <PenTool className="w-4 h-4 text-[#2E9E5B]" />
                <div className="text-base sm:text-lg font-extrabold text-[#2E9E5B] leading-tight">
                  {meta.handwriting}
                </div>
                <div className="text-[11px] font-bold text-[#7D5B4F]">chữ viết tay</div>
              </div>
            </div>

            <p className="text-xs font-bold text-[#7D5B4F] mt-4">
              Từ HSK 3+, đề thi đã bỏ Pinyin — cố lên nhé!
            </p>

            <div className="mt-5 flex flex-col items-center gap-2.5">
              <button
                type="button"
                onClick={() => onEnterLevel(level)}
                className="rounded-full bg-gradient-to-b from-[#FFAD85] to-[#F07D4B] text-white font-bold px-8 py-3 shadow-md hover:brightness-105 active:scale-[0.99] transition cursor-pointer"
              >
                Chinh phục HSK {level} →
              </button>
              <button
                type="button"
                onClick={onStayOverview}
                className="text-xs font-bold text-[#7D5B4F] hover:underline cursor-pointer"
              >
                Ở lại Tổng quan
              </button>
            </div>
          </div>
        </div>
      </>
    );
  }

  // TIER 1: Beginner (HSK 2, 3) with panda_beginner.png sticker
  return (
    <>
      {fxLayer}
      <div className="fixed inset-0 z-[120] flex items-center justify-center p-4 bg-[#2C2018]/45 backdrop-blur-sm overflow-y-auto">
        <div className="relative max-w-lg w-full rounded-3xl bg-gradient-to-b from-[#FFFDF9] to-[#EBF9EE] border-2 border-[#7ED092] shadow-2xl px-6 sm:px-7 pt-20 pb-7 text-center mt-14">
          {/* Soft matcha glow behind Panda */}
          <div
            aria-hidden="true"
            className="absolute -top-20 left-1/2 -translate-x-1/2 w-48 h-48 rounded-full bg-radial from-[#A7DFB2]/70 via-[#7ED092]/25 to-transparent blur-md pointer-events-none"
          />

          {/* Beginner Panda Sticker */}
          <img
            src={pandaBeginnerImg}
            alt={`Panda HSK ${level}`}
            className="absolute -top-24 left-1/2 -translate-x-1/2 w-40 h-40 object-contain drop-shadow-lg select-none pointer-events-none"
            draggable={false}
          />

          <button
            type="button"
            aria-label="Đóng"
            onClick={onStayOverview}
            className="absolute top-3.5 right-3.5 p-1.5 rounded-full bg-white/80 hover:bg-white text-[#56755F] transition cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>

          <div className="inline-flex items-center gap-1.5 px-5 py-1.5 rounded-full bg-gradient-to-r from-[#38A169] via-[#52B788] to-[#38A169] border border-[#B7E4C7] text-white text-[11px] font-extrabold tracking-wider shadow-sm">
            ✦ NÂNG BẬC SƠ CẤP ✦
          </div>

          <h2 className="text-xl sm:text-2xl font-extrabold text-[#233B2A] mt-3">
            Chúc mừng {learner} lên HSK {level}!
          </h2>

          <div className="grid grid-cols-3 gap-2.5 sm:gap-3 mt-4">
            <div className="rounded-2xl bg-white/95 border border-[#B7E4C7] p-3 shadow-2xs flex flex-col items-center gap-1">
              <BookOpen className="w-4 h-4 text-[#2E9E5B]" />
              <div className="text-base sm:text-lg font-extrabold text-[#1B4332] leading-tight">
                {meta.newWords}
              </div>
              <div className="text-[11px] font-bold text-[#56755F]">từ mới</div>
            </div>

            <div className="rounded-2xl bg-white/95 border border-[#B7E4C7] p-3 shadow-2xs flex flex-col items-center gap-1">
              <Layers className="w-4 h-4 text-[#2B7DE9]" />
              <div className="text-base sm:text-lg font-extrabold text-[#233B2A] leading-tight">
                {meta.totalWords}
              </div>
              <div className="text-[11px] font-bold text-[#56755F]">tổng tích lũy</div>
            </div>

            <div className="rounded-2xl bg-white/95 border border-[#B7E4C7] p-3 shadow-2xs flex flex-col items-center gap-1">
              <PenTool className="w-4 h-4 text-[#2E9E5B]" />
              <div className="text-base sm:text-lg font-extrabold text-[#2E9E5B] leading-tight">
                {meta.handwriting}
              </div>
              <div className="text-[11px] font-bold text-[#56755F]">chữ viết tay</div>
            </div>
          </div>

          <p className="text-xs font-semibold text-[#3B5A44] leading-relaxed mt-4">
            Học tập, Luyện dịch và Từ vựng đã tự động nâng cấp (xen kẽ 25% ôn lại từ cũ).
          </p>

          <div className="mt-5 flex flex-col items-center gap-2.5">
            <button
              type="button"
              onClick={() => onEnterLevel(level)}
              className="rounded-full bg-gradient-to-b from-[#6ED097] to-[#3D9E66] text-white font-bold px-8 py-3 shadow-md hover:brightness-105 active:scale-[0.99] transition cursor-pointer"
            >
              Vào học HSK {level} →
            </button>
            <button
              type="button"
              onClick={onStayOverview}
              className="text-xs font-bold text-[#56755F] hover:underline cursor-pointer"
            >
              Ở lại Tổng quan
            </button>
          </div>
        </div>
      </div>
    </>
  );
};
