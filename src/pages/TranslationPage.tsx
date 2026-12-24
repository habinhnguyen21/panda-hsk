import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  CheckCircle2,
  ChevronRight,
  Eye,
  EyeOff,
  Lightbulb,
  RefreshCw,
  Volume2,
  XCircle,
} from 'lucide-react';
import { getAdaptiveBatch, recordTranslationResult } from '../api/tauri';
import { DialogueReaderView } from '../components/DialogueReaderView';
import type { TranslationDirection, TranslationItem } from '../types';
import {
  gradeViToZh,
  gradeZhToVi,
  type ViToZhGrade,
  type ZhToViGrade,
} from '../utils/translationGrade';
import { playAudio } from '../utils/tts';

interface TranslationPageProps {
  selectedLevel: string;
  onStatsUpdated: () => void;
}

const DIRECTION_TABS: {
  id: TranslationDirection;
  label: string;
  desc: string;
}[] = [
  {
    id: 'zh_to_vi',
    label: '1. Trung → Việt (Đọc & Dịch)',
    desc: 'Xem câu tiếng Trung, gõ bản dịch tiếng Việt tự nhiên',
  },
  {
    id: 'vi_to_zh',
    label: '2. Việt → Trung (Thực chiến IME)',
    desc: 'Xem câu tiếng Việt, gõ lại câu tiếng Trung bằng bộ gõ IME',
  },
];

