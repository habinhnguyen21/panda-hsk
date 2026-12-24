import React, { useEffect, useState } from 'react';
import { Search, Volume2 } from 'lucide-react';
import { getMeasureWords } from '../api/tauri';
import { TonePinyin } from '../components/TonePinyin';
import type { MeasureWord } from '../types';
import { speakZh } from '../utils/tts';

interface MeasureWordsPageProps {
  embedded?: boolean;
  externalStage?: string;
  externalQuery?: string;
}

const STAGES = [
  { value: 'all', label: 'Tất cả' },
  { value: 'Sơ cấp', label: 'Sơ cấp' },
  { value: 'Trung cấp', label: 'Trung cấp' },
  { value: 'Cao cấp', label: 'Cao cấp' },
];

const STAGE_STYLE: Record<string, string> = {
  'Sơ cấp': 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]',
  'Trung cấp': 'bg-[#FFF3B0] border-[#EED874] text-[#7A5600]',
  'Cao cấp': 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7D223D]',
};

export const MeasureWordsPage: React.FC<MeasureWordsPageProps> = ({
  embedded = false,
  externalStage,
  externalQuery,
}) => {
  const [internalStage, setInternalStage] = useState<string>('all');
  const [internalQuery, setInternalQuery] = useState<string>('');
  const stage = externalStage !== undefined ? externalStage : internalStage;
  const query = externalQuery !== undefined ? externalQuery : internalQuery;
  const [items, setItems] = useState<MeasureWord[]>([]);
  const [loading, setLoading] = useState<boolean>(true);
  const [page, setPage] = useState(0);
  const pageSize = 6;

  useEffect(() => {
    setPage(0);
  }, [stage, query]);

  useEffect(() => {
    const totalPages = Math.max(1, Math.ceil(items.length / pageSize));
    const onKeyDown = (e: KeyboardEvent) => {
      if (document.activeElement?.tagName === 'INPUT') return;
      if (e.key === 'ArrowLeft') {
        setPage((p) => Math.max(0, p - 1));
      } else if (e.key === 'ArrowRight') {
        setPage((p) => Math.min(totalPages - 1, p + 1));
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [items.length]);

  useEffect(() => {
    let active = true;
    setLoading(true);
    getMeasureWords(stage, query)
      .then((res) => {
        if (active) setItems(res);
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [stage, query]);

  const totalPages = Math.max(1, Math.ceil(items.length / pageSize));
  const pagedItems = items.slice(page * pageSize, (page + 1) * pageSize);

  return (
    <div className="flex-1 min-h-0 flex flex-col min-w-0">
      {!embedded && (
        <>
          <div className="mb-3 shrink-0">
            <h1 className="text-2xl font-extrabold text-[#3E322C]">
              Lượng từ tiếng Trung (量词)
            </h1>
            <p className="text-sm text-[#7C6E66] font-semibold mt-0.5">
              149 lượng từ cốt lõi phân theo Sơ cấp, Trung cấp và Cao cấp
            </p>
          </div>

          <div className="shrink-0 mb-3 min-h-[40px] flex items-center justify-between gap-3">
            <div className="flex flex-wrap gap-1.5">
              {STAGES.map((s) => {
                const active = stage === s.value;
                return (
                  <button
                    key={s.value}
                    type="button"
                    onClick={() => setInternalStage(s.value)}
                    className={`px-3 py-1 rounded-full border text-xs font-extrabold transition cursor-pointer ${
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

            <div className="relative w-72 shrink-0">
              <Search className="w-3.5 h-3.5 text-[#8C7B70] absolute left-3 top-1/2 -translate-y-1/2" />
              <input
                type="text"
                value={query}
                onChange={(e) => setInternalQuery(e.target.value)}
                placeholder="Tìm lượng từ, pinyin..."
                className="w-full h-9 pl-8 pr-3 rounded-full bg-white border border-[#EDE2D3] text-xs font-semibold text-[#3E322C] outline-none focus:border-[#F6ADC0]"
              />
            </div>
          </div>
        </>
      )}

      {/* Single-column Table matching DictionaryPage (6 rows/page) */}
      <div className="flex-1 min-h-0 flex flex-col justify-between bg-white rounded-2xl border border-[#EDE2D3] overflow-hidden shadow-2xs">
        <div className="flex-1 min-h-0 overflow-hidden">
          <table className="w-full table-fixed text-left border-collapse">
            <thead>
              <tr className="bg-[#FBF4E9] border-b border-[#EDE2D3] text-xs font-extrabold uppercase text-[#7C6E66]">
                <th className="py-2.5 px-3 w-[12%]">Lượng từ</th>
                <th className="py-2.5 px-3 w-[14%]">Pinyin</th>
                <th className="py-2.5 px-3 w-[12%]">Bậc</th>
                <th className="py-2.5 px-3 w-[32%]">Cách dùng</th>
                <th className="py-2.5 px-3 w-[30%]">Ví dụ</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[#F2E9DD] text-sm">
              {loading ? (
                <tr>
                  <td colSpan={5} className="py-8 text-center text-xs text-[#7C6E66] font-semibold">
                    Đang tải danh sách lượng từ...
                  </td>
                </tr>
              ) : pagedItems.length === 0 ? (
                <tr>
                  <td colSpan={5} className="py-8 text-center text-xs text-[#7C6E66] font-semibold">
                    Không tìm thấy lượng từ phù hợp.
                  </td>
                </tr>
              ) : (
                pagedItems.map((mw) => (
                  <tr key={mw.id} className="hover:bg-[#FFFBF5] transition">
                    <td className="px-3 py-2 align-middle">
                      <span className="font-hanzi text-lg font-bold text-[#3E322C]">
                        {mw.mw}
                      </span>
                    </td>
                    <td className="px-3 py-2 align-middle break-words">
                      <TonePinyin pinyin={mw.pinyin} className="text-xs sm:text-sm font-bold" />
                    </td>
                    <td className="px-3 py-2 align-middle">
                      <span
                        className={`inline-block px-2 py-0.5 rounded-full border text-[11px] font-extrabold whitespace-nowrap ${
                          STAGE_STYLE[mw.stage] || 'bg-white border-[#EDE2D3]'
                        }`}
                      >
                        {mw.stage}
                      </span>
                    </td>
                    <td className="px-3 py-2 align-middle text-xs sm:text-sm font-semibold text-[#5C4E46] break-words">
                      <div title={mw.usage_note} className="line-clamp-2">
                        {mw.usage_note}
                      </div>
                    </td>
                    <td className="px-3 py-2 align-middle">
                      <div className="flex items-center justify-between gap-2 min-w-0">
                        <div
                          title={`${mw.example_zh} — ${mw.example_vi}`}
                          className="min-w-0 flex-1 text-xs leading-snug line-clamp-2"
                        >
                          <span className="font-hanzi font-bold text-[#3E322C] mr-1.5">
                            {mw.example_zh}
                          </span>
                          <span className="text-[#7C6E66]">{mw.example_vi}</span>
                        </div>
                        <button
                          type="button"
                          onClick={() => speakZh(mw.example_zh || mw.mw)}
                          className="p-1 rounded-full bg-[#FFF3E3] hover:bg-[#FFE8CC] border border-[#F3C998] cursor-pointer shrink-0"
                          title="Nghe phát âm"
                        >
                          <Volume2 className="w-3.5 h-3.5 text-[#8C5828]" />
                        </button>
                      </div>
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>

        {/* Fixed Bottom Pagination */}
        <div className="shrink-0 h-11 px-4 border-t border-[#F2E9DD] flex items-center justify-between text-xs font-bold text-[#7C6E66]">
          <div className="flex items-center gap-3">
            <span className="text-[11px] font-extrabold text-[#5C4E46] tabular-nums">
              {query.trim() || stage !== 'all'
                ? `Tìm thấy: ${items.length} lượng từ`
                : `${items.length} lượng từ`}
            </span>
            <button
              type="button"
              disabled={page === 0}
              onClick={() => setPage((p) => Math.max(0, p - 1))}
              className="px-3.5 py-1 rounded-full bg-white border border-[#EDE2D3] hover:bg-[#FFF3E3] disabled:opacity-40 cursor-pointer"
            >
              ← Trước
            </button>
          </div>

          <span className="tabular-nums">
            Trang {page + 1} / {totalPages}
          </span>

          <button
            type="button"
            disabled={page + 1 >= totalPages}
            onClick={() => setPage((p) => Math.min(totalPages - 1, p + 1))}
            className="px-3.5 py-1 rounded-full bg-white border border-[#EDE2D3] hover:bg-[#FFF3E3] disabled:opacity-40 cursor-pointer"
          >
            Sau →
          </button>
        </div>
      </div>
    </div>
  );
};
