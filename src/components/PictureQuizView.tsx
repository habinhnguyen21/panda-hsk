import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  CheckCircle2,
  Flame,
  Keyboard,
  MousePointerClick,
  RefreshCw,
  Volume2,
  XCircle,
} from 'lucide-react';
import { getPictureQuizWords, recordPictureQuizResult } from '../api/tauri';
import type { WordWithSrs } from '../types';
import { playAudio } from '../utils/tts';
import { TonePinyin } from './TonePinyin';
import { hasVocabIcon, VocabIllustration } from './VocabIllustration';

interface PictureQuizViewProps {
  activeLevel: string;
  onLeavesEarned?: () => void;
  onRoundCompleted?: (passed: boolean) => void;
}

const CATEGORIES = [
  { id: 'all', label: 'Tất cả' },
  { id: 'dong_vat', label: 'Con vật' },
  { id: 'trai_cay', label: 'Trái cây' },
  { id: 'do_vat', label: 'Đồ vật' },
  { id: 'do_an', label: 'Món ăn' },
];

function primaryMw(raw: string): string {
  const first = raw.split(/[/、,;]/)[0]?.split('(')[0]?.trim() ?? '';
  const hanzi = Array.from(first)
    .filter((c) => c >= '\u4E00' && c <= '\u9FFF')
    .join('');
  return hanzi || '个';
}

function shuffle<T>(arr: T[]): T[] {
  const copy = [...arr];
  for (let i = copy.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [copy[i], copy[j]] = [copy[j], copy[i]];
  }
  return copy;
}

