import React, { useCallback, useEffect, useState } from 'react';
import {
  AlertTriangle,
  Crown,
  HelpCircle,
  RefreshCw,
  Settings2,
  Trophy,
  X,
} from 'lucide-react';
import { setLeaderboardCloudConfig } from '../api/tauri';
import type { WeeklyLeaderboardResponse } from '../types';
import { syncAndFetchCloudLeaderboard } from '../utils/leaderboardCloud';

interface WeeklyLeaderboardModalProps {
  initialWeekKey?: string;
  onClose: () => void;
  onStartLearning?: () => void;
}

export const WeeklyLeaderboardModal: React.FC<WeeklyLeaderboardModalProps> = ({
  initialWeekKey,
  onClose,
  onStartLearning,
}) => {
  const [selectedWeek, setSelectedWeek] = useState<'last' | 'current'>(
    initialWeekKey ? 'last' : 'current'
  );
  const [data, setData] = useState<WeeklyLeaderboardResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [, setIsCloud] = useState(false);
  const [cloudUrl, setCloudUrl] = useState('');
  const [groupCode, setGroupCode] = useState('global');
  const [showCloudConfig, setShowCloudConfig] = useState(false);
  const [showRulesTip, setShowRulesTip] = useState(false);
  const [savingCloud, setSavingCloud] = useState(false);

  const loadData = useCallback(async () => {
    setLoading(true);
    try {
      const keyToFetch =
        selectedWeek === 'current'
          ? 'current'
          : initialWeekKey;
      const res = await syncAndFetchCloudLeaderboard(keyToFetch);
      setData(res.response);
      setIsCloud(res.isCloud);
      setCloudUrl(res.apiUrl);
      setGroupCode(res.groupCode || 'global');
    } catch (err) {
      console.error('Failed to load weekly leaderboard:', err);
    } finally {
      setLoading(false);
    }
  }, [selectedWeek, initialWeekKey, data?.current_week_key]);

  useEffect(() => {
    void loadData();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selectedWeek, initialWeekKey]);

  const handleSaveCloudConfig = async () => {
    setSavingCloud(true);
    try {
      await setLeaderboardCloudConfig(cloudUrl, groupCode);
      setShowCloudConfig(false);
      await loadData();
    } catch (err) {
      console.error('Failed to save cloud config:', err);
    } finally {
      setSavingCloud(false);
    }
  };

  const sorted = [...(data?.entries ?? [])].sort(
    (a, b) => b.score - a.score || b.words_reviewed - a.words_reviewed
  );
  const top3 = sorted.slice(0, 3);
  const remaining = sorted.slice(3);
  const bottom3 = remaining.slice(-3).reverse();
  const selfIndex = sorted.findIndex((e) => e.is_self);
  const selfEntry = selfIndex >= 0 ? sorted[selfIndex] : null;
  const selfInTopOrBottom = selfEntry
    ? top3.some((e) => e.id === selfEntry.id) ||
      bottom3.some((e) => e.id === selfEntry.id)
    : false;

  return (
    <div className="fixed inset-0 z-[110] flex items-center justify-center p-4 bg-[#2C2018]/45 backdrop-blur-xs">
      <div className="relative max-w-2xl w-full rounded-3xl bg-[#FFFDF9] border-2 border-[#EDE2D3] shadow-2xl overflow-hidden flex flex-col max-h-[90vh]">
        {/* Header */}
        <div className="px-5 py-4 bg-gradient-to-r from-[#FFF3B0]/70 via-[#FFF8EE] to-[#FFD6E0]/50 border-b border-[#EDE2D3] flex items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <div className="w-9 h-9 rounded-2xl bg-[#FFF3B0] border border-[#EED874] flex items-center justify-center shrink-0">
              <Trophy className="w-5 h-5 text-[#9A6B00]" />
            </div>
            <div className="flex items-center gap-2 flex-wrap">
              <h2 className="text-base font-extrabold text-[#3E322C] leading-none">
                Bảng vàng thi đua
              </h2>
              <button
                type="button"
                onClick={() => setShowRulesTip((v) => !v)}
                className="p-1 rounded-full bg-white/80 border border-[#EDE2D3] hover:bg-[#FFF3B0] text-[#7A5600] cursor-pointer"
                title="Xem cách tính điểm chống lạm phát"
                aria-label="Cách tính điểm"
              >
                <HelpCircle className="w-3.5 h-3.5" />
              </button>
              {import.meta.env.DEV && (
                <button
                  type="button"
                  onClick={() => setShowCloudConfig((v) => !v)}
                  className="inline-flex items-center gap-0.5 text-[10px] font-extrabold text-[#1E5699] hover:underline cursor-pointer"
                >
                  <Settings2 className="w-3 h-3" />
                  Cấu hình Cloud
                </button>
              )}
            </div>
          </div>

          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => setSelectedWeek('last')}
              className={`px-2.5 py-1 rounded-full text-[11px] font-extrabold border cursor-pointer ${
                selectedWeek === 'last'
                  ? 'bg-[#FFF3B0] border-[#EED874] text-[#7A5600]'
                  : 'bg-white border-[#EDE2D3] text-[#7C6E66]'
              }`}
            >
              Tuần qua
            </button>
            <button
              type="button"
              onClick={() => setSelectedWeek('current')}
              className={`px-2.5 py-1 rounded-full text-[11px] font-extrabold border cursor-pointer ${
                selectedWeek === 'current'
                  ? 'bg-[#D8F3DC] border-[#A7DFB2] text-[#1B4332]'
                  : 'bg-white border-[#EDE2D3] text-[#7C6E66]'
              }`}
            >
              Tuần này
            </button>
            <button
              type="button"
              onClick={onClose}
              className="p-1.5 rounded-full hover:bg-white/80 text-[#7C6E66] cursor-pointer"
              aria-label="Đóng"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Body */}
        <div className="p-5 space-y-3.5 overflow-y-auto">
          {showRulesTip && (
            <div className="rounded-2xl bg-[#FFF9E6] border border-[#EED874] p-3.5 text-[11px] text-[#5C4E46] space-y-1.5 leading-relaxed">
              <div className="flex items-center justify-between gap-2">
                <span className="font-extrabold text-[#7A5600]">
                  Quy tắc tính điểm tuần (Reset mỗi Thứ Hai)
                </span>
                <button
                  type="button"
                  onClick={() => setShowRulesTip(false)}
                  className="text-[#8C7B70] hover:text-[#3E322C] font-extrabold cursor-pointer"
                >
                  Đóng
                </button>
              </div>
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-x-4 gap-y-1 font-semibold">
                <div>• Bài học mới: <strong>+50đ</strong> (tối đa 4 bài/ngày)</div>
                <div>• Ôn từ SRS: <strong>+2đ/từ</strong> (tối đa 50 từ/ngày)</div>
                <div>• Mini-game: <strong>+15đ/lượt</strong> (tối đa 2 lượt/ngày)</div>
                <div>• Luyện dịch: <strong>+5đ/câu</strong> (tối đa 10 câu/ngày)</div>
                <div>• Điểm danh: <strong>+20đ/ngày</strong> · Đủ 7/7 ngày: <strong>+100đ</strong></div>
                <div>• Thi lên bậc: <strong>+100/+150/+250đ</strong> (lần đầu), phá kỷ lục <strong>+20đ</strong></div>
              </div>
              <div className="text-[10px] font-bold text-[#7A5600]">
                Hệ số trình độ: HSK 1–2 (×1.0) · HSK 3–4 (×1.1) · HSK 5–6 (×1.2) · HSK 7–9 (×1.3). Nộp &lt; 60s hoặc bỏ trống &gt; 20% = 0đ.
              </div>
            </div>
          )}

          {showCloudConfig && (
            <div className="rounded-2xl bg-[#EAF4FF]/70 border border-[#9CCBFF] p-3 space-y-2 text-xs">
              <div className="font-extrabold text-[#1D4E78]">
                Kết nối Cloudflare Workers + D1 (Miễn phí, không cần đăng nhập)
              </div>
              <div className="grid grid-cols-1 sm:grid-cols-3 gap-2">
                <input
                  type="text"
                  value={cloudUrl}
                  onChange={(e) => setCloudUrl(e.target.value)}
                  placeholder="https://panda-hsk-leaderboard....workers.dev"
                  className="sm:col-span-2 px-3 py-1.5 rounded-xl bg-white border border-[#9CCBFF] text-xs font-semibold text-[#3E322C] outline-none"
                />
                <input
                  type="text"
                  value={groupCode}
                  onChange={(e) => setGroupCode(e.target.value)}
                  placeholder="Mã nhóm (global)"
                  className="px-3 py-1.5 rounded-xl bg-white border border-[#9CCBFF] text-xs font-semibold text-[#3E322C] outline-none"
                />
              </div>
              <div className="flex justify-end gap-2">
                <button
                  type="button"
                  onClick={() => setShowCloudConfig(false)}
                  className="px-3 py-1 rounded-full bg-white border border-[#EDE2D3] text-[11px] font-bold text-[#7C6E66] cursor-pointer"
                >
                  Hủy
                </button>
                <button
                  type="button"
                  disabled={savingCloud}
                  onClick={() => void handleSaveCloudConfig()}
                  className="px-3 py-1 rounded-full bg-[#1D4E78] text-white text-[11px] font-extrabold cursor-pointer disabled:opacity-50"
                >
                  {savingCloud ? 'Đang lưu...' : 'Lưu & Đồng bộ'}
                </button>
              </div>
            </div>
          )}

          {loading && !data ? (
            <div className="py-8 text-center text-xs font-bold text-[#7C6E66]">
              Đang tổng hợp điểm tuần...
            </div>
          ) : (
            <>
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 items-stretch">
                {/* Cột trái: Top 3 chăm chỉ nhất */}
                <div className="rounded-2xl bg-gradient-to-b from-[#FFF9DB] to-[#F3FAF0] border border-[#EED874] p-4 flex flex-col gap-3">
                  <div className="flex items-center gap-2 text-xs font-extrabold text-[#8A6200] uppercase">
                    <Crown className="w-4 h-4 text-[#D97706] shrink-0" />
                    <span>Top 3 chăm chỉ nhất</span>
                  </div>

                  {top3.length === 0 ? (
                    <div className="py-6 text-center text-xs font-semibold text-[#7C6E66]">
                      Chưa có dữ liệu tuần này.
                    </div>
                  ) : (
                    <div className="space-y-2">
                      {top3.map((entry, idx) => (
                        <div
                          key={entry.id}
                          className={`rounded-xl border px-3 py-2.5 flex items-center justify-between gap-2 ${
                            entry.is_self
                              ? 'bg-[#D8F3DC]/75 border-[#8AD39B] text-[#1B4332]'
                              : 'bg-white/90 border-[#EDE2D3] text-[#3E322C]'
                          }`}
                        >
                          <div className="flex items-center gap-2.5 min-w-0">
                            <span
                              className={`w-6 h-6 rounded-full flex items-center justify-center text-xs font-extrabold shrink-0 ${
                                idx === 0
                                  ? 'bg-[#F5C451] text-[#5C3D00]'
                                  : idx === 1
                                    ? 'bg-[#E2E8F0] text-[#334155]'
                                    : 'bg-[#F4C29F] text-[#5C2D0C]'
                              }`}
                            >
                              {idx + 1}
                            </span>
                            <div className="min-w-0">
                              <div className="flex items-center gap-1.5 min-w-0">
                                <span className="text-xs font-extrabold truncate">
                                  {entry.member_name}
                                </span>
                                <span className="px-1.5 py-0.2 rounded-full bg-[#FFF3B0] border border-[#EED874] text-[9px] font-extrabold text-[#7A5600] shrink-0">
                                  HSK {entry.hsk_level || '1'}
                                </span>
                                {entry.is_self && (
                                  <span className="px-1.5 py-0.2 rounded-full bg-[#1B4332] text-white text-[9px] font-extrabold shrink-0">
                                    Bạn
                                  </span>
                                )}
                              </div>
                              <div className="text-[10px] font-semibold text-[#7C6E66]">
                                {entry.lessons_completed} bài xong
                              </div>
                            </div>
                          </div>
                          <span className="text-xs font-extrabold text-[#9A6B00] shrink-0 tabular-nums">
                            {entry.score} đ
                          </span>
                        </div>
                      ))}
                    </div>
                  )}
                </div>

                {/* Cột phải: Top 3 cần cố gắng */}
                <div className="rounded-2xl bg-gradient-to-b from-[#FFF1F5] to-[#FFF8FA] border border-[#F6ADC0] p-4 flex flex-col gap-3">
                  <div className="flex items-center gap-2 text-xs font-extrabold text-[#9D174D] uppercase">
                    <AlertTriangle className="w-4 h-4 text-[#E11D48] shrink-0" />
                    <span>Top 3 cần cố gắng</span>
                  </div>

                  {bottom3.length === 0 ? (
                    <div className="flex-1 flex items-center justify-center py-6 text-center text-xs font-semibold text-[#9D174D]/80 px-2">
                      Chưa đủ thành viên để xếp Top 3 cần cố gắng
                    </div>
                  ) : (
                    <div className="space-y-2">
                      {bottom3.map((entry) => {
                        const rank = sorted.findIndex((e) => e.id === entry.id) + 1;
                        return (
                          <div
                            key={entry.id}
                            className={`rounded-xl border px-3 py-2.5 flex items-center justify-between gap-2 ${
                              entry.is_self
                                ? 'bg-[#FFE4EC] border-[#E11D48]/50 text-[#881337]'
                                : 'bg-white/90 border-[#F8C4D4] text-[#3E322C]'
                            }`}
                          >
                            <div className="flex items-center gap-2.5 min-w-0">
                              <span className="w-6 h-6 rounded-full bg-[#FFE4EC] border border-[#F6ADC0] flex items-center justify-center text-[11px] font-extrabold text-[#9D174D] shrink-0 tabular-nums">
                                #{rank}
                              </span>
                              <div className="min-w-0">
                                <div className="flex items-center gap-1.5 min-w-0">
                                  <span className="text-xs font-extrabold truncate">
                                    {entry.member_name}
                                  </span>
                                  <span className="px-1.5 py-0.2 rounded-full bg-white border border-[#F6ADC0] text-[9px] font-extrabold text-[#9D174D] shrink-0">
                                    HSK {entry.hsk_level || '1'}
                                  </span>
                                  {entry.is_self && (
                                    <span className="px-1.5 py-0.2 rounded-full bg-[#9D174D] text-white text-[9px] font-extrabold shrink-0">
                                      Bạn
                                    </span>
                                  )}
                                </div>
                                <div className="text-[10px] font-semibold text-[#9D174D]/80 truncate">
                                  Vào học thêm bài gỡ danh dự nhé!
                                </div>
                              </div>
                            </div>
                            <span className="text-xs font-extrabold text-[#9D174D] shrink-0 tabular-nums">
                              {entry.score} đ
                            </span>
                          </div>
                        );
                      })}
                    </div>
                  )}
                </div>
              </div>

              {selfEntry && !selfInTopOrBottom && (
                <div className="rounded-xl bg-[#EAF7EC] border border-[#A7DFB2] px-3.5 py-2 text-center text-xs font-extrabold text-[#1B4332] tabular-nums">
                  Hạng của bạn: #{selfIndex + 1} · {selfEntry.member_name} • HSK{' '}
                  {selfEntry.hsk_level || '1'} · {selfEntry.score} điểm
                </div>
              )}
            </>
          )}
        </div>

        {/* Footer */}
        <div className="px-5 py-3.5 bg-[#FBF4E9]/60 border-t border-[#EDE2D3] flex flex-wrap items-center justify-between gap-2">
          <button
            type="button"
            disabled={loading}
            onClick={() => void loadData()}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-white hover:bg-[#FFF3E3] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer disabled:opacity-50"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${loading ? 'animate-spin' : ''}`} />
            {loading ? 'Đang cập nhật...' : 'Làm mới'}
          </button>

          <button
            type="button"
            onClick={() => {
              onClose();
              onStartLearning?.();
            }}
            className="px-5 py-2 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-xs font-extrabold text-[#1B4332] cursor-pointer"
          >
            Đóng & Vào học →
          </button>
        </div>
      </div>
    </div>
  );
};
