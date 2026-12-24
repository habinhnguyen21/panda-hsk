import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  AlertTriangle,
  CheckCircle2,
  Flame,
  Keyboard,
  RefreshCw,
  Sparkles,
  Volume2,
  X,
} from 'lucide-react';
import { getWeakWords, resolveWeakWord } from '../api/tauri';
import { TonePinyin } from '../components/TonePinyin';
import type { WeakWord } from '../types';
import { playWordAudio } from '../utils/tts';

interface WeakWordsPageProps {
  activeLevel: string;
  onOpenCharacterFamily: (character: string, excludeWordId?: number) => void;
  onWeakWordsChanged: () => void;
}

const SOURCE_LABELS: Record<string, { label: string; cls: string }> = {
  exam: { label: 'Test', cls: 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7A1C35]' },
  typing: { label: 'Gõ', cls: 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]' },
  sprint: { label: 'Đua 60s', cls: 'bg-[#FFE8CC] border-[#F3C998] text-[#7C3D12]' },
  flashcard: { label: 'Flashcard', cls: 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]' },
  translation: { label: 'Dịch', cls: 'bg-[#E9D8FD] border-[#C9A9F2] text-[#4C1D95]' },
  dictation: { label: 'Chính tả', cls: 'bg-[#E9D8FD] border-[#C9A9F2] text-[#4C1D95]' },
};