export const PictureQuizView: React.FC<PictureQuizViewProps> = ({
  activeLevel,
  onLeavesEarned,
  onRoundCompleted,
}) => {
  const [category, setCategory] = useState<string>('all');
  const [mode, setMode] = useState<'mc' | 'ime'>('mc');
  const [pool, setPool] = useState<WordWithSrs[]>([]);
  const [distractorPool, setDistractorPool] = useState<WordWithSrs[]>([]);
  const [loading, setLoading] = useState(true);
  const [idx, setIdx] = useState(0);
  const [combo, setCombo] = useState(0);
  const [maxCombo, setMaxCombo] = useState(0);
  const [roundTotal, setRoundTotal] = useState(0);
  const [roundCorrect, setRoundCorrect] = useState(0);
  const [finished, setFinished] = useState(false);
  const [imeVal, setImeVal] = useState('');
  const [result, setResult] = useState<{
    chosen: string;
    isCorrect: boolean;
  } | null>(null);

  const isComposingRef = useRef(false);
  const imeInputRef = useRef<HTMLInputElement>(null);
  const roundReportedRef = useRef(false);

  const loadWords = useCallback(async () => {
    setLoading(true);
    setFinished(false);
    setIdx(0);
    setCombo(0);
    setMaxCombo(0);
    setRoundTotal(0);
    setRoundCorrect(0);
    roundReportedRef.current = false;
    setResult(null);
    setImeVal('');
    try {
      const rows = await getPictureQuizWords(activeLevel, category, 10);
      const valid = shuffle(rows.filter((w) => hasVocabIcon(w.hanzi))).slice(0, 10);
      setPool(valid);
      if (valid.length > 0 && valid.length < 4 && category !== 'all') {
        const allRows = await getPictureQuizWords(activeLevel, 'all', 12);
        setDistractorPool(allRows.filter((w) => hasVocabIcon(w.hanzi)));
      } else {
        setDistractorPool(valid);
      }
    } finally {
      setLoading(false);
    }
  }, [activeLevel, category]);

  useEffect(() => {
    void loadWords();
  }, [loadWords]);

  const curWord = pool[idx] ?? null;

  const options = useMemo(() => {
    if (!curWord) return [];
    const source = distractorPool.length >= 4 ? distractorPool : pool;
    const others = shuffle(source.filter((w) => w.hanzi !== curWord.hanzi)).slice(
      0,
      3
    );
    return shuffle([curWord, ...others]);
  }, [curWord, pool, distractorPool]);

  const passThreshold = Math.ceil(pool.length * 0.7);

  const submitAnswer = useCallback(
    async (rawInput: string) => {
      if (!curWord || result !== null) return;
      const trimmed = rawInput.trim();
      if (!trimmed) return;

      const mw = primaryMw(curWord.measure_word);
      const acceptedPhrase = `一${mw}${curWord.hanzi}`;
      const isCorrect =
        trimmed === curWord.hanzi || trimmed === acceptedPhrase;

      setResult({ chosen: trimmed, isCorrect });
      const nextCombo = isCorrect ? combo + 1 : 0;
      setCombo(nextCombo);
      if (nextCombo > maxCombo) setMaxCombo(nextCombo);
      const nextTotal = roundTotal + 1;
      const nextCorrect = roundCorrect + (isCorrect ? 1 : 0);
      setRoundTotal(nextTotal);
      setRoundCorrect(nextCorrect);
      if (pool.length > 0 && nextTotal >= pool.length && !roundReportedRef.current) {
        roundReportedRef.current = true;
        onRoundCompleted?.(nextCorrect >= Math.ceil(pool.length * 0.7));
      }

      try {
        const awarded = await recordPictureQuizResult(
          curWord.id,
          isCorrect,
          nextCombo
        );
        if (awarded > 0) onLeavesEarned?.();
      } catch (err) {
        console.error('Failed to record picture quiz:', err);
      }
    },
    [curWord, result, combo, maxCombo, roundTotal, roundCorrect, pool.length, onLeavesEarned, onRoundCompleted]
  );

  const goNext = useCallback(() => {
    setResult(null);
    setImeVal('');
    if (idx + 1 < pool.length) {
      setIdx((i) => i + 1);
    } else {
      setFinished(true);
    }
  }, [idx, pool.length]);

  useEffect(() => {
    if (loading || !curWord) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (result !== null) {
        if (e.key === 'Enter') {
          e.preventDefault();
          goNext();
        }
        return;
      }
      if (mode === 'mc' && ['1', '2', '3', '4'].includes(e.key)) {
        const opt = options[Number(e.key) - 1];
        if (opt) {
          e.preventDefault();
          void submitAnswer(opt.hanzi);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [loading, curWord, result, mode, options, submitAnswer, goNext]);

  useEffect(() => {
    if (mode === 'ime' && result === null) {
      setTimeout(() => imeInputRef.current?.focus(), 30);
    }
  }, [mode, idx, result]);

  if (loading) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
        Đang chuẩn bị bộ thẻ Nhìn hình đoán từ...
      </div>
    );
  }

  if (!curWord) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
        Chưa có từ vựng có hình minh họa trong chủ đề này ở HSK {activeLevel}.
      </div>
    );
  }

  if (finished) {
    const passed = roundCorrect >= passThreshold;
    return (
      <div className="rounded-3xl bg-white border-2 border-[#EDE2D3] p-6 max-w-2xl mx-auto space-y-4 text-center shadow-2xs">
        <h2 className="text-xl font-extrabold text-[#3E322C]">
          Tổng kết Nhìn hình đoán chữ — HSK {activeLevel}
        </h2>
        <div className="grid grid-cols-2 gap-3 max-w-sm mx-auto">
          <div className="rounded-2xl bg-[#D8F3DC]/60 border border-[#A7DFB2] p-3">
            <div className="text-xs font-bold text-[#1B4332]">Số câu đúng</div>
            <div className="text-2xl font-extrabold text-[#1B4332]">
              {roundCorrect}/{pool.length}
            </div>
          </div>
          <div className="rounded-2xl bg-[#FFF3B0]/70 border border-[#EED874] p-3">
            <div className="text-xs font-bold text-[#7A5600]">Combo cao nhất</div>
            <div className="text-2xl font-extrabold text-[#7A5600]">
              x{maxCombo}
            </div>
          </div>
        </div>
        <div
          className={`inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-xs font-extrabold border ${
            passed
              ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
              : 'bg-[#FFD6E0] border-[#F6ADC0] text-[#9D174D]'
          }`}
        >
          {passed
            ? `Đạt chuẩn (≥ ${passThreshold}/${pool.length} câu)`
            : `Chưa đạt (cần ≥ ${passThreshold}/${pool.length} câu)`}
        </div>
        <div>
          <button
            type="button"
            onClick={() => void loadWords()}
            className="inline-flex items-center gap-1.5 px-5 py-2.5 rounded-full bg-[#3E322C] text-white text-xs font-extrabold cursor-pointer hover:opacity-90 transition"
          >
            <RefreshCw className="w-3.5 h-3.5" /> Chơi lượt mới ({pool.length} câu) →
          </button>
        </div>
      </div>
    );
  }

  const mw = primaryMw(curWord.measure_word);
  const fullPhrase = `一${mw}${curWord.hanzi}`;

  return (
    <div className="space-y-3.5 max-w-3xl mx-auto">
      {/* Category chips & mode switch */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-1.5">
          {CATEGORIES.map((c) => (
            <button
              key={c.id}
              type="button"
              onClick={() => setCategory(c.id)}
              className={`px-3 py-1.5 rounded-full border text-xs font-extrabold cursor-pointer transition ${
                category === c.id
                  ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
                  : 'bg-white border-[#EDE2D3] text-[#7C6E66] hover:bg-[#FFFBF5]'
              }`}
            >
              {c.label}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-2">
          {combo > 0 && (
            <span className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-[#FFE8D6] border border-[#F59A6E] text-xs font-extrabold text-[#9A3412]">
              <Flame className="w-3.5 h-3.5" /> Combo x{combo}
            </span>
          )}
          <div className="inline-flex rounded-full bg-white border border-[#EDE2D3] p-0.5 text-xs font-extrabold">
            <button
              type="button"
              onClick={() => setMode('mc')}
              className={`inline-flex items-center gap-1 px-3 py-1 rounded-full cursor-pointer ${
                mode === 'mc' ? 'bg-[#FFF3B0] text-[#7A5600]' : 'text-[#7C6E66]'
              }`}
            >
              <MousePointerClick className="w-3.5 h-3.5" /> 4 đáp án (1–4)
            </button>
            <button
              type="button"
              onClick={() => setMode('ime')}
              className={`inline-flex items-center gap-1 px-3 py-1 rounded-full cursor-pointer ${
                mode === 'ime' ? 'bg-[#CFE8FF] text-[#1D4E78]' : 'text-[#7C6E66]'
              }`}
            >
              <Keyboard className="w-3.5 h-3.5" /> Gõ IME
            </button>
          </div>
        </div>
      </div>

      {/* Main Card */}
      <div
        className={`rounded-3xl bg-white border-2 p-5 shadow-2xs flex flex-col items-center space-y-4 transition ${
          result
            ? result.isCorrect
              ? 'border-[#52B788]'
              : 'border-[#F6ADC0]'
            : 'border-[#EDE2D3]'
        }`}
      >
        <div className="w-full flex items-center justify-between text-xs font-extrabold text-[#7C6E66]">
          <div className="flex items-center gap-2">
            <span>
              Câu {idx + 1} / {pool.length}
            </span>
            <span className="px-2 py-0.5 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] text-[11px] text-[#5C4E46]">
              HSK {activeLevel} · Đạt ≥ {passThreshold}/{pool.length}
            </span>
          </div>
          <button
            type="button"
            onClick={() => void loadWords()}
            className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] hover:bg-[#F3EBE1] cursor-pointer"
          >
            <RefreshCw className="w-3 h-3" /> Trộn lại
          </button>
        </div>

        <VocabIllustration hanzi={curWord.hanzi} className="w-36 h-36 sm:w-40 sm:h-40" />

        {mode === 'mc' && (
          <div className="text-sm font-extrabold text-[#5C4E46] bg-[#FFFBF5] border border-[#EDE2D3] px-4 py-1.5 rounded-full">
            Gợi ý lượng từ: <span className="font-hanzi text-base">一 {mw} ____</span>
          </div>
        )}

        {mode === 'mc' ? (
          <div className="w-full grid grid-cols-2 sm:grid-cols-4 gap-2.5">
            {options.map((opt, oIdx) => {
              const isAnswer = opt.hanzi === curWord.hanzi;
              const isChosen = result?.chosen === opt.hanzi;
              let cls =
                'bg-[#FFFBF5] hover:bg-[#FFF3B0]/70 border-[#EDE2D3] text-[#3E322C] cursor-pointer';
              if (result) {
                if (isAnswer) {
                  cls = 'bg-[#D8F3DC] border-[#2E9E5B] text-[#1B4332]';
                } else if (isChosen) {
                  cls = 'bg-[#FFD6E0] border-[#E63946] text-[#9D174D]';
                } else {
                  cls = 'bg-[#F5EFE6] border-[#E2D6C7] text-[#9C8B7E] opacity-70';
                }
              }
              return (
                <button
                  key={opt.id}
                  type="button"
                  disabled={result !== null}
                  onClick={() => void submitAnswer(opt.hanzi)}
                  className={`relative rounded-2xl border-2 py-3 px-2 font-hanzi text-xl font-extrabold transition ${cls}`}
                >
                  <span className="absolute top-1.5 left-2 font-sans text-[10px] font-extrabold opacity-60">
                    {oIdx + 1}
                  </span>
                  {opt.hanzi}
                </button>
              );
            })}
          </div>
        ) : (
          <div className="w-full max-w-sm space-y-2">
            <input
              ref={imeInputRef}
              type="text"
              disabled={result !== null}
              value={imeVal}
              onChange={(e) => setImeVal(e.target.value)}
              onCompositionStart={() => {
                isComposingRef.current = true;
              }}
              onCompositionEnd={(e) => {
                isComposingRef.current = false;
                setImeVal(e.currentTarget.value);
              }}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  if (isComposingRef.current || e.nativeEvent.isComposing) return;
                  e.preventDefault();
                  if (result) {
                    goNext();
                  } else {
                    void submitAnswer(imeVal);
                  }
                }
              }}
              placeholder="Gõ chữ Hán (VD: 苹果 hoặc 一个苹果)..."
              className="w-full px-4 py-2.5 rounded-2xl border-2 border-[#CFE8FF] bg-[#FFFBF5] font-hanzi text-xl font-bold text-center text-[#3E322C] focus:outline-none focus:border-[#4A90E2]"
            />
          </div>
        )}

        {result && (
          <div
            className={`w-full rounded-2xl border px-4 py-3 flex flex-wrap items-center justify-between gap-3 ${
              result.isCorrect
                ? 'bg-[#D8F3DC]/70 border-[#8AD39B] text-[#1B4332]'
                : 'bg-[#FFD6E0]/75 border-[#F6ADC0] text-[#7A1C35]'
            }`}
          >
            <div className="space-y-0.5 min-w-0">
              <div className="flex items-center gap-2 text-xs font-extrabold">
                {result.isCorrect ? (
                  <CheckCircle2 className="w-4 h-4 shrink-0" />
                ) : (
                  <XCircle className="w-4 h-4 shrink-0" />
                )}
                <span>
                  {result.isCorrect ? 'Chính xác!' : 'Chưa đúng — Đáp án:'}
                </span>
                <strong className="font-hanzi text-base">{curWord.hanzi}</strong>
                <TonePinyin pinyin={curWord.pinyin} className="text-xs font-bold" />
              </div>
              <div className="text-xs font-semibold">
                Nghĩa: <strong>{curWord.meaning_vi}</strong> · Lượng từ chuẩn:{' '}
                <strong className="font-hanzi text-sm">{fullPhrase}</strong>
              </div>
            </div>

            <div className="flex items-center gap-2 shrink-0">
              <button
                type="button"
                onClick={() => void playAudio(curWord.audio_word, curWord.hanzi, 1.0)}
                className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full bg-white border border-[#EDE2D3] text-xs font-extrabold text-[#1D4E78] cursor-pointer"
              >
                <Volume2 className="w-3.5 h-3.5" /> Nghe
              </button>
              <button
                type="button"
                onClick={goNext}
                className="px-4 py-1.5 rounded-full bg-[#3E322C] text-white text-xs font-extrabold cursor-pointer"
              >
                {idx + 1 < pool.length ? 'Câu tiếp (Enter) →' : 'Xem kết quả (Enter) →'}
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
