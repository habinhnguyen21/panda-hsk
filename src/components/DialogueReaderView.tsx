import React, { useEffect, useState } from 'react';
import {
  AlertTriangle,
  BookOpen,
  Check,
  Eye,
  EyeOff,
  MessageCircle,
  Volume2,
  X,
} from 'lucide-react';
import {
  addWordToWeakList,
  getDialoguesByLevel,
  lookupWordExact,
} from '../api/tauri';
import type { DialogueItem, WordWithSrs } from '../types';
import { playAudio } from '../utils/tts';
import { TonePinyin } from './TonePinyin';

interface DialogueReaderViewProps {
  selectedLevel: string;
}

const PUNCTUATION_RE = /^[，。？！、；：“”‘’（）()《》.,!?;:\s]+$/;

export const DialogueReaderView: React.FC<DialogueReaderViewProps> = ({
  selectedLevel,
}) => {
  const [dialogues, setDialogues] = useState<DialogueItem[]>([]);
  const [activeId, setActiveId] = useState<number | null>(null);
  const [loading, setLoading] = useState(true);
  const [showPinyin, setShowPinyin] = useState(
    selectedLevel === '1' || selectedLevel === '2'
  );
  const [showVi, setShowVi] = useState(false);
  const [speed, setSpeed] = useState<0.75 | 1.0>(() => {
    try {
      return localStorage.getItem('panda_translation_speed') === '0.75' ? 0.75 : 1.0;
    } catch {
      return 1.0;
    }
  });

  const [selectedToken, setSelectedToken] = useState<string | null>(null);
  const [lookedUpWord, setLookedUpWord] = useState<WordWithSrs | null>(null);
  const [lookupLoading, setLookupLoading] = useState(false);
  const [weakAddedId, setWeakAddedId] = useState<number | null>(null);

  useEffect(() => {
    setShowPinyin(selectedLevel === '1' || selectedLevel === '2');
    setSelectedToken(null);
    setLookedUpWord(null);
    setLoading(true);
    void getDialoguesByLevel(selectedLevel)
      .then((res) => {
        setDialogues(res);
        setActiveId(res[0]?.id ?? null);
      })
      .catch(() => {
        setDialogues([]);
        setActiveId(null);
      })
      .finally(() => setLoading(false));
  }, [selectedLevel]);

  const activeDialogue =
    dialogues.find((d) => d.id === activeId) ?? dialogues[0] ?? null;

  const changeSpeed = (next: 0.75 | 1.0) => {
    setSpeed(next);
    try {
      localStorage.setItem('panda_translation_speed', String(next));
    } catch {
      // ignore
    }
  };

  const handleTapToken = async (tok: string) => {
    if (PUNCTUATION_RE.test(tok)) return;
    setSelectedToken(tok);
    setLookupLoading(true);
    setWeakAddedId(null);
    try {
      const found = await lookupWordExact(tok);
      setLookedUpWord(found);
    } catch {
      setLookedUpWord(null);
    } finally {
      setLookupLoading(false);
    }
  };

  const handleAddToWeak = async (wordId: number) => {
    try {
      await addWordToWeakList(wordId);
      setWeakAddedId(wordId);
    } catch (err) {
      console.error('Failed to add to weak list:', err);
    }
  };

  if (loading) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
        Đang tải hội thoại tương tác...
      </div>
    );
  }

  if (!activeDialogue) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
        Chưa có đoạn hội thoại cho cấp này.
      </div>
    );
  }

  const speakers: string[] = [];
  for (const line of activeDialogue.lines) {
    if (!speakers.includes(line.speaker)) speakers.push(line.speaker);
  }

  return (
    <div className="space-y-3 min-w-0">
      {/* Dialogue selector & toolbar */}
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-3.5 shadow-2xs space-y-2.5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-wrap items-center gap-1.5">
            {dialogues.map((d) => {
              const active = d.id === activeDialogue.id;
              return (
                <button
                  key={d.id}
                  type="button"
                  onClick={() => {
                    setActiveId(d.id);
                    setSelectedToken(null);
                    setLookedUpWord(null);
                  }}
                  className={`px-3 py-1.5 rounded-full border text-xs font-extrabold transition cursor-pointer ${
                    active
                      ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
                      : 'bg-[#FFFBF5] hover:bg-[#F3EBE1] border-[#EDE2D3] text-[#5C4E46]'
                  }`}
                >
                  <span className="opacity-70 mr-1">[{d.topic}]</span>
                  <span className="font-hanzi">{d.title_zh}</span>
                </button>
              );
            })}
          </div>

          <div className="flex flex-wrap items-center gap-1.5">
            <button
              type="button"
              onClick={() => setShowPinyin((v) => !v)}
              className={`inline-flex items-center gap-1 px-3 py-1.5 rounded-full border text-xs font-extrabold cursor-pointer ${
                showPinyin
                  ? 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]'
                  : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#5C4E46]'
              }`}
            >
              {showPinyin ? <Eye className="w-3.5 h-3.5" /> : <EyeOff className="w-3.5 h-3.5" />}
              Pinyin
            </button>

            <button
              type="button"
              onClick={() => setShowVi((v) => !v)}
              className={`inline-flex items-center gap-1 px-3 py-1.5 rounded-full border text-xs font-extrabold cursor-pointer ${
                showVi
                  ? 'bg-[#FFF3B0] border-[#EED874] text-[#7A5600]'
                  : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#5C4E46]'
              }`}
            >
              {showVi ? <Eye className="w-3.5 h-3.5" /> : <EyeOff className="w-3.5 h-3.5" />}
              Dịch Việt
            </button>

            <div className="inline-flex items-center rounded-full bg-[#FFFBF5] border border-[#EDE2D3] p-0.5 text-[11px] font-extrabold">
              <button
                type="button"
                onClick={() => changeSpeed(0.75)}
                className={`px-2.5 py-1 rounded-full cursor-pointer transition ${
                  speed === 0.75 ? 'bg-[#FFE8CC] text-[#7C3D12]' : 'text-[#7C6E66]'
                }`}
              >
                0.75x
              </button>
              <button
                type="button"
                onClick={() => changeSpeed(1.0)}
                className={`px-2.5 py-1 rounded-full cursor-pointer transition ${
                  speed === 1.0 ? 'bg-[#FFE8CC] text-[#7C3D12]' : 'text-[#7C6E66]'
                }`}
              >
                1.0x
              </button>
            </div>
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2 pt-1 border-t border-[#EDE2D3] text-xs">
          <div className="flex items-center gap-2 font-extrabold text-[#3E322C]">
            <MessageCircle className="w-4 h-4 text-[#2E9E5B]" />
            <span className="font-hanzi text-sm">{activeDialogue.title_zh}</span>
            <span className="text-[#7C6E66] font-semibold">— {activeDialogue.title_vi}</span>
          </div>
          <span className="text-[11px] font-bold text-[#7C6E66]">
            Chạm vào từng từ tiếng Trung để tra nghĩa ngay
          </span>
        </div>
      </div>

      {/* Chat Bubbles Container */}
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 shadow-2xs space-y-3 max-h-[46vh] overflow-y-auto">
        {activeDialogue.lines.map((line, idx) => {
          const isRight = speakers.indexOf(line.speaker) % 2 === 1;
          return (
            <div
              key={idx}
              className={`flex flex-col ${isRight ? 'items-end' : 'items-start'}`}
            >
              <div className="text-[11px] font-extrabold text-[#7C6E66] mb-1 px-1">
                {line.speaker}
              </div>

              <div
                className={`max-w-[88%] rounded-2xl border px-4 py-2.5 space-y-1.5 ${
                  isRight
                    ? 'bg-[#EAF9ED]/75 border-[#A7DFB2]'
                    : 'bg-[#FFFBF5] border-[#EDE2D3]'
                }`}
              >
                <div className="flex items-start gap-2.5">
                  <div className="flex-1 min-w-0">
                    {showPinyin && (
                      <div className="text-xs font-semibold text-[#5C4E46] mb-1 leading-relaxed">
                        {line.pinyin}
                      </div>
                    )}
                    <div className="font-hanzi text-lg md:text-xl font-bold text-[#3E322C] flex flex-wrap items-baseline gap-y-1 leading-relaxed">
                      {line.tokens.map((tok, tIdx) => {
                        const isPunct = PUNCTUATION_RE.test(tok);
                        const isSelected = selectedToken === tok;
                        if (isPunct) {
                          return (
                            <span key={tIdx} className="select-none">
                              {tok}
                            </span>
                          );
                        }
                        return (
                          <button
                            key={tIdx}
                            type="button"
                            onClick={() => void handleTapToken(tok)}
                            className={`px-1 rounded-lg transition cursor-pointer ${
                              isSelected
                                ? 'bg-[#FFF3B0] ring-1 ring-[#E5C95C] text-[#3E322C]'
                                : 'hover:bg-[#FFF3B0]/70'
                            }`}
                          >
                            {tok}
                          </button>
                        );
                      })}
                    </div>
                  </div>

                  <button
                    type="button"
                    onClick={() => void playAudio('', line.zh, speed)}
                    title="Nghe câu này"
                    className="p-2 rounded-full bg-white border border-[#EDE2D3] hover:bg-[#CFE8FF]/60 text-[#1D4E78] cursor-pointer shrink-0"
                  >
                    <Volume2 className="w-4 h-4" />
                  </button>
                </div>

                {showVi && (
                  <div className="text-xs font-semibold text-[#5C4E46] pt-1 border-t border-black/5">
                    {line.vi}
                  </div>
                )}
              </div>
            </div>
          );
        })}
      </div>

      {/* Fixed Compact Lookup Card below chat */}
      {selectedToken && (
        <div className="rounded-2xl bg-[#FFFDF7] border-2 border-[#EED874] p-3.5 shadow-sm flex flex-wrap items-center justify-between gap-3">
          {lookupLoading ? (
            <div className="text-xs font-bold text-[#7C6E66]">
              Đang tra từ <span className="font-hanzi text-sm text-[#3E322C]">{selectedToken}</span>...
            </div>
          ) : lookedUpWord ? (
            <>
              <div className="min-w-0 flex-1 space-y-1">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="font-hanzi text-xl font-extrabold text-[#3E322C]">
                    {lookedUpWord.hanzi}
                  </span>
                  <TonePinyin pinyin={lookedUpWord.pinyin} className="text-sm font-bold" />
                  {lookedUpWord.han_viet && (
                    <span className="px-2 py-0.5 rounded-full bg-[#FBF4E9] border border-[#EDE2D3] text-[11px] font-bold text-[#5C4E46]">
                      Hán-Việt: {lookedUpWord.han_viet}
                    </span>
                  )}
                  <span className="px-2 py-0.5 rounded-full bg-[#CFE8FF] border border-[#9CCBFF] text-[10px] font-extrabold text-[#1D4E78]">
                    HSK {lookedUpWord.hsk_level}
                  </span>
                </div>
                <div className="text-xs sm:text-sm font-bold text-[#3E322C]">
                  {lookedUpWord.meaning_vi}
                  {lookedUpWord.measure_word && (
                    <span className="ml-2 text-xs font-semibold text-[#7C6E66]">
                      (Lượng từ: {lookedUpWord.measure_word})
                    </span>
                  )}
                </div>
              </div>

              <div className="flex items-center gap-2 shrink-0">
                <button
                  type="button"
                  onClick={() => void playAudio(lookedUpWord.audio_word, lookedUpWord.hanzi, speed)}
                  className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer"
                >
                  <Volume2 className="w-3.5 h-3.5" />
                  Nghe
                </button>

                <button
                  type="button"
                  disabled={weakAddedId === lookedUpWord.id}
                  onClick={() => void handleAddToWeak(lookedUpWord.id)}
                  className={`inline-flex items-center gap-1 px-3 py-1.5 rounded-full border text-xs font-extrabold cursor-pointer transition ${
                    weakAddedId === lookedUpWord.id
                      ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
                      : 'bg-[#FFD6E0] hover:bg-[#FFC2D1] border-[#F6ADC0] text-[#7A1C35]'
                  }`}
                >
                  {weakAddedId === lookedUpWord.id ? (
                    <>
                      <Check className="w-3.5 h-3.5" /> Đã thêm vào Từ hay sai
                    </>
                  ) : (
                    <>
                      <AlertTriangle className="w-3.5 h-3.5" /> + Sổ tay từ hay sai
                    </>
                  )}
                </button>

                <button
                  type="button"
                  aria-label="Đóng tra từ"
                  onClick={() => {
                    setSelectedToken(null);
                    setLookedUpWord(null);
                  }}
                  className="p-1.5 rounded-full hover:bg-[#F3EBE1] text-[#7C6E66] cursor-pointer"
                >
                  <X className="w-4 h-4" />
                </button>
              </div>
            </>
          ) : (
            <div className="w-full flex items-center justify-between gap-2 text-xs font-bold text-[#7C6E66]">
              <span className="inline-flex items-center gap-1.5">
                <BookOpen className="w-4 h-4 text-[#D97706]" />
                Từ <strong className="font-hanzi text-sm text-[#3E322C]">{selectedToken}</strong> chưa có mục riêng trong kho từ.
              </span>
              <button
                type="button"
                onClick={() => void playAudio('', selectedToken, speed)}
                className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#CFE8FF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer"
              >
                <Volume2 className="w-3.5 h-3.5" /> Nghe
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
};
