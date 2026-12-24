import React, { useEffect, useState } from 'react';
import {
  ArrowLeft,
  ChevronRight,
  Eye,
  Keyboard,
  Network,
  Volume2,
  X,
} from 'lucide-react';
import { getCharacterFamily } from '../api/tauri';
import type { CharacterFamilyResponse, WordWithSrs } from '../types';
import { playWordAudio } from '../utils/tts';
import { TonePinyin } from './TonePinyin';

interface CharacterFamilyModalProps {
  initialCharacter: string | null;
  excludeWordId?: number | null;
  onClose: () => void;
  onOpenCard: (word: WordWithSrs) => void;
  onOpenTyping: (word: WordWithSrs) => void;
}

export const CharacterFamilyModal: React.FC<CharacterFamilyModalProps> = ({
  initialCharacter,
  excludeWordId,
  onClose,
  onOpenCard,
  onOpenTyping,
}) => {
  const [history, setHistory] = useState<string[]>([]);
  const [onlyUnlocked, setOnlyUnlocked] = useState(false);
  const [data, setData] = useState<CharacterFamilyResponse | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (initialCharacter) {
      setHistory([initialCharacter]);
    } else {
      setHistory([]);
      setData(null);
    }
  }, [initialCharacter]);

  const currentChar = history[history.length - 1] || null;

  useEffect(() => {
    if (!initialCharacter) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [initialCharacter, onClose]);

  useEffect(() => {
    if (!currentChar) return;
    let active = true;
    setLoading(true);
    getCharacterFamily(
      currentChar,
      history.length === 1 ? excludeWordId : null,
      onlyUnlocked,
      20
    )
      .then((res) => {
        if (active) setData(res);
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [currentChar, onlyUnlocked, excludeWordId, history.length]);

  if (!initialCharacter || !currentChar) return null;

  const pushChar = (ch: string) => {
    if (!ch || ch === currentChar) return;
    setHistory((prev) => [...prev, ch]);
  };

  const goBack = () => {
    setHistory((prev) => (prev.length > 1 ? prev.slice(0, -1) : prev));
  };

  const root = data?.root_word;

  return (
    <div className="fixed inset-0 z-50 bg-[#3E322C]/40 backdrop-blur-xs flex items-center justify-center p-4">
      <div className="w-full max-w-3xl max-h-[80vh] flex flex-col rounded-3xl bg-[#FFFBF5] border border-[#EDE2D3] shadow-xl overflow-hidden">
        {/* Header */}
        <div className="px-6 py-4 bg-white border-b border-[#EDE2D3] flex flex-wrap items-center justify-between gap-3 shrink-0">
          <div className="flex items-center gap-2.5 min-w-0">
            <span className="p-2 rounded-2xl bg-[#E9D8FD] border border-[#C9A9F2]">
              <Network className="w-5 h-5 text-[#4C1D95]" />
            </span>
            <div className="min-w-0">
              <h2 className="text-lg font-extrabold text-[#3E322C]">
                Họ hàng chữ <span className="font-hanzi text-xl text-[#B83B5E]">{currentChar}</span>
              </h2>
              {history.length > 1 && (
                <div className="flex flex-wrap items-center gap-1 text-xs font-bold text-[#7C6E66] mt-0.5">
                  {history.map((h, i) => (
                    <React.Fragment key={`${h}-${i}`}>
                      {i > 0 && <ChevronRight className="w-3 h-3" />}
                      <button
                        onClick={() => setHistory(history.slice(0, i + 1))}
                        className={`font-hanzi px-1.5 py-0.5 rounded cursor-pointer ${
                          i === history.length - 1
                            ? 'bg-[#FFD6E0] text-[#7D223D] font-extrabold'
                            : 'hover:bg-[#FFF3E3]'
                        }`}
                      >
                        {h}
                      </button>
                    </React.Fragment>
                  ))}
                </div>
              )}
            </div>
          </div>

          <div className="flex items-center gap-2 shrink-0">
            {history.length > 1 && (
              <button
                onClick={goBack}
                className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full bg-[#FFFBF5] hover:bg-[#FFF3E3] border border-[#EDE2D3] text-xs font-extrabold text-[#3E322C] cursor-pointer"
              >
                <ArrowLeft className="w-3.5 h-3.5" />
                Quay lại
              </button>
            )}
            <button
              onClick={onClose}
              className="p-2 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] hover:bg-[#FFD6E0] cursor-pointer"
              title="Đóng"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Body */}
        <div className="flex-1 overflow-y-auto p-5 space-y-4">
          {/* Root Character Card + Filter */}
          <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 flex flex-wrap items-center justify-between gap-4">
            <div className="flex items-center gap-4 min-w-0 flex-1">
              <div className="w-16 h-16 rounded-2xl bg-[#FFD6E0]/60 border border-[#F6ADC0] flex items-center justify-center font-hanzi text-4xl font-bold text-[#3E322C] shrink-0">
                {currentChar}
              </div>
              <div className="min-w-0 flex-1 space-y-1">
                {root ? (
                  <>
                    <div className="flex flex-wrap items-baseline gap-2.5">
                      <TonePinyin pinyin={root.pinyin} className="text-lg font-bold" />
                      {root.han_viet && (
                        <span className="text-xs font-extrabold uppercase text-[#B83B5E]">
                          {root.han_viet}
                        </span>
                      )}
                    </div>
                    <div className="text-sm font-bold text-[#3E322C] break-words leading-relaxed">
                      {root.meaning_vi}
                    </div>
                  </>
                ) : (
                  <div className="text-sm font-bold text-[#7C6E66]">
                    Chữ Hán đơn: <span className="font-hanzi text-[#3E322C]">{currentChar}</span>
                  </div>
                )}
                <div className="text-xs font-semibold text-[#7C6E66]">
                  Tìm thấy {data?.related_words.length ?? 0} từ ghép liên quan
                </div>
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-2 shrink-0">
              <button
                onClick={() =>
                  void playWordAudio({
                    hanzi: currentChar,
                    pinyin: root?.pinyin,
                    pinyin_tone_num: root?.pinyin_tone_num,
                    audio_word: root?.audio_word,
                  })
                }
                className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-full bg-[#FFF3E3] hover:bg-[#FFE8CC] border border-[#F3C998] text-xs font-extrabold text-[#8C5828] cursor-pointer"
              >
                <Volume2 className="w-4 h-4" />
                Nghe chữ này
              </button>

              <div className="flex rounded-full bg-[#FBF4E9] border border-[#EDE2D3] p-0.5">
                <button
                  onClick={() => setOnlyUnlocked(false)}
                  className={`px-3 py-1 rounded-full text-xs font-extrabold cursor-pointer transition ${
                    !onlyUnlocked
                      ? 'bg-white text-[#3E322C] shadow-2xs'
                      : 'text-[#7C6E66]'
                  }`}
                >
                  Tất cả
                </button>
                <button
                  onClick={() => setOnlyUnlocked(true)}
                  className={`px-3 py-1 rounded-full text-xs font-extrabold cursor-pointer transition ${
                    onlyUnlocked
                      ? 'bg-[#D8F3DC] text-[#1B4332] shadow-2xs'
                      : 'text-[#7C6E66]'
                  }`}
                >
                  Chỉ cấp đã mở
                </button>
              </div>
            </div>
          </div>

          {/* Related Words List */}
          {loading ? (
            <div className="py-10 text-center text-sm font-bold text-[#7C6E66]">
              Đang tìm họ hàng chữ {currentChar}...
            </div>
          ) : !data || data.related_words.length === 0 ? (
            <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
              Chưa có từ ghép khác chứa chữ này trong bộ từ hiện tại.
            </div>
          ) : (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              {data.related_words.map((w) => (
                <div
                  key={w.id}
                  className="min-w-0 rounded-2xl bg-white border border-[#EDE2D3] p-3.5 flex flex-col justify-between gap-2.5 hover:bg-[#FFFBF5] transition"
                >
                  <div className="min-w-0 flex-1 space-y-1">
                    <div className="flex flex-wrap items-center gap-2.5">
                      <div className="flex items-center gap-0.5 font-hanzi text-2xl font-bold leading-normal">
                        {Array.from(w.hanzi).map((ch, idx) => {
                          const isTarget = ch === currentChar;
                          return isTarget ? (
                            <span
                              key={idx}
                              className="px-1 rounded-lg bg-[#FFD6E0] text-[#7D223D]"
                            >
                              {ch}
                            </span>
                          ) : (
                            <button
                              key={idx}
                              onClick={() => pushChar(ch)}
                              title={`Khám phá họ hàng chữ ${ch}`}
                              className="px-1 rounded-lg hover:bg-[#CFE8FF] hover:text-[#1D4E89] text-[#3E322C] transition cursor-pointer"
                            >
                              {ch}
                            </button>
                          );
                        })}
                      </div>

                      <TonePinyin pinyin={w.pinyin} className="text-base" />

                      {w.han_viet && (
                        <span className="text-xs font-extrabold uppercase text-[#B83B5E]">
                          {w.han_viet}
                        </span>
                      )}

                      <span className="px-2.5 py-0.5 rounded-full bg-[#FFF3B0] text-[11px] font-extrabold text-[#7A5600]">
                        HSK {w.hsk_level}
                      </span>
                    </div>

                    <div className="text-sm font-semibold text-[#5C4E46] leading-relaxed break-words">
                      {w.meaning_vi}
                    </div>
                  </div>

                  <div className="flex flex-wrap items-center gap-2 shrink-0">
                    <button
                      onClick={() => void playWordAudio(w)}
                      className="p-2 rounded-full bg-[#FFF3E3] hover:bg-[#FFE8CC] border border-[#F3C998] text-[#8C5828] cursor-pointer"
                      title="Nghe phát âm"
                    >
                      <Volume2 className="w-4 h-4" />
                    </button>
                    <button
                      onClick={() => {
                        onOpenCard(w);
                        onClose();
                      }}
                      className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] text-xs font-extrabold text-[#1B4332] cursor-pointer"
                    >
                      <Eye className="w-3.5 h-3.5" />
                      Xem thẻ
                    </button>
                    <button
                      onClick={() => {
                        onOpenTyping(w);
                        onClose();
                      }}
                      className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full bg-[#CFE8FF] hover:bg-[#B5DBFF] text-xs font-extrabold text-[#1D4E89] cursor-pointer"
                    >
                      <Keyboard className="w-3.5 h-3.5" />
                      Luyện gõ
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
