import React, { useMemo, useState } from 'react';
import { AlertCircle, Info, Sparkles, Volume2 } from 'lucide-react';
import { TonePinyin } from '../components/TonePinyin';
import type { ToneNumber } from '../utils/pinyin';
import { composePinyin, FINALS, INITIALS } from '../utils/pinyinComposer';
import { playWordAudio } from '../utils/tts';

const TONES: { value: ToneNumber; short: string; sample: string; cls: string }[] = [
  { value: 1, short: '1', sample: 'ˉ', cls: 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E89]' },
  { value: 2, short: '2', sample: 'ˊ', cls: 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]' },
  { value: 3, short: '3', sample: 'ˇ', cls: 'bg-[#FFF3B0] border-[#EED874] text-[#8A6200]' },
  { value: 4, short: '4', sample: 'ˋ', cls: 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7D223D]' },
  { value: 5, short: 'Nhẹ', sample: '·', cls: 'bg-[#F3EFEA] border-[#D8CFC4] text-[#5C4E46]' },
];

export const PinyinPage: React.FC = () => {
  const [initial, setInitial] = useState<string>('b');
  const [final, setFinal] = useState<string>('a');
  const [tone, setTone] = useState<ToneNumber>(1);
  const [audioWarning, setAudioWarning] = useState<string | null>(null);

  const result = useMemo(
    () => composePinyin(initial, final, tone),
    [initial, final, tone]
  );

  const canPlay = result.isValidSyllable && result.hasAudioHanzi && Boolean(result.hanzi);

  const handlePlay = async () => {
    if (!canPlay || !result.hanzi) return;
    setAudioWarning(null);
    const res = await playWordAudio({
      hanzi: result.hanzi,
      pinyin: result.displayPinyin,
      pinyin_tone_num: result.lookupKey,
    });
    if (res.warning) {
      setAudioWarning(res.warning);
    }
  };

  return (
    <div className="space-y-3 min-w-0">
      <div>
        <h1 className="text-xl sm:text-2xl font-extrabold text-[#3E322C]">
          Ghép âm Pinyin chuẩn (21 thanh mẫu + 36 vận mẫu)
        </h1>
        <p className="text-xs sm:text-sm text-[#7C6E66] font-semibold mt-0.5">
          Tự động áp dụng quy tắc chính tả Pinyin và phát âm bằng chữ Hán đại diện chuẩn Bắc Kinh
        </p>
      </div>

      {/* 2-Column Compact Layout: Left (Initials + Finals), Right (Result + Tones + Play) */}
      <div className="grid grid-cols-1 lg:grid-cols-12 gap-4 items-start">
        {/* Left Column: 21 Initials + 36 Finals */}
        <div className="lg:col-span-8 space-y-3 min-w-0">
          <div className="rounded-2xl bg-white border border-[#EDE2D3] p-3.5 shadow-2xs space-y-2">
            <div className="flex items-center justify-between px-0.5">
              <span className="text-xs font-extrabold uppercase tracking-wider text-[#8C7B70]">
                21 Thanh mẫu (âm đầu)
              </span>
              <span className="inline-flex items-center gap-1 text-[11px] font-bold text-[#2B7DE9]">
                <Sparkles className="w-3 h-3" />
                Đang chọn: {initial || '∅'}
              </span>
            </div>
            <div className="grid grid-cols-7 sm:grid-cols-8 gap-1.5">
              {INITIALS.map((item) => {
                const active = initial === item.value;
                return (
                  <button
                    key={item.value || 'empty'}
                    type="button"
                    onClick={() => setInitial(item.value)}
                    className={`py-1.5 px-1 rounded-lg border text-sm font-extrabold text-center transition cursor-pointer truncate ${
                      active
                        ? 'bg-[#CFE8FF] border-[#8EC2F8] text-[#1D4E89] shadow-2xs'
                        : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#3E322C] hover:bg-[#E7F3FF]'
                    }`}
                  >
                    {item.label}
                  </button>
                );
              })}
            </div>
          </div>

          <div className="rounded-2xl bg-white border border-[#EDE2D3] p-3.5 shadow-2xs space-y-2">
            <div className="flex items-center justify-between px-0.5">
              <span className="text-xs font-extrabold uppercase tracking-wider text-[#8C7B70]">
                36 Vận mẫu (âm vần)
              </span>
              <span className="inline-flex items-center gap-1 text-[11px] font-bold text-[#2E9E5B]">
                <Sparkles className="w-3 h-3" />
                Đang chọn: {final}
              </span>
            </div>
            <div className="grid grid-cols-6 sm:grid-cols-9 gap-1.5">
              {FINALS.map((fin) => {
                const active = final === fin;
                return (
                  <button
                    key={fin}
                    type="button"
                    onClick={() => setFinal(fin)}
                    className={`py-1.5 px-1 rounded-lg border text-sm font-extrabold text-center transition cursor-pointer truncate ${
                      active
                        ? 'bg-[#D8F3DC] border-[#95D5B2] text-[#1B4332] shadow-2xs'
                        : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#3E322C] hover:bg-[#EAF9ED]'
                    }`}
                  >
                    {fin}
                  </button>
                );
              })}
            </div>
          </div>
        </div>

        {/* Right Column: Result + 5 Tones + Play Button + Short Notes */}
        <div className="lg:col-span-4 space-y-3 min-w-0">
          <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 shadow-xs space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-1.5">
              <span className="px-2.5 py-0.5 rounded-full bg-[#FBF4E9] border border-[#EDE2D3] text-[11px] font-extrabold text-[#5C4E46]">
                {initial || '∅'} + {final} + thanh {tone}
              </span>
              {result.isValidSyllable && result.hanzi && (
                <span className="px-2.5 py-0.5 rounded-full bg-[#D8F3DC] border border-[#A7DFB2] text-[11px] font-extrabold text-[#1B4332]">
                  {result.lookupKey}
                </span>
              )}
            </div>

            <div className="py-2 flex items-baseline justify-center gap-3 rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3]">
              <TonePinyin pinyin={result.displayPinyin} className="text-3xl sm:text-4xl" />
              {result.isValidSyllable && result.hanzi && (
                <span className="font-hanzi text-3xl sm:text-4xl font-bold leading-normal text-[#7C6E66]">
                  {result.hanzi}
                </span>
              )}
            </div>

            {/* 5 Tone Buttons in 1 Row */}
            <div className="space-y-1">
              <div className="text-[11px] font-extrabold uppercase tracking-wide text-[#8C7B70]">
                Thanh điệu
              </div>
              <div className="grid grid-cols-5 gap-1">
                {TONES.map((t) => {
                  const active = tone === t.value;
                  return (
                    <button
                      key={t.value}
                      type="button"
                      onClick={() => setTone(t.value)}
                      className={`py-1.5 rounded-xl border text-xs font-extrabold transition cursor-pointer ${t.cls} ${
                        active ? 'ring-2 ring-[#3E322C]/35 scale-[1.03]' : 'opacity-75 hover:opacity-100'
                      }`}
                    >
                      {t.short} {t.sample}
                    </button>
                  );
                })}
              </div>
            </div>

            <button
              type="button"
              disabled={!canPlay}
              onClick={() => void handlePlay()}
              className="w-full inline-flex items-center justify-center gap-2 py-2.5 rounded-full bg-[#CFE8FF] hover:bg-[#B5DBFF] border border-[#9CCBFF] text-sm font-extrabold text-[#1D4E89] transition cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed shadow-2xs"
            >
              <Volume2 className="w-4 h-4" />
              Nghe phát âm
            </button>

            {!result.isValidSyllable ? (
              <div className="flex items-start gap-1.5 rounded-xl bg-[#FFD6E0]/70 border border-[#F6ADC0] px-3 py-2 text-[11px] font-extrabold text-[#9D174D]">
                <AlertCircle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                <span>Tổ hợp này không tồn tại trong tiếng Trung chuẩn.</span>
              </div>
            ) : !result.hasAudioHanzi ? (
              <div className="flex items-start gap-1.5 rounded-xl bg-[#FFF3B0] border border-[#EED874] px-3 py-2 text-[11px] font-extrabold text-[#8A6200]">
                <AlertCircle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                <span>Âm tiết hợp lệ nhưng thanh {tone} chưa có chữ thông dụng.</span>
              </div>
            ) : null}

            {audioWarning && (
              <div className="flex items-start gap-1.5 rounded-xl bg-[#FFF3B0] border border-[#EED874] px-3 py-2 text-[11px] font-extrabold text-[#8A6200]">
                <AlertCircle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                <span>{audioWarning}</span>
              </div>
            )}
          </div>

          {result.ruleNotes.length > 0 && (
            <div className="rounded-2xl bg-[#F7FCF8] border border-[#D8F3DC] p-3 space-y-1">
              <div className="flex items-center gap-1 text-[11px] font-extrabold uppercase tracking-wide text-[#2E7D4F]">
                <Info className="w-3.5 h-3.5" />
                Quy tắc ghép
              </div>
              {result.ruleNotes.slice(0, 2).map((note, idx) => (
                <div key={idx} className="text-[11px] font-bold leading-snug text-[#1B4332] break-words">
                  • {note}
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
