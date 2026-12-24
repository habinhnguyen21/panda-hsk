import React, { useEffect, useState } from 'react';
import { BookOpen, Ruler, Search, Sparkles, Volume2 } from 'lucide-react';
import { getVocabHubCounts, searchWordsFts } from '../api/tauri';
import { ConfusablePairsView } from '../components/ConfusablePairsView';
import { TonePinyin } from '../components/TonePinyin';
import type { VocabHubCounts, WordWithSrs } from '../types';
import { playWordAudio } from '../utils/tts';
import { MeasureWordsPage } from './MeasureWordsPage';

interface DictionaryPageProps {
  selectedLevel: string;
  onSelectCharacter: (ch: string, wordId: number) => void;
}

const THEME_CHIPS = [
  { id: 'all', label: 'Tất cả' },
  { id: 'dong_vat', label: '🐾 Con vật' },
  { id: 'trai_cay', label: '🍎 Trái cây' },
  { id: 'do_vat', label: '📱 Đồ vật' },
  { id: 'do_an', label: '🥟 Món ăn' },
];

const LEVEL_CHIPS = [
  { id: 'all', label: 'Tất cả' },
  { id: '1', label: 'HSK 1' },
  { id: '2', label: 'HSK 2' },
  { id: '3', label: 'HSK 3' },
  { id: '4', label: 'HSK 4' },
  { id: '5', label: 'HSK 5' },
  { id: '6', label: 'HSK 6' },
  { id: '7-9', label: 'HSK 7–9' },
];

const MEASURE_STAGES = [
  { value: 'all', label: 'Tất cả' },
  { value: 'Sơ cấp', label: 'Sơ cấp' },
  { value: 'Trung cấp', label: 'Trung cấp' },
  { value: 'Cao cấp', label: 'Cao cấp' },
];