export const TranslationPage: React.FC<TranslationPageProps> = ({
  selectedLevel,
  onStatsUpdated,
}) => {
  const [subMode, setSubMode] = useState<'translate' | 'dialogue'>('translate');
  const [direction, setDirection] = useState<TranslationDirection>('zh_to_vi');
  const [batch, setBatch] = useState<TranslationItem[]>([]);
  const [index, setIndex] = useState(0);
  const [loading, setLoading] = useState(true);
  const [showPinyin, setShowPinyin] = useState(false);
  const [showHint, setShowHint] = useState(false);
  const [inputVal, setInputVal] = useState('');

  const [zhToViResult, setZhToViResult] = useState<ZhToViGrade | null>(null);
  const [viToZhResult, setViToZhResult] = useState<ViToZhGrade | null>(null);
  const [confirmed, setConfirmed] = useState<boolean | null>(null);

  const isComposingRef = useRef(false);
  const inputRef = useRef<HTMLInputElement>(null);

  const loadBatch = useCallback(async () => {
    setLoading(true);
    try {
      const payload = await getAdaptiveBatch(selectedLevel, 'translation', 20);
      setBatch(payload.translations);
      setIndex(0);
    } finally {
      setLoading(false);
    }
  }, [selectedLevel]);

  useEffect(() => {
    setShowPinyin(selectedLevel === '1' || selectedLevel === '2');
    void loadBatch();
  }, [selectedLevel, loadBatch]);

  const [speed, setSpeed] = useState<0.75 | 1.0>(() => {
    try {
      return localStorage.getItem('panda_translation_speed') === '0.75' ? 0.75 : 1.0;
    } catch {
      return 1.0;
    }
  });

  const changeSpeed = (nextSpeed: 0.75 | 1.0) => {
    setSpeed(nextSpeed);
    try {
      localStorage.setItem('panda_translation_speed', String(nextSpeed));
    } catch {
      // ignore storage errors
    }
  };

  const item = batch[index];

  useEffect(() => {
    setInputVal('');
    setZhToViResult(null);
    setViToZhResult(null);
    setConfirmed(null);
    setShowHint(false);
    if (item) {
      setShowPinyin(item.hsk_level === '1' || item.hsk_level === '2');
    }
    setTimeout(() => inputRef.current?.focus(), 40);
  }, [index, direction, item?.id]);

  // Ctrl+Space to play audio
  useEffect(() => {
    if (!item) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.code === 'Space') {
        e.preventDefault();
        void playAudio(item.audio_example, item.sentence_zh, speed);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [item, speed]);

  const goNext = () => {
    if (index + 1 < batch.length) {
      setIndex(index + 1);
    } else {
      void loadBatch();
    }
  };

  const handleCheck = async () => {
    if (!item || isComposingRef.current) return;
    if (!inputVal.trim()) return;

    if (direction === 'zh_to_vi') {
      const res = gradeZhToVi(inputVal, item.target_keyword, item.sentence_vi);
      setZhToViResult(res);
    } else {
      const res = gradeViToZh(inputVal, item.target_keyword, item.sentence_zh);
      setViToZhResult(res);
      const ok = res.containsTargetWord && res.scorePercent >= 70;
      setConfirmed(ok);
      await recordTranslationResult(item.word_id, ok);
      onStatsUpdated();
    }
  };

  const handleSelfConfirm = async (isCorrect: boolean) => {
    if (!item || confirmed !== null) return;
    setConfirmed(isCorrect);
    await recordTranslationResult(item.word_id, isCorrect);
    onStatsUpdated();
    goNext();
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === 'Enter') {
      if (isComposingRef.current || e.nativeEvent.isComposing) return;
      e.preventDefault();
      if (zhToViResult || viToZhResult) {
        if (direction === 'zh_to_vi' && confirmed === null && zhToViResult) {
          void handleSelfConfirm(zhToViResult.level !== 'review');
        } else {
          goNext();
        }
      } else {
        void handleCheck();
      }
    }
  };

  if (subMode === 'dialogue') {
    return (
      <div className="flex-1 flex flex-col space-y-3.5 min-w-0">
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-2.5">
          {DIRECTION_TABS.map((tab) => (
            <button
              key={tab.id}
              onClick={() => {
                setDirection(tab.id);
                setSubMode('translate');
              }}
              className="min-w-0 text-left rounded-2xl border p-3 transition cursor-pointer bg-white border-[#EDE2D3] hover:bg-[#FFF6EB]"
            >
              <div className="text-xs md:text-sm font-extrabold text-[#3E322C]">
                {tab.label}
              </div>
              <div className="text-[11px] font-semibold text-[#5C4E46] mt-0.5 truncate">
                {tab.desc}
              </div>
            </button>
          ))}
          <button
            type="button"
            onClick={() => setSubMode('dialogue')}
            className="min-w-0 text-left rounded-2xl border p-3 transition cursor-pointer bg-[#D8F3DC] border-[#8AD39B] shadow-2xs"
          >
            <div className="text-xs md:text-sm font-extrabold text-[#1B4332]">
              Đọc hội thoại (Chạm tra)
            </div>
            <div className="text-[11px] font-semibold text-[#3B5A44] mt-0.5 truncate">
              Chạm từng từ trong câu để tra nghĩa & lưu từ yếu
            </div>
          </button>
        </div>

        <DialogueReaderView selectedLevel={selectedLevel} />
      </div>
    );
  }

  if (loading) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
        Đang chuẩn bị bộ câu luyện dịch...
      </div>
    );
  }

  if (!item) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
        Chưa có câu ví dụ phù hợp trong kho từ.
      </div>
    );
  }

  return (
    <div className="flex-1 flex flex-col justify-center space-y-3.5 lg:space-y-5 min-w-0 my-auto">
      {/* 3 Mode Tabs */}
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-2.5">
        {DIRECTION_TABS.map((tab) => {
          const active = direction === tab.id;
          return (
            <button
              key={tab.id}
              onClick={() => {
                setDirection(tab.id);
                setSubMode('translate');
              }}
              className={`min-w-0 text-left rounded-2xl border p-3 transition cursor-pointer ${
                active
                  ? 'bg-[#FFE8CC] border-[#F3C998] shadow-2xs'
                  : 'bg-white border-[#EDE2D3] hover:bg-[#FFF6EB]'
              }`}
            >
              <div className="text-xs md:text-sm font-extrabold text-[#3E322C]">
                {tab.label}
              </div>
              <div className="text-[11px] font-semibold text-[#5C4E46] mt-0.5 truncate">
                {tab.desc}
              </div>
            </button>
          );
        })}
        <button
          type="button"
          onClick={() => setSubMode('dialogue')}
          className="min-w-0 text-left rounded-2xl border p-3 transition cursor-pointer bg-white border-[#EDE2D3] hover:bg-[#EAF9ED]"
        >
          <div className="text-xs md:text-sm font-extrabold text-[#1B4332]">
            Đọc hội thoại (Chạm tra)
          </div>
          <div className="text-[11px] font-semibold text-[#5C4E46] mt-0.5 truncate">
            Chạm từng từ trong câu để tra nghĩa & lưu từ yếu
          </div>
        </button>
      </div>

      {/* Prompt Card */}
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 md:p-5 shadow-xs space-y-2.5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-wrap items-center gap-2">
            <span className="px-2.5 py-0.5 rounded-full bg-[#FFD6E0] border border-[#F6ADC0] text-xs font-extrabold text-[#7D223D]">
              HSK {item.hsk_level}
            </span>
            {item.is_review_from_lower_level && (
              <span className="px-2.5 py-0.5 rounded-full bg-[#E9D8FD] border border-[#C9A9F2] text-xs font-extrabold text-[#4C1D95]">
                Ôn lại · HSK {item.hsk_level}
              </span>
            )}
            <span className="text-xs font-bold text-[#7C6E66]">
              Câu {index + 1} / {batch.length}
            </span>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            {direction === 'zh_to_vi' ? (
              <>
                <button
                  onClick={() => setShowPinyin((v) => !v)}
                  className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] hover:bg-[#FFF3E3] text-xs font-bold text-[#3E322C] cursor-pointer"
                >
                  {showPinyin ? (
                    <>
                      <EyeOff className="w-3.5 h-3.5" />
                      Ẩn Pinyin
                    </>
                  ) : (
                    <>
                      <Eye className="w-3.5 h-3.5" />
                      Hiện Pinyin
                    </>
                  )}
                </button>
                <div className="flex flex-wrap items-center gap-1.5">
                  <button
                    onClick={() => void playAudio(item.audio_example, item.sentence_zh, speed)}
                    className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[#FFF3E3] hover:bg-[#FFE8CC] border border-[#F3C998] text-xs font-extrabold text-[#8C5828] cursor-pointer"
                    title="Nghe câu tiếng Trung (Ctrl+Space)"
                  >
                    <Volume2 className="w-3.5 h-3.5" />
                    Nghe câu <span className="text-[10px] opacity-65">[Ctrl+Space]</span>
                  </button>
                  <button
                    type="button"
                    onClick={() => changeSpeed(0.75)}
                    className={`px-2 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer transition ${
                      speed === 0.75
                        ? 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]'
                        : 'bg-white border-[#EDE2D3] text-[#7C6E66] hover:bg-[#FFFBF5]'
                    }`}
                    title="Đọc chậm 0.75x"
                  >
                    0.75x
                  </button>
                  <button
                    type="button"
                    onClick={() => changeSpeed(1.0)}
                    className={`px-2 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer transition ${
                      speed === 1.0
                        ? 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]'
                        : 'bg-white border-[#EDE2D3] text-[#7C6E66] hover:bg-[#FFFBF5]'
                    }`}
                    title="Đọc chuẩn 1.0x"
                  >
                    1.0x
                  </button>
                </div>
              </>
            ) : (
              <button
                onClick={() => setShowHint((v) => !v)}
                className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[#FFF3B0] hover:bg-[#FCE984] border border-[#EED874] text-xs font-extrabold text-[#7A5600] cursor-pointer"
              >
                <Lightbulb className="w-3.5 h-3.5" />
                {showHint ? 'Ẩn gợi ý điểm ngữ pháp' : 'Hiện gợi ý từ khóa'}
              </button>
            )}

            <button
              onClick={() => void loadBatch()}
              className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-white border border-[#EDE2D3] hover:bg-[#FFF3E3] text-xs font-bold text-[#5C4E46] cursor-pointer"
              title="Đổi bộ câu mới"
            >
              <RefreshCw className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>

        {direction === 'zh_to_vi' ? (
          <div className="space-y-1.5">
            <div className="font-hanzi text-2xl md:text-3xl font-bold leading-normal text-[#3E322C] break-words">
              {item.sentence_zh}
            </div>
            {showPinyin && item.sentence_pinyin && (
              <div className="text-sm font-semibold text-[#7C6E66] break-words">
                {item.sentence_pinyin}
              </div>
            )}
          </div>
        ) : (
          <div className="space-y-1.5">
            <div className="text-lg md:text-xl font-extrabold text-[#3E322C] leading-relaxed break-words">
              {item.sentence_vi}
            </div>
            {showHint && (
              <div className="inline-flex flex-wrap items-center gap-2 px-3 py-1 rounded-full bg-[#FFF3B0]/70 border border-[#EED874] text-xs font-bold text-[#7A5600]">
                {item.target_keyword && (
                  <span>
                    Từ khóa:{' '}
                    <span className="font-hanzi text-sm font-extrabold text-[#3E322C]">
                      {item.target_keyword}
                    </span>
                  </span>
                )}
                {item.grammar_point && (
                  <span>• Điểm cần nhớ: {item.grammar_point}</span>
                )}
              </div>
            )}
          </div>
        )}
      </div>

      {/* Input Card */}
      <div className="w-full max-w-2xl mx-auto rounded-2xl bg-white border border-[#EDE2D3] p-4 lg:p-5 shadow-xs space-y-3">
        <div className="p-[2px] rounded-2xl bg-gradient-to-r from-[#A7DFB2] via-[#9CCBFF] to-[#F6ADC0]">
          <div className="flex flex-wrap sm:flex-nowrap items-center bg-white rounded-[14px] px-4 py-2 gap-3">
            <input
              ref={inputRef}
              type="text"
              value={inputVal}
              onChange={(e) => setInputVal(e.target.value)}
              onCompositionStart={() => {
                isComposingRef.current = true;
              }}
              onCompositionEnd={(e) => {
                isComposingRef.current = false;
                setInputVal(e.currentTarget.value);
              }}
              onKeyDown={handleKeyDown}
              placeholder={
                direction === 'zh_to_vi'
                  ? 'Gõ bản dịch tiếng Việt rồi nhấn Enter...'
                  : 'Gõ câu tiếng Trung bằng bộ gõ Pinyin IME rồi nhấn Enter...'
              }
              className={`min-w-0 flex-1 w-full py-1 text-base md:text-lg font-bold outline-none bg-transparent placeholder:font-sans placeholder:text-sm placeholder:font-semibold placeholder:text-[#A09288] ${
                direction === 'vi_to_zh' ? 'font-hanzi text-xl' : ''
              }`}
            />

            {!zhToViResult && !viToZhResult ? (
              <button
                onClick={() => void handleCheck()}
                className="px-4 py-1.5 rounded-full bg-[#CFE8FF] hover:bg-[#B5DBFF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E89] shrink-0 cursor-pointer"
              >
                Kiểm tra <span className="text-[10px] opacity-65">[Enter]</span>
              </button>
            ) : (
              <button
                onClick={goNext}
                className="inline-flex items-center gap-1 px-4 py-1.5 rounded-full bg-[#FFF3E3] hover:bg-[#FFE8CC] border border-[#F3C998] text-xs font-extrabold text-[#5C4E46] shrink-0 cursor-pointer"
              >
                Câu tiếp <ChevronRight className="w-3.5 h-3.5" />
              </button>
            )}
          </div>
        </div>

        {/* Feedback: Trung -> Việt */}
        {direction === 'zh_to_vi' && zhToViResult && (
          <div className="rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] p-3.5 space-y-2.5">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span
                className={`px-3 py-0.5 rounded-full border text-xs font-extrabold ${
                  zhToViResult.level === 'good'
                    ? 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]'
                    : zhToViResult.level === 'close'
                    ? 'bg-[#FFF3B0] border-[#EED874] text-[#8A6200]'
                    : 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7D223D]'
                }`}
              >
                {zhToViResult.label} ({zhToViResult.scorePercent}% từ khóa)
              </span>

              {confirmed === null && (
                <div className="flex items-center gap-2">
                  <button
                    onClick={() => void handleSelfConfirm(true)}
                    className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#A7DFB2] text-xs font-extrabold text-[#1B4332] cursor-pointer"
                  >
                    <CheckCircle2 className="w-3.5 h-3.5" />
                    Xác nhận Đúng
                  </button>
                  <button
                    onClick={() => void handleSelfConfirm(false)}
                    className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#FFD6E0] hover:bg-[#FFC2D1] border border-[#F6ADC0] text-xs font-extrabold text-[#7D223D] cursor-pointer"
                  >
                    <XCircle className="w-3.5 h-3.5" />
                    Xác nhận Sai
                  </button>
                </div>
              )}
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs md:text-sm">
              <div className="min-w-0 rounded-xl bg-white border border-[#EDE2D3] p-2.5">
                <div className="text-[11px] font-bold text-[#7C6E66]">
                  Bản dịch của bạn:
                </div>
                <div className="font-bold text-[#3E322C] break-words mt-0.5">
                  {inputVal}
                </div>
              </div>
              <div className="min-w-0 rounded-xl bg-[#F7FCF8] border border-[#D8F3DC] p-2.5">
                <div className="text-[11px] font-bold text-[#2E7D4F]">
                  Đáp án chuẩn:
                </div>
                <div className="font-bold text-[#1B4332] break-words mt-0.5">
                  {item.sentence_vi}
                </div>
              </div>
            </div>

            {item.grammar_point && (
              <div className="rounded-xl bg-[#FFF3B0]/55 border border-[#EED874] px-3 py-1.5 text-xs font-bold text-[#7A5600] break-words">
                💡 Điểm cần nhớ: {item.grammar_point}
              </div>
            )}
          </div>
        )}

        {/* Feedback: Việt -> Trung */}
        {direction === 'vi_to_zh' && viToZhResult && (
          <div className="rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] p-3.5 space-y-2">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex flex-wrap items-center gap-2">
                <span
                  className={`px-3 py-0.5 rounded-full border text-xs font-extrabold ${
                    viToZhResult.isExact ||
                    (viToZhResult.containsTargetWord &&
                      viToZhResult.scorePercent >= 70)
                      ? 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]'
                      : 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7D223D]'
                  }`}
                >
                  Độ khớp ký tự: {viToZhResult.scorePercent}%
                </span>
                {item.target_keyword && (
                  <span className="text-xs font-bold text-[#5C4E46]">
                    Từ khóa ({item.target_keyword}):{' '}
                    {viToZhResult.containsTargetWord ? 'Có ✓' : 'Chưa thấy ✗'}
                  </span>
                )}
              </div>

              <div className="flex flex-wrap items-center gap-1.5">
                <button
                  onClick={() => void playAudio(item.audio_example, item.sentence_zh, speed)}
                  className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#FFF3E3] hover:bg-[#FFE8CC] border border-[#F3C998] text-xs font-bold text-[#8C5828] cursor-pointer"
                >
                  <Volume2 className="w-3.5 h-3.5" />
                  Nghe câu mẫu
                </button>
                <button
                  type="button"
                  onClick={() => changeSpeed(0.75)}
                  className={`px-2 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer ${
                    speed === 0.75
                      ? 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]'
                      : 'bg-white border-[#EDE2D3] text-[#7C6E66]'
                  }`}
                >
                  0.75x
                </button>
                <button
                  type="button"
                  onClick={() => changeSpeed(1.0)}
                  className={`px-2 py-1 rounded-full border text-[11px] font-extrabold cursor-pointer ${
                    speed === 1.0
                      ? 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]'
                      : 'bg-white border-[#EDE2D3] text-[#7C6E66]'
                  }`}
                >
                  1.0x
                </button>
              </div>
            </div>

            <div className="font-hanzi text-lg font-bold leading-normal break-words">
              <span className="font-sans text-xs font-bold text-[#7C6E66] mr-2">
                So khớp từng chữ:
              </span>
              {viToZhResult.diffs.map((d, i) => (
                <span
                  key={i}
                  className={d.matched ? 'text-[#2E9E5B]' : 'text-[#E11D48] underline'}
                >
                  {d.char}
                </span>
              ))}
            </div>

            <div className="text-sm font-bold text-[#1B4332] bg-[#F7FCF8] border border-[#D8F3DC] rounded-xl px-3 py-2 break-words">
              <span className="text-xs text-[#2E7D4F] mr-2">Câu mẫu chuẩn:</span>
              <span className="font-hanzi text-base">{item.sentence_zh}</span>
            </div>

            {item.grammar_point && (
              <div className="rounded-xl bg-[#FFF3B0]/55 border border-[#EED874] px-3 py-1.5 text-xs font-bold text-[#7A5600] break-words">
                💡 Điểm cần nhớ: {item.grammar_point}
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
