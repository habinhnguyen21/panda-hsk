import React, { useEffect, useState } from 'react';
import { CheckCircle2, HelpCircle, Volume2, XCircle } from 'lucide-react';
import { getConfusablePairs } from '../api/tauri';
import type { ConfusablePair } from '../types';
import { playAudio } from '../utils/tts';
import { TonePinyin } from './TonePinyin';

const PAIR_FILTERS = [
  { id: 'all', label: 'Tất cả' },
  { id: 'homophone', label: 'Đồng âm' },
  { id: 'han_viet_trap', label: 'Hán-Việt lệch nghĩa' },
  { id: 'near_synonym', label: 'Gần nghĩa' },
];

const TYPE_BADGES: Record<string, { label: string; cls: string }> = {
  homophone: {
    label: 'Đồng âm / Gần hình',
    cls: 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]',
  },
  han_viet_trap: {
    label: 'Bẫy Hán-Việt',
    cls: 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7A1C35]',
  },
  near_synonym: {
    label: 'Gần nghĩa HSK',
    cls: 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]',
  },
};

export const ConfusablePairsView: React.FC = () => {
  const [filter, setFilter] = useState<string>('all');
  const [pairs, setPairs] = useState<ConfusablePair[]>([]);
  const [loading, setLoading] = useState<boolean>(true);
  const [quizAnswers, setQuizAnswers] = useState<Record<string, string>>({});

  useEffect(() => {
    let active = true;
    setLoading(true);
    getConfusablePairs(filter)
      .then((res) => {
        if (active) setPairs(res);
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [filter]);

  return (
    <div className="space-y-4 min-w-0">
      {/* Filter Pills */}
      <div className="flex flex-wrap items-center gap-2">
        {PAIR_FILTERS.map((f) => {
          const active = filter === f.id;
          return (
            <button
              key={f.id}
              type="button"
              onClick={() => setFilter(f.id)}
              className={`px-3.5 py-1.5 rounded-full border text-xs font-extrabold transition cursor-pointer ${
                active
                  ? 'bg-[#FFE8CC] border-[#F3C998] text-[#3E322C] shadow-2xs'
                  : 'bg-white border-[#EDE2D3] text-[#7C6E66] hover:bg-[#FBF4E9]'
              }`}
            >
              {f.label}
            </button>
          );
        })}
      </div>

      {loading ? (
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-8 text-center text-sm font-bold text-[#7C6E66]">
          Đang tải danh sách cặp từ dễ nhầm...
        </div>
      ) : (
        <div className="space-y-4">
          {pairs.map((pair) => {
            const badge = TYPE_BADGES[pair.pair_type] ?? {
              label: pair.pair_type,
              cls: 'bg-[#F3EBE1] border-[#DFD2C3] text-[#5C4E46]',
            };
            const colsCls =
              pair.items.length >= 3
                ? 'grid-cols-1 md:grid-cols-3'
                : 'grid-cols-1 md:grid-cols-2';

            return (
              <div
                key={pair.id}
                className="rounded-2xl bg-white border border-[#EDE2D3] p-4 md:p-5 shadow-2xs space-y-3 min-w-0"
              >
                {/* Card Header */}
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2 flex-wrap">
                    <h3 className="text-lg font-extrabold text-[#3E322C] font-cjk">
                      {pair.title}
                    </h3>
                    <span
                      className={`px-2.5 py-0.5 rounded-full border text-[11px] font-extrabold ${badge.cls}`}
                    >
                      {badge.label}
                    </span>
                  </div>
                  <span className="px-2.5 py-0.5 rounded-full bg-[#FBF4E9] border border-[#E5D9C8] text-[11px] font-extrabold text-[#7C6E66]">
                    HSK {pair.hsk_level}
                  </span>
                </div>

                {/* 2-3 Parallel Columns */}
                <div className={`grid ${colsCls} gap-3`}>
                  {pair.items.map((item, idx) => (
                    <div
                      key={`${pair.id}-${idx}`}
                      className="min-w-0 rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3] p-3.5 space-y-2"
                    >
                      <div className="flex items-start justify-between gap-2">
                        <div className="min-w-0">
                          <div className="font-cjk text-2xl font-bold text-[#3E322C] leading-normal break-words">
                            {item.hanzi}
                          </div>
                          <div className="flex flex-wrap items-center gap-2">
                            <TonePinyin
                              pinyin={item.pinyin}
                              className="text-sm font-semibold"
                            />
                            <span className="text-[11px] font-bold text-[#8C7A6B]">
                              [{item.han_viet}]
                            </span>
                          </div>
                        </div>
                        <button
                          type="button"
                          onClick={() =>
                            void playAudio(null, item.hanzi.replace(/\s*\([^)]*\)/g, ''))
                          }
                          title="Nghe phát âm"
                          className="p-2 rounded-full bg-[#FFE8CC] hover:bg-[#FADAB2] border border-[#F3C998] text-[#3E322C] shrink-0 cursor-pointer"
                        >
                          <Volume2 className="w-4 h-4" />
                        </button>
                      </div>

                      <div className="text-sm font-extrabold text-[#B83B5E] break-words">
                        {item.meaning_vi}
                      </div>
                      <div className="text-xs font-semibold text-[#5C4E46] leading-relaxed break-words">
                        {item.usage_tip}
                      </div>
                      <div className="rounded-xl bg-white border border-[#EDE2D3] p-2.5 space-y-1">
                        <div className="font-cjk text-sm font-bold text-[#3E322C] break-words leading-normal">
                          {item.example_zh}
                        </div>
                        <div className="text-xs font-semibold text-[#7C6E66] break-words">
                          {item.example_vi}
                        </div>
                      </div>
                    </div>
                  ))}
                </div>

                {/* Quick Quiz */}
                {pair.quick_quiz.map((q, qIdx) => {
                  const key = `${pair.id}-${qIdx}`;
                  const chosen = quizAnswers[key];
                  const isCorrect = chosen === q.correct_answer;

                  return (
                    <div
                      key={key}
                      className="rounded-2xl bg-[#FFF9D6]/45 border border-[#EED874] p-3.5 space-y-2"
                    >
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="flex items-center gap-1.5 text-xs font-extrabold text-[#7A5600]">
                          <HelpCircle className="w-4 h-4 shrink-0" />
                          <span>Quiz nhanh:</span>
                          <span className="font-cjk text-sm text-[#3E322C]">
                            {q.question_zh}
                          </span>
                        </div>
                        <span className="text-xs font-semibold text-[#7C6E66]">
                          ({q.question_vi})
                        </span>
                      </div>

                      <div className="flex flex-wrap items-center gap-2">
                        {q.options.map((opt) => {
                          const selected = chosen === opt;
                          const rightOpt = opt === q.correct_answer;
                          let btnCls =
                            'bg-white hover:bg-[#FBF4E9] border-[#D9CCBE] text-[#3E322C]';
                          if (chosen) {
                            if (rightOpt) {
                              btnCls =
                                'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]';
                            } else if (selected) {
                              btnCls =
                                'bg-[#FFD6E0] border-[#F6ADC0] text-[#7A1C35]';
                            }
                          }
                          return (
                            <button
                              key={opt}
                              type="button"
                              onClick={() =>
                                setQuizAnswers((prev) => ({ ...prev, [key]: opt }))
                              }
                              className={`px-4 py-1.5 rounded-full border font-cjk text-sm font-bold transition cursor-pointer ${btnCls}`}
                            >
                              {opt}
                            </button>
                          );
                        })}

                        {chosen && (
                          <span
                            className={`inline-flex items-center gap-1 text-xs font-extrabold ${
                              isCorrect ? 'text-[#1B4332]' : 'text-[#9B2226]'
                            }`}
                          >
                            {isCorrect ? (
                              <CheckCircle2 className="w-4 h-4 text-[#2E9E5B]" />
                            ) : (
                              <XCircle className="w-4 h-4 text-[#E63946]" />
                            )}
                            {q.explanation_vi}
                          </span>
                        )}
                      </div>
                    </div>
                  );
                })}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};
