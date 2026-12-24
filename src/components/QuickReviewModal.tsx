import React, { useEffect, useRef, useState } from 'react';
import {
  CheckCircle2,
  Eye,
  EyeOff,
  Flame,
  Sparkles,
  Volume2,
  X,
  XCircle,
  Zap,
} from 'lucide-react';
import {
  completeQuickReview,
  getQuickReviewSession,
  recordTypingResult,
} from '../api/tauri';
import type { QuickReviewSession } from '../types';
import { gradeZhToVi, type ZhToViGrade } from '../utils/translationGrade';
import { playAudio } from '../utils/tts';
import { TonePinyin } from './TonePinyin';

interface QuickReviewModalProps {
  isOpen: boolean;
  activeLevel: string;
  onClose: () => void;
  onCompleted: () => void;
  onGoToFullLesson: () => void;
}

export const QuickReviewModal: React.FC<QuickReviewModalProps> = ({
  isOpen,
  activeLevel,
  onClose,
  onCompleted,
  onGoToFullLesson,
}) => {
  const [session, setSession] = useState<QuickReviewSession | null>(null);
  const [loading, setLoading] = useState(false);
  const [step, setStep] = useState<number>(0); // 0..4 = 5 words, 5 = 1 sentence, 6 = done
  const [speed, setSpeed] = useState<0.75 | 1.0>(1.0);
  const [combo, setCombo] = useState(0);

  const [inputVal, setInputVal] = useState('');
  const [wordStatus, setWordStatus] = useState<'idle' | 'correct' | 'wrong'>('idle');
  const [showTransPinyin, setShowTransPinyin] = useState(false);
  const [transGrade, setTransGrade] = useState<ZhToViGrade | null>(null);
  const [finishing, setFinishing] = useState(false);

  const isComposingRef = useRef(false);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!isOpen) return;
    setStep(0);
    setCombo(0);
    setInputVal('');
    setWordStatus('idle');
    setTransGrade(null);
    setLoading(true);
    void getQuickReviewSession(activeLevel)
      .then((res) => {
        setSession(res);
        setShowTransPinyin(
          res.translation.hsk_level === '1' || res.translation.hsk_level === '2'
        );
      })
      .finally(() => setLoading(false));
  }, [isOpen, activeLevel]);

  useEffect(() => {
    if (!isOpen) return;
    setInputVal('');
    setWordStatus('idle');
    setTransGrade(null);
    setTimeout(() => inputRef.current?.focus(), 40);
  }, [step, isOpen]);

  if (!isOpen) return null;

  const words = session?.words ?? [];
  const totalSteps = words.length + 1;
  const isWordStep = step < words.length;
  const curWord = isWordStep ? words[step] : null;
  const curTrans = session?.translation ?? null;

  const finishSession = async () => {
    if (finishing) return;
    setFinishing(true);
    try {
      await completeQuickReview();
      onCompleted();
    } catch (err) {
      console.error('Failed to complete quick review:', err);
    } finally {
      setFinishing(false);
      setStep(totalSteps);
    }
  };

  const advanceStep = () => {
    if (step + 1 < totalSteps) {
      setStep((s) => s + 1);
    } else {
      void finishSession();
    }
  };

  const handleSubmitWord = async () => {
    if (!curWord || isComposingRef.current) return;
    const trimmed = inputVal.trim();
    if (!trimmed) return;

    if (wordStatus !== 'idle') {
      advanceStep();
      return;
    }

    const ok = trimmed === curWord.hanzi.trim();
    if (ok) {
      setWordStatus('correct');
      setCombo((c) => c + 1);
      await recordTypingResult(curWord.id, true).catch(() => undefined);
      setTimeout(() => advanceStep(), 450);
    } else {
      setWordStatus('wrong');
      setCombo(0);
      await recordTypingResult(curWord.id, false).catch(() => undefined);
    }
  };

  const handleSubmitTranslation = () => {
    if (!curTrans || isComposingRef.current) return;
    if (transGrade) {
      void finishSession();
      return;
    }
    if (!inputVal.trim()) return;
    const res = gradeZhToVi(
      inputVal,
      curTrans.target_keyword,
      curTrans.sentence_vi
    );
    setTransGrade(res);
  };

  return (
    <div className="fixed inset-0 z-[95] flex items-center justify-center p-4 bg-[#2C2018]/45 backdrop-blur-xs">
      <div className="w-full max-w-xl rounded-3xl bg-[#FFFBF5] border-2 border-[#EDE2D3] shadow-2xl p-5 sm:p-6 space-y-4">
        {/* Top Bar */}
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <span className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[#FFF3B0] border border-[#E5C95C] text-xs font-extrabold text-[#7A5600]">
              <Zap className="w-3.5 h-3.5" />
              Ôn nhanh 3 phút
            </span>
            {step < totalSteps && (
              <span className="px-2.5 py-1 rounded-full bg-white border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46]">
                {step + 1}/{totalSteps}
              </span>
            )}
          </div>

          <div className="flex items-center gap-2">
            {combo > 0 && step < totalSteps && (
              <span className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-[#FFE8D6] border border-[#F59A6E] text-xs font-extrabold text-[#9A3412]">
                <Flame className="w-3.5 h-3.5" /> x{combo}
              </span>
            )}
            <button
              type="button"
              aria-label="Đóng"
              onClick={onClose}
              className="p-1.5 rounded-full bg-white border border-[#EDE2D3] hover:bg-[#F3EBE1] text-[#7C6E66] cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Progress Bar */}
        <div className="w-full h-2 rounded-full bg-[#F3E9DC] overflow-hidden">
          <div
            className="h-full rounded-full bg-gradient-to-r from-[#8CD790] to-[#52B788] transition-all duration-300"
            style={{
              width: `${Math.min(100, Math.round((Math.min(step, totalSteps) / Math.max(1, totalSteps)) * 100))}%`,
            }}
          />
        </div>

        {loading ? (
          <div className="py-12 text-center text-sm font-bold text-[#7C6E66]">
            Đang chọn 5 từ ưu tiên và 1 câu dịch ngắn...
          </div>
        ) : step >= totalSteps ? (
          <div className="rounded-2xl bg-white border border-[#A7DFB2] p-6 text-center space-y-4">
            <Sparkles className="w-11 h-11 mx-auto text-[#2E9E5B]" />
            <h2 className="text-xl font-extrabold text-[#1B4332]">
              Tuyệt vời! Bạn đã giữ vững chuỗi ngày học chỉ trong 3 phút (+15 lá tre)
            </h2>
            <p className="text-xs font-semibold text-[#5C4E46]">
              Thông báo nhắc nhở hôm nay đã tự động tắt để bạn yên tâm nghỉ ngơi!
            </p>
            <div className="flex flex-wrap items-center justify-center gap-2.5 pt-1">
              <button
                type="button"
                onClick={onClose}
                className="px-5 py-2.5 rounded-full bg-[#FFFBF5] hover:bg-[#F3EBE1] border border-[#EDE2D3] text-xs font-extrabold text-[#3E322C] cursor-pointer"
              >
                Về Tổng quan
              </button>
              <button
                type="button"
                onClick={onGoToFullLesson}
                className="px-6 py-2.5 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-xs font-extrabold shadow-xs cursor-pointer"
              >
                Học tiếp 1 bài đầy đủ →
              </button>
            </div>
          </div>
        ) : isWordStep && curWord ? (
          <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span className="px-2.5 py-0.5 rounded-full bg-[#CFE8FF] border border-[#9CCBFF] text-[11px] font-extrabold text-[#1D4E78]">
                HSK {curWord.hsk_level} • {curWord.part_of_speech || 'Từ vựng'}
              </span>

              <div className="flex items-center gap-1.5">
                <div className="inline-flex rounded-full bg-[#FFFBF5] border border-[#EDE2D3] p-0.5 text-[11px] font-extrabold">
                  <button
                    type="button"
                    onClick={() => setSpeed(0.75)}
                    className={`px-2 py-0.5 rounded-full cursor-pointer ${
                      speed === 0.75 ? 'bg-[#FFE8CC] text-[#7C3D12]' : 'text-[#7C6E66]'
                    }`}
                  >
                    0.75x
                  </button>
                  <button
                    type="button"
                    onClick={() => setSpeed(1.0)}
                    className={`px-2 py-0.5 rounded-full cursor-pointer ${
                      speed === 1.0 ? 'bg-[#FFE8CC] text-[#7C3D12]' : 'text-[#7C6E66]'
                    }`}
                  >
                    1.0x
                  </button>
                </div>
                <button
                  type="button"
                  onClick={() => void playAudio(curWord.audio_word, curWord.hanzi, speed)}
                  className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer"
                >
                  <Volume2 className="w-3.5 h-3.5" />
                  Nghe
                </button>
              </div>
            </div>

            <div className="text-center py-2 space-y-1">
              <div className="text-xs font-bold uppercase tracking-wide text-[#7C6E66]">
                Gõ chữ Hán tương ứng
              </div>
              <div className="text-2xl font-extrabold text-[#3E322C]">
                {curWord.meaning_vi}
              </div>
            </div>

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
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  if (isComposingRef.current || e.nativeEvent.isComposing) return;
                  e.preventDefault();
                  void handleSubmitWord();
                }
              }}
              placeholder="Gõ chữ Hán bằng bộ gõ Pinyin rồi nhấn Enter..."
              className="w-full px-4 py-3 rounded-2xl border-2 border-[#CFE8FF] bg-[#FFFBF5] font-hanzi text-xl font-bold text-center text-[#3E322C] focus:outline-none focus:border-[#4A90E2]"
            />

            {wordStatus === 'correct' && (
              <div className="rounded-xl bg-[#D8F3DC] border border-[#8AD39B] px-3.5 py-2 text-xs font-extrabold text-[#1B4332] flex items-center justify-center gap-1.5">
                <CheckCircle2 className="w-4 h-4" />
                Chính xác: <span className="font-hanzi text-sm">{curWord.hanzi}</span> ({curWord.pinyin})
              </div>
            )}

            {wordStatus === 'wrong' && (
              <div className="rounded-xl bg-[#FFD6E0] border border-[#F6ADC0] px-3.5 py-2.5 text-xs font-bold text-[#7A1C35] flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <XCircle className="w-4 h-4 shrink-0" />
                  <span>
                    Đáp án đúng: <strong className="font-hanzi text-base">{curWord.hanzi}</strong>{' '}
                    <TonePinyin pinyin={curWord.pinyin} className="inline-block" />
                  </span>
                </div>
                <button
                  type="button"
                  onClick={advanceStep}
                  className="px-3 py-1 rounded-full bg-white border border-[#F6ADC0] text-xs font-extrabold text-[#7A1C35] cursor-pointer"
                >
                  Tiếp tục →
                </button>
              </div>
            )}

            {wordStatus === 'idle' && (
              <div className="flex justify-end">
                <button
                  type="button"
                  onClick={() => void handleSubmitWord()}
                  className="px-5 py-2 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-xs font-extrabold cursor-pointer"
                >
                  Kiểm tra (Enter)
                </button>
              </div>
            )}
          </div>
        ) : curTrans ? (
          <div className="rounded-2xl bg-white border border-[#EDE2D3] p-5 space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span className="px-2.5 py-0.5 rounded-full bg-[#FFE8CC] border border-[#F3C998] text-[11px] font-extrabold text-[#7C3D12]">
                Câu dịch chốt phiên • HSK {curTrans.hsk_level}
              </span>
              <div className="flex items-center gap-1.5">
                <button
                  type="button"
                  onClick={() => setShowTransPinyin((v) => !v)}
                  className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] text-[11px] font-extrabold text-[#5C4E46] cursor-pointer"
                >
                  {showTransPinyin ? <Eye className="w-3 h-3" /> : <EyeOff className="w-3 h-3" />}
                  Pinyin
                </button>
                <button
                  type="button"
                  onClick={() => void playAudio(curTrans.audio_example, curTrans.sentence_zh, speed)}
                  className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#CFE8FF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer"
                >
                  <Volume2 className="w-3.5 h-3.5" /> Nghe
                </button>
              </div>
            </div>

            <div className="rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3] p-4 text-center space-y-1.5">
              <div className="font-hanzi text-xl font-extrabold text-[#3E322C]">
                {curTrans.sentence_zh}
              </div>
              {(showTransPinyin || transGrade !== null) && curTrans.sentence_pinyin && (
                <div className="text-xs font-semibold text-[#5C4E46]">
                  {curTrans.sentence_pinyin}
                </div>
              )}
            </div>

            <input
              ref={inputRef}
              type="text"
              value={inputVal}
              onChange={(e) => setInputVal(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  e.preventDefault();
                  handleSubmitTranslation();
                }
              }}
              placeholder="Gõ nhanh nghĩa tiếng Việt của câu trên..."
              className="w-full px-4 py-3 rounded-2xl border-2 border-[#EED874] bg-white text-sm font-bold text-[#3E322C] focus:outline-none focus:border-[#D97706]"
            />

            {transGrade && (
              <div className="rounded-xl bg-[#D8F3DC]/65 border border-[#8AD39B] p-3 text-xs space-y-1">
                <div className="font-extrabold text-[#1B4332]">
                  {transGrade.label} ({transGrade.scorePercent}%)
                </div>
                <div className="font-semibold text-[#3E322C]">
                  Đáp án chuẩn: <strong>{curTrans.sentence_vi}</strong>
                </div>
              </div>
            )}

            <div className="flex justify-end">
              <button
                type="button"
                disabled={finishing}
                onClick={handleSubmitTranslation}
                className="px-5 py-2 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-xs font-extrabold cursor-pointer disabled:opacity-50"
              >
                {transGrade ? 'Hoàn tất phiên →' : 'Kiểm tra & Hoàn tất'}
              </button>
            </div>
          </div>
        ) : null}
      </div>
    </div>
  );
};