export const DictionaryPage: React.FC<DictionaryPageProps> = ({
  selectedLevel: _selectedLevel,
  onSelectCharacter,
}) => {
  const [subTab, setSubTab] = useState<'dictionary' | 'measure_lookup' | 'confusable'>('dictionary');
  const [levelFilter, setLevelFilter] = useState<string>('all');
  const [category, setCategory] = useState<string>('all');
  const [query, setQuery] = useState('');
  const [mwStage, setMwStage] = useState<string>('all');
  const [mwQuery, setMwQuery] = useState('');
  const [page, setPage] = useState(0);
  const [results, setResults] = useState<WordWithSrs[]>([]);
  const [loading, setLoading] = useState(true);
  const [counts, setCounts] = useState<VocabHubCounts | null>(null);
  const pageSize = 8;

  useEffect(() => {
    void getVocabHubCounts()
      .then((c) => setCounts(c))
      .catch(() => setCounts(null));
  }, []);

  useEffect(() => {
    setPage(0);
  }, [query, levelFilter, category]);

  useEffect(() => {
    if (subTab !== 'dictionary' || query.trim()) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (document.activeElement?.tagName === 'INPUT') return;
      if (e.key === 'ArrowLeft') {
        setPage((p) => Math.max(0, p - 1));
      } else if (e.key === 'ArrowRight' && results.length >= pageSize) {
        setPage((p) => p + 1);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [subTab, query, results.length]);

  useEffect(() => {
    let active = true;
    const timer = setTimeout(() => {
      setLoading(true);
      searchWordsFts(query, levelFilter, pageSize, page * pageSize, category)
        .then((res) => {
          if (active) setResults(res);
        })
        .finally(() => {
          if (active) setLoading(false);
        });
    }, 100);

    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [query, levelFilter, page, category]);

  return (
    <div className="flex-1 min-h-0 flex flex-col min-w-0">
      {/* Hàng 1 — Thanh chuyển tab cố định */}
      <div className="shrink-0 mb-3 flex items-center gap-2 flex-wrap">
        <button
          type="button"
          onClick={() => setSubTab('dictionary')}
          className={`h-10 px-4 whitespace-nowrap inline-flex items-center gap-2 rounded-full border text-xs font-extrabold transition cursor-pointer ${
            subTab === 'dictionary'
              ? 'bg-[#FFF3B0] border-[#EED874] text-[#3E322C] shadow-2xs'
              : 'bg-white border-[#EDE2D3] text-[#7C6E66] hover:bg-[#FFF9D6]'
          }`}
        >
          <BookOpen className="w-3.5 h-3.5 shrink-0" />
          <span>Từ điển</span>
          {counts && (
            <span className="tabular-nums text-[11px] px-2 py-0.5 rounded-full bg-white/85 border border-[#EDE2D3] text-[#5C4E46]">
              {counts.words_count.toLocaleString('vi-VN')}
            </span>
          )}
        </button>
        <button
          type="button"
          onClick={() => setSubTab('measure_lookup')}
          className={`h-10 px-4 whitespace-nowrap inline-flex items-center gap-2 rounded-full border text-xs font-extrabold transition cursor-pointer ${
            subTab === 'measure_lookup'
              ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332] shadow-2xs'
              : 'bg-white border-[#EDE2D3] text-[#7C6E66] hover:bg-[#EAF9ED]'
          }`}
        >
          <Ruler className="w-3.5 h-3.5 shrink-0" />
          <span>Lượng từ (量词)</span>
          {counts && (
            <span className="tabular-nums text-[11px] px-2 py-0.5 rounded-full bg-white/85 border border-[#EDE2D3] text-[#5C4E46]">
              {counts.measure_words_count.toLocaleString('vi-VN')}
            </span>
          )}
        </button>
        <button
          type="button"
          onClick={() => setSubTab('confusable')}
          className={`h-10 px-4 whitespace-nowrap inline-flex items-center gap-2 rounded-full border text-xs font-extrabold transition cursor-pointer ${
            subTab === 'confusable'
              ? 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7A1C35] shadow-2xs'
              : 'bg-white border-[#EDE2D3] text-[#7C6E66] hover:bg-[#FFEBF0]'
          }`}
        >
          <Sparkles className="w-3.5 h-3.5 shrink-0" />
          <span>Cặp dễ nhầm</span>
          {counts && (
            <span className="tabular-nums text-[11px] px-2 py-0.5 rounded-full bg-white/85 border border-[#EDE2D3] text-[#5C4E46]">
              {counts.confusable_pairs_count.toLocaleString('vi-VN')}
            </span>
          )}
        </button>
      </div>

      {/* Hàng 2 — Thanh lọc & tìm kiếm dùng chung cố định */}
      {subTab !== 'confusable' && (
        <div className="shrink-0 mb-3 min-h-[40px] flex items-center justify-between gap-3">
          {subTab === 'dictionary' ? (
            <div className="flex flex-wrap items-center gap-1.5 min-w-0">
              <select
                value={levelFilter}
                onChange={(e) => setLevelFilter(e.target.value)}
                aria-label="Lọc cấp HSK trong từ điển"
                className="px-3 py-1.5 rounded-full bg-[#FFF3B0]/70 border border-[#EED874] text-xs font-extrabold text-[#7A5600] outline-none cursor-pointer"
              >
                {LEVEL_CHIPS.map((l) => (
                  <option key={l.id} value={l.id}>
                    Cấp: {l.label}
                  </option>
                ))}
              </select>
              {THEME_CHIPS.map((c) => {
                const active = category === c.id;
                return (
                  <button
                    key={c.id}
                    type="button"
                    onClick={() => setCategory(c.id)}
                    className={`px-3 py-1.5 rounded-full border text-xs font-extrabold transition cursor-pointer whitespace-nowrap ${
                      active
                        ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332] shadow-2xs'
                        : 'bg-white border-[#EDE2D3] text-[#7C6E66] hover:bg-[#FFFBF5]'
                    }`}
                  >
                    {c.label}
                  </button>
                );
              })}
            </div>
          ) : (
            <div className="flex flex-wrap items-center gap-1.5 min-w-0">
              {MEASURE_STAGES.map((s) => {
                const active = mwStage === s.value;
                return (
                  <button
                    key={s.value}
                    type="button"
                    onClick={() => setMwStage(s.value)}
                    className={`px-3 py-1.5 rounded-full border text-xs font-extrabold transition cursor-pointer whitespace-nowrap ${
                      active
                        ? 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7D223D] shadow-2xs'
                        : 'bg-white border-[#EDE2D3] text-[#5C4E46] hover:bg-[#FFEBF0]'
                    }`}
                  >
                    {s.label}
                  </button>
                );
              })}
            </div>
          )}

          <div className="relative w-72 shrink-0">
            <Search className="w-4 h-4 text-[#8C7B70] absolute left-3 top-1/2 -translate-y-1/2" />
            <input
              type="text"
              value={subTab === 'dictionary' ? query : mwQuery}
              onChange={(e) =>
                subTab === 'dictionary'
                  ? setQuery(e.target.value)
                  : setMwQuery(e.target.value)
              }
              placeholder={
                subTab === 'dictionary'
                  ? 'Tìm chữ Hán, Pinyin, nghĩa Việt...'
                  : 'Tìm lượng từ, pinyin, cách dùng...'
              }
              className="w-full h-9 pl-9 pr-3 rounded-full bg-white border border-[#EDE2D3] text-xs font-semibold text-[#3E322C] outline-none focus:border-[#EED874]"
            />
          </div>
        </div>
      )}

      {subTab === 'confusable' ? (
        <ConfusablePairsView />
      ) : subTab === 'measure_lookup' ? (
        <MeasureWordsPage
          embedded
          externalStage={mwStage}
          externalQuery={mwQuery}
        />
      ) : (
        <div className="flex-1 min-h-0 flex flex-col justify-between bg-white rounded-2xl border border-[#EDE2D3] overflow-hidden shadow-2xs">
          <div className="flex-1 min-h-0 overflow-hidden">
            <table className="w-full table-fixed text-left border-collapse">
              <thead>
                <tr className="bg-[#FBF4E9] border-b border-[#EDE2D3] text-xs font-extrabold uppercase text-[#7C6E66]">
                  <th className="py-2.5 px-3 w-[22%]">Chữ Hán</th>
                  <th className="py-2.5 px-3 w-[26%]">Pinyin</th>
                  <th className="py-2.5 px-3 w-[40%]">Nghĩa tiếng Việt</th>
                  <th className="py-2.5 px-3 w-[12%] text-right">Cấp</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[#F2E9DD] text-sm">
                {loading ? (
                  <tr>
                    <td colSpan={4} className="py-8 text-center text-xs text-[#7C6E66] font-semibold">
                      Đang tìm kiếm trong kho từ...
                    </td>
                  </tr>
                ) : results.length === 0 ? (
                  <tr>
                    <td colSpan={4} className="py-8 text-center text-xs text-[#7C6E66] font-semibold">
                      Không tìm thấy từ nào khớp với "{query}".
                    </td>
                  </tr>
                ) : (
                  results.map((w) => (
                    <tr key={w.id} className="hover:bg-[#FFFBF5] transition">
                      <td className="py-2 px-3 align-middle">
                        <div className="flex flex-wrap items-center gap-1.5">
                          <div className="flex flex-wrap items-center font-hanzi text-lg font-bold text-[#3E322C]">
                            {Array.from(w.hanzi).map((ch, idx) => (
                              <button
                                key={`${ch}-${idx}`}
                                type="button"
                                onClick={() => onSelectCharacter(ch, w.id)}
                                title="Bấm để xem họ hàng chữ này"
                                className="px-0.5 rounded-lg border border-transparent hover:bg-[#FFD6E0]/70 hover:border-[#F6ADC0] transition cursor-pointer"
                              >
                                {ch}
                              </button>
                            ))}
                          </div>
                          <button
                            onClick={() => void playWordAudio(w)}
                            className="p-1 rounded-full hover:bg-[#FFF3E3] text-[#8C5828] cursor-pointer shrink-0"
                            title="Nghe phát âm"
                          >
                            <Volume2 className="w-3.5 h-3.5" />
                          </button>
                        </div>
                      </td>
                      <td className="py-2 px-3 align-middle break-words">
                        <TonePinyin pinyin={w.pinyin} />
                      </td>
                      <td className="py-2 px-3 align-middle font-semibold text-[#3E322C] break-words">
                        {w.meaning_vi}
                      </td>
                      <td className="py-2 px-3 align-middle text-right">
                        <span className="inline-block px-2 py-0.5 rounded-full bg-[#FFF3B0] text-[11px] font-extrabold text-[#7A5600] whitespace-nowrap">
                          HSK {w.hsk_level}
                        </span>
                      </td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>

          <div className="shrink-0 h-11 px-4 border-t border-[#F2E9DD] flex items-center justify-between text-xs font-bold text-[#7C6E66]">
            <div className="flex items-center gap-3">
              <span className="text-[11px] font-extrabold text-[#5C4E46] tabular-nums">
                {query.trim() || levelFilter !== 'all' || category !== 'all'
                  ? `Tìm thấy: ${results.length} từ`
                  : counts
                  ? `${counts.words_count.toLocaleString('vi-VN')} từ`
                  : ''}
              </span>
              <button
                type="button"
                disabled={page === 0 || Boolean(query.trim())}
                onClick={() => setPage((p) => Math.max(0, p - 1))}
                className="px-3.5 py-1 rounded-full bg-white border border-[#EDE2D3] hover:bg-[#FFF3E3] disabled:opacity-40 cursor-pointer"
              >
                ← Trước
              </button>
            </div>

            <span className="tabular-nums">
              Trang {page + 1} • Tối đa {pageSize} từ/trang
            </span>

            <button
              type="button"
              disabled={results.length < pageSize || Boolean(query.trim())}
              onClick={() => setPage((p) => p + 1)}
              className="px-3.5 py-1 rounded-full bg-white border border-[#EDE2D3] hover:bg-[#FFF3E3] disabled:opacity-40 cursor-pointer"
            >
              Sau →
            </button>
          </div>
        </div>
      )}
    </div>
  );
};
