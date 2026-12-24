import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  AlertCircle,
  CheckCircle2,
  ChevronRight,
  Eye,
  Headphones,
  RotateCcw,
  Sparkles,
  Volume2,
} from 'lucide-react';
import {
  getAdaptiveBatch,
  getConfusableForWord,
  recordDictationResult,
} from '../api/tauri';
import type { ConfusablePair, WordWithSrs } from '../types';
import { playAudio } from '../utils/tts';
import { ConfusableCompareModal } from './ConfusableCompareModal';
import { TonePinyin } from './TonePinyin';

interface DictationViewProps {
  selectedLevel: string;
  onStatsUpdated: () => void;
  onWeakWordsChanged: () => void;
  onSessionPassed?: () => void;
}

interface DiffToken {
  char: string;
  status: 'match' | 'wrong' | 'missing';
}

function stripPunctuation(s: string): string {
  return s
    .replace(/[\s，。！？；：、“”‘’（）()《》【】\[\],.!?;:'"—…·]/g, '')
    .trim();
}

function computeCharDiff(
  userRaw: string,
  targetRaw: string
): {
  userTokens: DiffToken[];
  targetTokens: DiffToken[];
  accuracy: number;
} {
  const uChars = Array.from(stripPunctuation(userRaw));
  const tChars = Array.from(stripPunctuation(targetRaw));

  const m = uChars.length;
  const n = tChars.length;
  if (n === 0) {
    return { userTokens: [], targetTokens: [], accuracy: 0 };
  }

  // LCS DP table
  const dp: number[][] = Array.from({ length: m + 1 }, () =>
    Array(n + 1).fill(0)
  );
  for (let i = 1; i <= m; i++) {
    for (let j = 1; j <= n; j++) {
      if (uChars[i - 1] === tChars[j - 1]) {
        dp[i][j] = dp[i - 1][j - 1] + 1;
      } else {
        dp[i][j] = Math.max(dp[i - 1][j], dp[i][j - 1]);
      }
    }
  }

  // Backtrack to align user vs target
  const userTokens: DiffToken[] = [];
  const targetTokens: DiffToken[] = [];
  let i = m;
  let j = n;
  let matchedCount = 0;

  while (i > 0 || j > 0) {
    if (i > 0 && j > 0 && uChars[i - 1] === tChars[j - 1]) {
      userTokens.push({ char: uChars[i - 1], status: 'match' });
      targetTokens.push({ char: tChars[j - 1], status: 'match' });
      matchedCount++;
      i--;
      j--;
    } else if (j > 0 && (i === 0 || dp[i][j - 1] >= dp[i - 1][j])) {
      targetTokens.push({ char: tChars[j - 1], status: 'missing' });
      j--;
    } else {
      userTokens.push({ char: uChars[i - 1], status: 'wrong' });
      i--;
    }
  }

  userTokens.reverse();
  targetTokens.reverse();

  const denom = Math.max(n, m);
  const accuracy = denom > 0 ? Math.round((matchedCount / denom) * 100) : 0;
  return { userTokens, targetTokens, accuracy };
}

export const DictationView: React.FC<DictationViewProps> = ({
  selectedLevel,
  onStatsUpdated,
  onWeakWordsChanged,
  onSessionPassed,
}) => {
  const [items, setItems] = useState<WordWithSrs[]>([]);
  const [index, setIndex] = useState(0);
  const [loading, setLoading] = useState(true);
  const [speed, setSpeed] = useState<0.75 | 1.0>(1.0);
  const [showVi, setShowVi] = useState(false);
  const [showPinyin, setShowPinyin] = useState(false);
  const [pinyinWarn, setPinyinWarn] = useState(false);
  const [inputVal, setInputVal] = useState('');
  const [graded, setGraded] = useState<{
    accuracy: number;
    userTokens: DiffToken[];
    targetTokens: DiffToken[];
  } | null>(null);
  const [confusablePairs, setConfusablePairs] = useState<ConfusablePair[]>([]);
  const [comparePair, setComparePair] = useState<ConfusablePair | null>(null);
  const [confusedMatch, setConfusedMatch] = useState<{
    word: string;
    pair: ConfusablePair;
  } | null>(null);
  const [completedCount, setCompletedCount] = useState(0);
  const sessionPassedRef = useRef(false);
  const isComposingRef = useRef(false);
  const inputRef = useRef<HTMLInputElement>(null);

  const loadBatch = useCallback(async () => {
    setLoading(true);
    try {
      const payload = await getAdaptiveBatch(selectedLevel, 'dictation', 15);
      setItems(payload.words);
      setIndex(0);
    } catch (err) {
      console.error('Failed to load dictation batch:', err);
    } finally {
      setLoading(false);
    }
  }, [selectedLevel]);

  useEffect(() => {
    setCompletedCount(0);
    sessionPassedRef.current = false;
    void loadBatch();
  }, [loadBatch]);

  const current = items[index];
  const isBeginnerLevel =
    current?.hsk_level === '1' || current?.hsk_level === '2';

  useEffect(() => {
    setInputVal('');
    setGraded(null);
    setShowVi(false);
    setShowPinyin(false);
    setPinyinWarn(false);
    setConfusedMatch(null);
    if (current) {
      getConfusableForWord(current.hanzi)
        .then((res) => setConfusablePairs(res))
        .catch(() => setConfusablePairs([]));
    } else {
      setConfusablePairs([]);
    }
    setTimeout(() => inputRef.current?.focus(), 30);
  }, [index, current?.id]);

  const playSentence = useCallback(() => {
    if (!current) return;
    void playAudio(current.audio_example, current.example_zh, speed);
  }, [current, speed]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.code === 'Space') {
        e.preventDefault();
        playSentence();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [playSentence]);

  const handleGrade = async () => {
    if (!current || isComposingRef.current) return;
    const trimmed = inputVal.trim();
    if (!trimmed) return;

    const res = computeCharDiff(trimmed, current.example_zh);
    setGraded(res);
    if (res.accuracy < 100 && confusablePairs.length > 0) {
      let found: { word: string; pair: ConfusablePair } | null = null;
      for (const pair of confusablePairs) {
        for (const it of pair.items) {
          const base = it.hanzi.split('(')[0].trim();
          if (base !== current.hanzi && trimmed.includes(base)) {
            found = { word: base, pair };
            break;
          }
        }
        if (found) break;
      }
      setConfusedMatch(found);
    }
    try {
      await recordDictationResult(current.id, res.accuracy);
      onStatsUpdated();
      if (res.accuracy < 80) {
        onWeakWordsChanged();
      }
      const nextCount = completedCount + 1;
      setCompletedCount(nextCount);
      if (nextCount >= 5 && !sessionPassedRef.current) {
        sessionPassedRef.current = true;
        onSessionPassed?.();
      }
    } catch (err) {
      console.error('Failed to record dictation result:', err);
    }
  };

  const handleNext = () => {
    if (index + 1 < items.length) {
      setIndex((i) => i + 1);
    } else {
      void loadBatch();
    }
  };

  if (loading) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
        Đang tải câu nghe chép chính tả...
      </div>
    );
  }

  if (!current) {
    return (
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
        Chưa có câu ví dụ phù hợp trong cấp độ này.
      </div>
    );
  }

  return (
    <div className="space-y-3 min-w-0">
      {/* Top Info + Audio Controls */}
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 md:p-5 shadow-xs space-y-3.5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2 flex-wrap">
            <span className="px-3 py-0.5 rounded-full bg-[#E9D8FD] border border-[#C9A9F2] text-xs font-extrabold text-[#4C1D95]">
              HSK {current.hsk_level}
            </span>
            {current.is_review_from_lower_level && (
              <span className="px-2.5 py-0.5 rounded-full bg-[#FFF3B0] border border-[#EED874] text-xs font-extrabold text-[#7A5600]">
                Ôn lại · HSK {current.hsk_level}
              </span>
            )}
            <span className="text-xs font-bold text-[#7C6E66]">
              Câu {index + 1} / {items.length}
            </span>
          </div>

          {/* Speed Toggle */}
          <div className="flex items-center gap-1.5">
            <span className="text-[11px] font-bold text-[#7C6E66]">Tốc độ:</span>
            <button
              type="button"
              onClick={() => setSpeed(0.75)}
              className={`px-3 py-1 rounded-full border text-xs font-extrabold cursor-pointer transition ${
                speed === 0.75
                  ? 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]'
                  : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#7C6E66]'
              }`}
            >
              0.75x (Chậm)
            </button>
            <button
              type="button"
              onClick={() => setSpeed(1.0)}
              className={`px-3 py-1 rounded-full border text-xs font-extrabold cursor-pointer transition ${
                speed === 1.0
                  ? 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]'
                  : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#7C6E66]'
              }`}
            >
              1.0x (Chuẩn)
            </button>
          </div>
        </div>

        {/* Big Play Button */}
        <div className="flex flex-col items-center justify-center py-2 space-y-2.5">
          <div className="flex flex-wrap items-center justify-center gap-3">
            <button
              type="button"
              onClick={playSentence}
              className="inline-flex items-center gap-2.5 px-7 py-3.5 rounded-full bg-[#FFE8CC] hover:bg-[#FADAB2] border-2 border-[#F3C998] text-base font-extrabold text-[#3E322C] shadow-xs transition cursor-pointer"
            >
              <Headphones className="w-5 h-5 text-[#8C5828]" />
              Phát âm câu ({speed}x)
            </button>
            <button
              type="button"
              onClick={playSentence}
              className="inline-flex items-center gap-1.5 px-4 py-2.5 rounded-full bg-[#FFFBF5] hover:bg-[#FBF4E9] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer"
              title="Phím tắt Ctrl+Space"
            >
              <RotateCcw className="w-3.5 h-3.5" />
              Nghe lại <span className="opacity-65">(Ctrl+Space)</span>
            </button>
          </div>

          {/* Optional Hint Buttons */}
          {!graded && (
            <div className="flex flex-wrap items-center justify-center gap-2">
              <button
                type="button"
                onClick={() => setShowVi((v) => !v)}
                className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[#FFFBF5] hover:bg-[#FBF4E9] border border-[#EDE2D3] text-xs font-bold text-[#5C4E46] cursor-pointer"
              >
                <Eye className="w-3.5 h-3.5" />
                {showVi ? 'Ẩn nghĩa tiếng Việt' : 'Hiện nghĩa tiếng Việt'}
              </button>

              <button
                type="button"
                onClick={() => {
                  if (!isBeginnerLevel && !showPinyin && !pinyinWarn) {
                    setPinyinWarn(true);
                    return;
                  }
                  setShowPinyin((v) => !v);
                }}
                className={`inline-flex items-center gap-1.5 px-3 py-1 rounded-full border text-xs font-bold cursor-pointer ${
                  isBeginnerLevel
                    ? 'bg-[#CFE8FF]/50 hover:bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]'
                    : 'bg-[#FFFBF5] hover:bg-[#FBF4E9] border-[#EDE2D3] text-[#7C6E66]'
                }`}
              >
                <Eye className="w-3.5 h-3.5" />
                {showPinyin
                  ? 'Ẩn gợi ý Pinyin'
                  : pinyinWarn
                  ? 'Xác nhận mở Pinyin'
                  : 'Hiện gợi ý Pinyin'}
              </button>
            </div>
          )}

          {pinyinWarn && !showPinyin && !graded && (
            <div className="text-[11px] font-bold text-[#B45309]">
              Mẹo HSK {current.hsk_level}: Hãy thử nghe 2 lần trước khi bấm xác nhận mở gợi ý Pinyin nhé!
            </div>
          )}

          {showVi && !graded && (
            <div className="text-sm font-bold text-[#5C4E46] bg-[#FFFBF5] border border-[#EDE2D3] rounded-xl px-4 py-2">
              Nghĩa: {current.example_vi}
            </div>
          )}

          {showPinyin && !graded && (
            <div className="bg-[#F5FAFF] border border-[#CFE8FF] rounded-xl px-4 py-2">
              <TonePinyin pinyin={current.example_pinyin} className="text-base font-medium" />
            </div>
          )}
        </div>
      </div>

      {/* IME Input + Diff Result */}
      <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 md:p-5 shadow-xs space-y-3">
        <div className="flex flex-wrap items-center gap-2.5">
          <input
            ref={inputRef}
            type="text"
            value={inputVal}
            onChange={(e) => setInputVal(e.target.value)}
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
                if (graded) {
                  handleNext();
                } else {
                  void handleGrade();
                }
              }
            }}
            placeholder="Nghe và gõ lại câu tiếng Trung bằng bộ gõ Pinyin rồi nhấn Enter..."
            className="flex-1 min-w-[240px] px-4 py-3 rounded-2xl border-2 border-[#E9D8FD] bg-[#FFFDF9] font-cjk text-xl font-bold text-[#3E322C] focus:outline-none focus:border-[#9B72CF]"
          />

          {!graded ? (
            <button
              type="button"
              onClick={() => void handleGrade()}
              className="px-5 py-3 rounded-2xl bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#A7DFB2] text-sm font-extrabold text-[#1B4332] cursor-pointer"
            >
              Kiểm tra (Enter)
            </button>
          ) : (
            <button
              type="button"
              onClick={handleNext}
              className="inline-flex items-center gap-1.5 px-5 py-3 rounded-2xl bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-sm font-extrabold text-[#1D4E78] cursor-pointer"
            >
              Câu tiếp <ChevronRight className="w-4 h-4" />
            </button>
          )}
        </div>

        {graded && (
          <div className="rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3] p-4 space-y-2.5">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2 flex-wrap">
                {graded.accuracy >= 90 ? (
                  <span className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[#D8F3DC] border border-[#A7DFB2] text-xs font-extrabold text-[#1B4332]">
                    <CheckCircle2 className="w-4 h-4 text-[#2E9E5B]" />
                    Chính xác {graded.accuracy}%!
                  </span>
                ) : graded.accuracy >= 80 ? (
                  <span className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[#FFF3B0] border border-[#EED874] text-xs font-extrabold text-[#7A5600]">
                    Khá tốt: {graded.accuracy}%
                  </span>
                ) : (
                  <span className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[#FFD6E0] border border-[#F6ADC0] text-xs font-extrabold text-[#7A1C35]">
                    <AlertCircle className="w-4 h-4 text-[#E63946]" />
                    Đạt {graded.accuracy}% — Đã lưu từ “{current.hanzi}” vào Sổ tay từ hay sai
                  </span>
                )}

                {graded.accuracy >= 90 && (
                  <span className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-[#D8F3DC] text-xs font-extrabold text-[#1B4332]">
                    <Sparkles className="w-3.5 h-3.5" /> +3 lá tre 🎋
                  </span>
                )}
              </div>

              <button
                type="button"
                onClick={playSentence}
                className="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-[#FFE8CC] border border-[#F3C998] text-xs font-bold text-[#3E322C] cursor-pointer"
              >
                <Volume2 className="w-3.5 h-3.5" />
                Nghe lại
              </button>
            </div>

            {/* Parallel character-by-character diff */}
            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              <div className="rounded-xl bg-white border border-[#EDE2D3] p-3 space-y-1">
                <div className="text-[11px] font-extrabold uppercase text-[#7C6E66]">
                  Câu bạn gõ
                </div>
                <div className="flex flex-wrap gap-1 font-cjk text-lg font-bold leading-normal">
                  {graded.userTokens.map((t, idx) => (
                    <span
                      key={idx}
                      className={`px-1 rounded ${
                        t.status === 'match'
                          ? 'bg-[#D8F3DC] text-[#1B4332]'
                          : 'bg-[#FFD6E0] text-[#9B2226] line-through decoration-1'
                      }`}
                    >
                      {t.char}
                    </span>
                  ))}
                </div>
              </div>

              <div className="rounded-xl bg-white border border-[#EDE2D3] p-3 space-y-1">
                <div className="text-[11px] font-extrabold uppercase text-[#7C6E66]">
                  Đáp án chuẩn (vàng = thiếu, xanh = đúng)
                </div>
                <div className="flex flex-wrap gap-1 font-cjk text-lg font-bold leading-normal">
                  {graded.targetTokens.map((t, idx) => (
                    <span
                      key={idx}
                      className={`px-1 rounded ${
                        t.status === 'match'
                          ? 'bg-[#D8F3DC] text-[#1B4332]'
                          : 'bg-[#FFF3B0] text-[#7A5600]'
                      }`}
                    >
                      {t.char}
                    </span>
                  ))}
                </div>
              </div>
            </div>

            {/* Full sentence + Pinyin + Vietnamese */}
            <div className="rounded-xl bg-white border border-[#EDE2D3] p-3 space-y-1">
              <div className="font-cjk text-base font-bold text-[#3E322C] break-words">
                {current.example_zh}
              </div>
              <TonePinyin pinyin={current.example_pinyin} className="text-sm font-medium" />
              <div className="text-xs font-semibold text-[#5C4E46]">
                {current.example_vi}
              </div>
            </div>

            {confusedMatch && (
              <div className="rounded-xl bg-[#FFF3B0] border border-[#EED874] px-3 py-2 flex flex-wrap items-center justify-between gap-2 text-xs font-extrabold text-[#7A5600]">
                <span>
                  Bạn đang gõ nhầm sang từ đồng âm/gần nghĩa{' '}
                  <span className="font-cjk text-sm">{confusedMatch.word}</span>
                </span>
                <button
                  type="button"
                  onClick={() => setComparePair(confusedMatch.pair)}
                  className="px-3 py-1 rounded-full bg-white border border-[#E5C95C] text-[11px] font-extrabold cursor-pointer"
                >
                  So sánh
                </button>
              </div>
            )}
          </div>
        )}
      </div>

      <ConfusableCompareModal
        pair={comparePair}
        onClose={() => setComparePair(null)}
      />
    </div>
  );
};
