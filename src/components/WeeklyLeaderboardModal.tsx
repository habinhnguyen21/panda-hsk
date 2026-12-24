import React, { useCallback, useEffect, useState } from 'react';
import {
  AlertTriangle,
  Check,
  Copy,
  Crown,
  Plus,
  Trash2,
  Trophy,
  X,
} from 'lucide-react';
import {
  deleteLeaderboardMember,
  exportMyWeeklyCode,
  getWeeklyLeaderboard,
  importFriendWeeklyCode,
} from '../api/tauri';
import type { WeeklyLeaderboardResponse } from '../types';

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
  const [selectedWeek, setSelectedWeek] = useState<'last' | 'current'>('last');
  const [data, setData] = useState<WeeklyLeaderboardResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [friendCode, setFriendCode] = useState('');
  const [importMsg, setImportMsg] = useState<{
    type: 'ok' | 'err';
    text: string;
  } | null>(null);
  const [copied, setCopied] = useState(false);

  const loadData = useCallback(async () => {
    setLoading(true);
    try {
      const keyToFetch =
        selectedWeek === 'current' && data?.current_week_key
          ? data.current_week_key
          : selectedWeek === 'last'
          ? initialWeekKey
          : undefined;
      const res = await getWeeklyLeaderboard(keyToFetch);
      setData(res);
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

  const handleCopyCode = async () => {
    try {
      const code = await exportMyWeeklyCode(data?.week_key);
      await navigator.clipboard.writeText(code);
      setCopied(true);
      setTimeout(() => setCopied(false), 2500);
    } catch (err) {
      setImportMsg({
        type: 'err',
        text: `Không thể copy mã: ${String(err)}`,
      });
    }
  };

  const handleImportFriend = async () => {
    const trimmed = friendCode.trim();
    if (!trimmed) return;
    setImportMsg(null);
    try {
      const added = await importFriendWeeklyCode(trimmed);
      setFriendCode('');
      setImportMsg({
        type: 'ok',
        text: `Đã cập nhật điểm tuần ${added.week_key} của ${added.member_name}!`,
      });
      await loadData();
    } catch (err) {
      setImportMsg({
        type: 'err',
        text: String(err),
      });
    }
  };

  const handleDeleteMember = async (id: number) => {
    try {
      await deleteLeaderboardMember(id);
      await loadData();
    } catch (err) {
      console.error('Failed to delete member:', err);
    }
  };

  const entries = data?.entries ?? [];
  const topEntry = entries.length > 0 ? entries[0] : null;
  const bottomEntry = entries.length >= 2 ? entries[entries.length - 1] : null;
  const selfEntry = entries.find((e) => e.is_self) ?? null;

  return (
    <div className="fixed inset-0 z-[110] flex items-center justify-center p-4 bg-[#2C2018]/45 backdrop-blur-xs">
      <div className="relative max-w-lg w-full rounded-3xl bg-[#FFFDF9] border-2 border-[#EDE2D3] shadow-2xl overflow-hidden flex flex-col max-h-[90vh]">
        {/* Header */}
        <div className="px-5 py-4 bg-gradient-to-r from-[#FFF3B0]/70 via-[#FFF8EE] to-[#FFD6E0]/50 border-b border-[#EDE2D3] flex items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <div className="w-9 h-9 rounded-2xl bg-[#FFF3B0] border border-[#EED874] flex items-center justify-center">
              <Trophy className="w-5 h-5 text-[#9A6B00]" />
            </div>
            <div>
              <h2 className="text-base font-extrabold text-[#3E322C]">
                Bảng thi đua tuần {data?.week_key ? `(${data.week_key})` : 'qua'}
              </h2>
              <p className="text-[11px] font-bold text-[#7C6E66]">
                100% offline • Dán mã điểm bạn bè để so tài
              </p>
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
          {loading && !data ? (
            <div className="py-8 text-center text-xs font-bold text-[#7C6E66]">
              Đang tổng hợp điểm tuần...
            </div>
          ) : (
            <>
              {/* 2 Funny Titles or Solo Self-Comparison */}
              {entries.length >= 2 && topEntry && bottomEntry ? (
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
                  <div className="rounded-2xl bg-[#FFF3B0]/70 border border-[#EED874] p-3 space-y-1">
                    <div className="flex items-center gap-1.5 text-[11px] font-extrabold text-[#8A6200] uppercase">
                      <Crown className="w-4 h-4 text-[#D97706]" />
                      Quán quân Chăm chỉ nhất
                    </div>
                    <div className="text-xs font-bold text-[#3E322C]">
                      Tuần này không ai đọ nổi với{' '}
                      <span className="font-extrabold text-[#9A3412]">
                        {topEntry.member_name}
                      </span>
                      !
                    </div>
                  </div>

                  <div className="rounded-2xl bg-[#FFD6E0]/60 border border-[#F6ADC0] p-3 space-y-1">
                    <div className="flex items-center gap-1.5 text-[11px] font-extrabold text-[#9D174D] uppercase">
                      <AlertTriangle className="w-4 h-4 text-[#E11D48]" />
                      Cảnh báo Lười nhất tuần
                    </div>
                    <div className="text-xs font-bold text-[#3E322C]">
                      Tuần này{' '}
                      <span className="font-extrabold text-[#9D174D]">
                        {bottomEntry.member_name}
                      </span>{' '}
                      học hơi rén nha — vào học gỡ danh dự đi!
                    </div>
                  </div>
                </div>
              ) : selfEntry ? (
                <div className="rounded-2xl bg-[#FFF3B0]/55 border border-[#EED874] p-3 flex items-center justify-between gap-3">
                  <div className="flex items-center gap-2.5 min-w-0">
                    <Crown className="w-5 h-5 text-[#D97706] shrink-0" />
                    <div className="min-w-0">
                      <div className="text-xs font-extrabold text-[#3E322C]">
                        Phong độ của {selfEntry.member_name}: {selfEntry.score} điểm
                      </div>
                      <div className="text-[11px] font-semibold text-[#7C6E66]">
                        So với tuần trước ({data?.prev_self_score ?? 0} điểm):{' '}
                        {selfEntry.score >= (data?.prev_self_score ?? 0)
                          ? `+${selfEntry.score - (data?.prev_self_score ?? 0)} điểm — Giữ vững phong độ nhé!`
                          : `${selfEntry.score - (data?.prev_self_score ?? 0)} điểm — Tuần mới bứt phá lại nào!`}
                      </div>
                    </div>
                  </div>
                </div>
              ) : null}

              {/* Leaderboard Table */}
              <div className="rounded-2xl border border-[#EDE2D3] bg-white overflow-hidden">
                <table className="w-full table-fixed text-left border-collapse">
                  <thead>
                    <tr className="bg-[#FBF4E9] border-b border-[#EDE2D3] text-[11px] font-extrabold uppercase text-[#7C6E66]">
                      <th className="py-2 px-3 w-[14%]">Hạng</th>
                      <th className="py-2 px-3 w-[34%]">Tên</th>
                      <th className="py-2 px-2 w-[16%] text-center">Bài</th>
                      <th className="py-2 px-2 w-[16%] text-center">Từ ôn</th>
                      <th className="py-2 px-3 w-[20%] text-right">Điểm</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[#F2E9DD] text-xs font-bold">
                    {entries.map((entry, idx) => (
                      <tr
                        key={entry.id}
                        className={
                          entry.is_self
                            ? 'bg-[#D8F3DC]/35 text-[#1B4332]'
                            : 'text-[#3E322C] hover:bg-[#FFFBF5]'
                        }
                      >
                        <td className="py-2 px-3">
                          <span
                            className={`inline-flex items-center justify-center w-6 h-6 rounded-full text-[11px] font-extrabold ${
                              idx === 0
                                ? 'bg-[#FFF3B0] text-[#8A6200] border border-[#EED874]'
                                : 'bg-[#FBF4E9] text-[#7C6E66]'
                            }`}
                          >
                            #{idx + 1}
                          </span>
                        </td>
                        <td className="py-2 px-3 truncate">
                          <div className="flex items-center gap-1.5 min-w-0">
                            <span className="truncate font-extrabold">
                              {entry.member_name}
                            </span>
                            {entry.is_self && (
                              <span className="px-1.5 py-0.2 rounded-full bg-[#D8F3DC] border border-[#A7DFB2] text-[10px] text-[#1B4332] shrink-0">
                                Bạn
                              </span>
                            )}
                          </div>
                        </td>
                        <td className="py-2 px-2 text-center">
                          {entry.lessons_completed}
                        </td>
                        <td className="py-2 px-2 text-center">
                          {entry.words_reviewed}
                        </td>
                        <td className="py-2 px-3 text-right">
                          <div className="inline-flex items-center gap-1.5">
                            <span className="font-extrabold">{entry.score}</span>
                            {!entry.is_self && (
                              <button
                                type="button"
                                onClick={() => void handleDeleteMember(entry.id)}
                                className="p-1 rounded-full hover:bg-[#FFD6E0] text-[#9D174D] cursor-pointer"
                                title="Xóa thành viên này"
                              >
                                <Trash2 className="w-3 h-3" />
                              </button>
                            )}
                          </div>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>

              {/* Import Friend Code */}
              <div className="rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3] p-3 space-y-2">
                <div className="text-[11px] font-extrabold text-[#5C4E46]">
                  Nhập mã điểm tuần từ bạn bè (Zalo / Messenger):
                </div>
                <div className="flex items-center gap-2">
                  <input
                    type="text"
                    value={friendCode}
                    onChange={(e) => setFriendCode(e.target.value)}
                    placeholder="Dán mã điểm tuần của bạn bè..."
                    className="flex-1 min-w-0 px-3 py-1.5 rounded-full bg-white border border-[#EDE2D3] text-xs font-semibold text-[#3E322C] outline-none focus:border-[#A7DFB2]"
                  />
                  <button
                    type="button"
                    onClick={() => void handleImportFriend()}
                    className="inline-flex items-center gap-1 px-3.5 py-1.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-xs font-extrabold text-[#1B4332] shrink-0 cursor-pointer"
                  >
                    <Plus className="w-3.5 h-3.5" />
                    Thêm
                  </button>
                </div>
                {importMsg && (
                  <div
                    className={`text-[11px] font-bold ${
                      importMsg.type === 'ok'
                        ? 'text-[#1B4332]'
                        : 'text-[#C1121F]'
                    }`}
                  >
                    {importMsg.text}
                  </div>
                )}
              </div>
            </>
          )}
        </div>

        {/* Footer */}
        <div className="px-5 py-3.5 bg-[#FBF4E9]/60 border-t border-[#EDE2D3] flex flex-wrap items-center justify-between gap-2">
          <button
            type="button"
            onClick={() => void handleCopyCode()}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-white hover:bg-[#FFF3E3] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer"
          >
            {copied ? (
              <>
                <Check className="w-3.5 h-3.5 text-[#2E9E5B]" />
                Đã copy mã!
              </>
            ) : (
              <>
                <Copy className="w-3.5 h-3.5" />
                Copy mã điểm của tôi
              </>
            )}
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