export const WeakWordsPage: React.FC<WeakWordsPageProps> = ({
  activeLevel,
  onOpenCharacterFamily,
  onWeakWordsChanged,
}) => {
  const [scope, setScope] = useState<'unlocked' | 'current'>('current');
  const [items, setItems] = useState<WeakWord[]>([]);
  const [loading, setLoading] = useState<boolean>(true);
  const [checkingWord, setCheckingWord] = useState<WeakWord | null>(null);
  const [checkInput, setCheckInput] = useState<string>('');
  const [checkFeedback, setCheckFeedback] = useState<'idle' | 'correct' | 'wrong'>('idle');
  const isComposingRef = useRef(false);
  const checkInputRef = useRef<HTMLInputElement>(null);

  const loadWeakWords = useCallback(async () => {
    setLoading(true);
    try {
      const levelArg = scope === 'current' ? activeLevel : null;
      const data = await getWeakWords(levelArg, 20);
      setItems(data);
    } catch (err) {
      console.error('Failed to load weak words:', err);
    } finally {
      setLoading(false);
    }
  }, [scope, activeLevel]);

  useEffect(() => {
    void loadWeakWords();
  }, [loadWeakWords]);

  useEffect(() => {
    if (checkingWord) {
      setCheckInput('');
      setCheckFeedback('idle');
      setTimeout(() => checkInputRef.current?.focus(), 30);
    }
  }, [checkingWord]);

  const handleSubmitCheck = async () => {
    if (!checkingWord || isComposingRef.current) return;
    const trimmed = checkInput.trim();
    if (!trimmed) return;

    if (trimmed === checkingWord.hanzi) {
      setCheckFeedback('correct');
      try {
        await resolveWeakWord(checkingWord.id);
        onWeakWordsChanged();
        await loadWeakWords();
        setTimeout(() => {
          setCheckingWord(null);
        }, 650);
      } catch (err) {
        console.error('Failed to resolve weak word:', err);
      }
    } else {
      setCheckFeedback('wrong');
    }
  };

  return (
    <div className="space-y-4 min-w-0">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="min-w-0">
          <div className="flex items-center gap-2 flex-wrap">
            <h1 className="text-2xl font-extrabold text-[#3E322C]">
              Sổ tay Từ hay sai
            </h1>
            <span className="px-2.5 py-0.5 rounded-full bg-[#FFD6E0] border border-[#F6ADC0] text-xs font-extrabold text-[#7A1C35]">
              Top {items.length} ôn gấp trước khi thi
            </span>
          </div>
          <p className="text-sm text-[#7C6E66] font-semibold mt-0.5">
            Tự động gom từ bạn làm sai từ Flashcard, Luyện gõ, Đua 60s, Luyện dịch & Bài test
          </p>
        </div>

        <div className="flex items-center gap-2 flex-wrap">
          <button
            onClick={() => setScope('unlocked')}
            className={`px-3.5 py-1.5 rounded-full border text-xs font-extrabold transition cursor-pointer ${
              scope === 'unlocked'
                ? 'bg-[#FFE8CC] border-[#F3C998] text-[#3E322C] shadow-2xs'
                : 'bg-white border-[#EDE2D3] text-[#7C6E66] hover:bg-[#FBF4E9]'
            }`}
          >
            Tất cả cấp đã mở
          </button>
          <button
            onClick={() => setScope('current')}
            className={`px-3.5 py-1.5 rounded-full border text-xs font-extrabold transition cursor-pointer ${
              scope === 'current'
                ? 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78] shadow-2xs'
                : 'bg-white border-[#EDE2D3] text-[#7C6E66] hover:bg-[#FBF4E9]'
            }`}
          >
            Chỉ cấp hiện tại (HSK {activeLevel})
          </button>
          <button
            onClick={() => void loadWeakWords()}
            className="p-2 rounded-full bg-white border border-[#EDE2D3] text-[#7C6E66] hover:bg-[#FBF4E9] cursor-pointer"
            title="Làm mới"
          >
            <RefreshCw className="w-4 h-4" />
          </button>
        </div>
      </div>

      {/* Inline / Focused Typing Check Modal */}
      {checkingWord && (
        <div className="rounded-2xl bg-[#FFFDF9] border-2 border-[#9CCBFF] p-4 shadow-sm space-y-3">
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2 flex-wrap">
              <span className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full bg-[#CFE8FF] text-xs font-extrabold text-[#1D4E78]">
                <Keyboard className="w-3.5 h-3.5" />
                Gõ kiểm tra lại
              </span>
              <span className="text-sm font-extrabold text-[#3E322C]">
                {checkingWord.meaning_vi}
              </span>
              {checkingWord.han_viet && (
                <span className="text-xs font-bold text-[#7C6E66]">
                  [{checkingWord.han_viet}]
                </span>
              )}
              <button
                type="button"
                onClick={() => void playWordAudio(checkingWord)}
                className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-[#FFE8CC] hover:bg-[#FADAB2] text-xs font-bold text-[#3E322C] cursor-pointer"
              >
                <Volume2 className="w-3.5 h-3.5" />
                Nghe
              </button>
            </div>
            <button
              type="button"
              onClick={() => setCheckingWord(null)}
              className="p-1.5 rounded-full hover:bg-[#F3EBE1] text-[#7C6E66] cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <input
              ref={checkInputRef}
              type="text"
              value={checkInput}
              onChange={(e) => {
                setCheckInput(e.target.value);
                if (checkFeedback !== 'idle') setCheckFeedback('idle');
              }}
              onCompositionStart={() => {
                isComposingRef.current = true;
              }}
              onCompositionEnd={() => {
                isComposingRef.current = false;
              }}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  if (isComposingRef.current || e.nativeEvent.isComposing) return;
                  e.preventDefault();
                  void handleSubmitCheck();
                } else if (e.key === 'Escape') {
                  setCheckingWord(null);
                }
              }}
              placeholder="Gõ chữ Hán bằng bộ gõ Pinyin rồi nhấn Enter..."
              className="flex-1 min-w-[220px] px-4 py-2.5 rounded-xl border border-[#D9CCBE] bg-white font-cjk text-lg font-bold text-[#3E322C] focus:outline-none focus:border-[#4A90E2]"
            />
            <button
              type="button"
              onClick={() => void handleSubmitCheck()}
              className="px-4 py-2.5 rounded-xl bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#A7DFB2] text-sm font-extrabold text-[#1B4332] cursor-pointer"
            >
              Xác nhận
            </button>
          </div>

          {checkFeedback === 'correct' && (
            <div className="flex items-center gap-1.5 text-xs font-extrabold text-[#1B4332]">
              <CheckCircle2 className="w-4 h-4 text-[#2E9E5B]" />
              Chính xác! Đã giảm số lần sai cho từ “{checkingWord.hanzi}”.
            </div>
          )}
          {checkFeedback === 'wrong' && (
            <div className="flex items-center gap-1.5 text-xs font-extrabold text-[#9B2226]">
              <AlertTriangle className="w-4 h-4" />
              Chưa đúng. Đáp án là <span className="font-cjk text-sm">{checkingWord.hanzi}</span> (
              <TonePinyin pinyin={checkingWord.pinyin} />) — hãy thử gõ lại nhé!
            </div>
          )}
        </div>
      )}

      {/* List / Table */}
      <div className="rounded-2xl bg-white border border-[#EDE2D3] shadow-2xs overflow-hidden">
        {loading ? (
          <div className="p-8 text-center text-sm font-bold text-[#7C6E66]">
            Đang tải danh sách từ hay sai...
          </div>
        ) : items.length === 0 ? (
          <div className="p-10 text-center space-y-2">
            <Sparkles className="w-8 h-8 mx-auto text-[#2E9E5B]" />
            <div className="text-base font-extrabold text-[#3E322C]">
              Tuyệt vời! Chưa có từ nào bị sai ở phạm vi này.
            </div>
            <p className="text-xs font-semibold text-[#7C6E66]">
              Khi bạn bấm “Học lại”, gõ sai hoặc làm sai câu trong bài test, từ đó sẽ tự động xuất hiện tại đây để ôn gấp.
            </p>
          </div>
        ) : (
          <table className="w-full table-fixed border-collapse text-left">
            <thead>
              <tr className="bg-[#FBF4E9] border-b border-[#EDE2D3] text-[11px] font-extrabold uppercase tracking-wider text-[#7C6E66]">
                <th className="py-2.5 px-3 w-[18%]">Chữ Hán</th>
                <th className="py-2.5 px-3 w-[20%]">Pinyin</th>
                <th className="py-2.5 px-3 w-[30%]">Nghĩa Việt</th>
                <th className="py-2.5 px-3 w-[14%]">Nguồn / Lỗi</th>
                <th className="py-2.5 px-3 w-[18%] text-right">Thao tác</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[#F3EBE1]">
              {items.map((w) => {
                const srcInfo =
                  SOURCE_LABELS[w.last_error_source || ''] || {
                    label: 'Ôn tập',
                    cls: 'bg-[#F3EBE1] border-[#DFD2C3] text-[#5C4E46]',
                  };
                return (
                  <tr key={w.id} className="hover:bg-[#FFFBF5] transition">
                    <td className="py-2.5 px-3 align-middle min-w-0">
                      <div className="flex flex-wrap items-center gap-1">
                        {Array.from(w.hanzi).map((ch, idx) => (
                          <button
                            key={`${w.id}-${idx}`}
                            type="button"
                            onClick={() => onOpenCharacterFamily(ch, w.id)}
                            title="Bấm để xem họ hàng chữ này"
                            className="font-cjk text-xl font-bold text-[#3E322C] hover:bg-[#FFF3B0] rounded-lg px-1 transition cursor-pointer leading-normal"
                          >
                            {ch}
                          </button>
                        ))}
                      </div>
                      <span className="inline-block mt-0.5 text-[10px] font-extrabold px-1.5 py-0.5 rounded-full bg-[#FBF4E9] border border-[#E5D9C8] text-[#7C6E66]">
                        HSK {w.hsk_level}
                      </span>
                    </td>

                    <td className="py-2.5 px-3 align-middle min-w-0">
                      <div className="text-sm font-semibold break-words leading-normal">
                        <TonePinyin pinyin={w.pinyin} />
                      </div>
                      {w.han_viet && (
                        <div className="text-[11px] font-bold text-[#8C7A6B] truncate">
                          {w.han_viet}
                        </div>
                      )}
                    </td>

                    <td className="py-2.5 px-3 align-middle min-w-0">
                      <div className="text-sm font-bold text-[#3E322C] break-words leading-snug">
                        {w.meaning_vi}
                      </div>
                    </td>

                    <td className="py-2.5 px-3 align-middle min-w-0">
                      <div className="flex flex-col items-start gap-1">
                        <span
                          className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-full border text-[10px] font-extrabold ${srcInfo.cls}`}
                        >
                          {srcInfo.label}
                        </span>
                        <span className="inline-flex items-center gap-1 text-xs font-extrabold text-[#C1121F]">
                          <Flame className="w-3.5 h-3.5" />x{w.error_count}
                        </span>
                      </div>
                    </td>

                    <td className="py-2.5 px-3 align-middle text-right">
                      <div className="flex items-center justify-end gap-1.5 flex-wrap">
                        <button
                          type="button"
                          onClick={() => void playWordAudio(w)}
                          title="Nghe phát âm"
                          className="p-1.5 rounded-full bg-[#FFE8CC] hover:bg-[#FADAB2] border border-[#F3C998] text-[#3E322C] cursor-pointer"
                        >
                          <Volume2 className="w-3.5 h-3.5" />
                        </button>
                        <button
                          type="button"
                          onClick={() => setCheckingWord(w)}
                          className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-full bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer"
                        >
                          <Keyboard className="w-3.5 h-3.5" />
                          Gõ kiểm tra
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
};
