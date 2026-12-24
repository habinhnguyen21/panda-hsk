import React, { useEffect, useState } from 'react';
import { open, save } from '@tauri-apps/plugin-dialog';
import { disable as disableAutostart, enable as enableAutostart, isEnabled as isAutostartEnabled } from '@tauri-apps/plugin-autostart';
import { relaunch } from '@tauri-apps/plugin-process';
import { check, type Update } from '@tauri-apps/plugin-updater';
import { Bell, Compass, Download, Edit3, FileText, HardDrive, Heart, RefreshCw, RotateCcw, Sparkles, Trash2, Upload, User, Volume2, X } from 'lucide-react';
import {
  clearAudioCache,
  devAddBambooLeaves,
  devResetBambooLeaves,
  exportUserBackup,
  getAudioCacheInfo,
  getMinimizeToTray,
  getReminderSettings,
  importUserBackup,
  resetOnboardingForRename,
  setMinimizeToTray,
  updateReminderSettings,
} from '../api/tauri';
import type { AudioCacheInfo, PandaProfile, ReminderSettings, UserProfile } from '../types';
import { useAppVersion } from '../utils/useAppVersion';

interface SettingsModalProps {
  isOpen: boolean;
  onClose: () => void;
  devMode: boolean;
  onToggleDevMode: (next: boolean) => void;
  autoPlayAudio?: boolean;
  onToggleAutoPlayAudio?: (next: boolean) => void;
  userProfile?: UserProfile | null;
  onReplayTour?: () => void;
  onReplayVipCard?: () => void;
  onProfileResetForRename?: (next: UserProfile) => void;
  onPandaProfileUpdated?: (next: PandaProfile) => void;
  onPreviewUnlockModal?: (level: '2' | '4' | '7-9') => void;
  onPreviewCheckin?: () => void;
  onPreviewTest3Ready?: () => void;
  onTestReminder?: () => void;
  onBackupRestored?: () => void;
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  isOpen,
  onClose,
  devMode,
  onToggleDevMode,
  autoPlayAudio = false,
  onToggleAutoPlayAudio,
  userProfile = null,
  onReplayTour,
  onReplayVipCard,
  onProfileResetForRename,
  onPandaProfileUpdated,
  onPreviewUnlockModal,
  onPreviewCheckin,
  onPreviewTest3Ready,
  onTestReminder,
  onBackupRestored,
}) => {
  const appVersion = useAppVersion();
  const [updateChecking, setUpdateChecking] = useState(false);
  const [updateInstalling, setUpdateInstalling] = useState(false);
  const [availableUpdate, setAvailableUpdate] = useState<Update | null>(null);
  const [updateStatus, setUpdateStatus] = useState<string | null>(null);

  const handleCheckUpdate = async () => {
    setUpdateChecking(true);
    setUpdateStatus(null);
    try {
      const found = await check();
      if (found) {
        setAvailableUpdate(found);
        setUpdateStatus(`Có bản mới v${found.version}! Sẵn sàng cài đặt (dữ liệu học user.db được giữ nguyên).`);
      } else {
        setAvailableUpdate(null);
        setUpdateStatus(`Bạn đang dùng bản mới nhất (v${appVersion}).`);
      }
    } catch {
      setUpdateStatus('Chưa thể kiểm tra cập nhật (hãy kiểm tra mạng hoặc cấu hình GitHub Releases).');
    } finally {
      setUpdateChecking(false);
    }
  };

  const handleInstallUpdate = async () => {
    if (!availableUpdate) return;
    setUpdateInstalling(true);
    setUpdateStatus('Đang tải và cài đặt bản cập nhật...');
    try {
      await availableUpdate.downloadAndInstall();
      await relaunch();
    } catch (err) {
      setUpdateStatus(`Cập nhật thất bại: ${String(err)}`);
      setUpdateInstalling(false);
    }
  };
  const [info, setInfo] = useState<AudioCacheInfo | null>(null);
  const [reminder, setReminder] = useState<ReminderSettings | null>(null);
  const [minimizeToTray, setMinimizeToTrayState] = useState<boolean>(true);
  const [autostartEnabled, setAutostartEnabled] = useState<boolean>(false);
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [showTerms, setShowTerms] = useState(false);
  const [confirmRename, setConfirmRename] = useState(false);

  const refreshInfo = async () => {
    try {
      const [data, rem, tray] = await Promise.all([
        getAudioCacheInfo(),
        getReminderSettings(),
        getMinimizeToTray(),
      ]);
      setInfo(data);
      setReminder(rem);
      setMinimizeToTrayState(tray);
      try {
        const auto = await isAutostartEnabled();
        setAutostartEnabled(auto);
      } catch {
        setAutostartEnabled(false);
      }
    } catch (err) {
      setMsg(`Không đọc được thông tin cache: ${String(err)}`);
    }
  };

  const handleToggleMinimizeToTray = async (next: boolean) => {
    try {
      const saved = await setMinimizeToTray(next);
      setMinimizeToTrayState(saved);
    } catch (err) {
      setErrorMsg(`Không thể lưu tùy chọn khay hệ thống: ${String(err)}`);
    }
  };

  const handleToggleAutostart = async (next: boolean) => {
    try {
      if (next) {
        await enableAutostart();
      } else {
        await disableAutostart();
      }
      setAutostartEnabled(next);
    } catch (err) {
      setErrorMsg(`Không thể cập nhật tự khởi động cùng Windows: ${String(err)}`);
    }
  };

  const handleSaveReminder = async (
    nextEnabled: boolean,
    nextTime: string,
    nextInterval: number
  ) => {
    try {
      const updated = await updateReminderSettings(nextEnabled, nextTime, nextInterval);
      setReminder(updated);
    } catch (err) {
      setErrorMsg(`Không thể lưu cài đặt nhắc học: ${String(err)}`);
    }
  };

  useEffect(() => {
    if (isOpen) {
      setMsg(null);
      setErrorMsg(null);
      setConfirmRename(false);
      void refreshInfo();
    }
  }, [isOpen]);

  useEffect(() => {
    if (!isOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  const handleConfirmRename = async () => {
    setErrorMsg(null);
    setBusy(true);
    try {
      const updated = await resetOnboardingForRename();
      setConfirmRename(false);
      onClose();
      onProfileResetForRename?.(updated);
    } catch (err) {
      setErrorMsg(`Không thể mở lại màn hình đổi tên: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleDevAddLeaves = async (amount: number) => {
    setErrorMsg(null);
    setBusy(true);
    try {
      const next = await devAddBambooLeaves(amount);
      onPandaProfileUpdated?.(next);
      setMsg(`Đã cộng +${amount} lá tre để test (hiện có ${next.bamboo_leaves} lá tre).`);
    } catch (err) {
      setErrorMsg(`Lỗi cộng lá tre test: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleDevResetLeaves = async () => {
    setErrorMsg(null);
    setBusy(true);
    try {
      const next = await devResetBambooLeaves();
      onPandaProfileUpdated?.(next);
      setMsg('Đã đặt lại số lá tre về 0.');
    } catch (err) {
      setErrorMsg(`Lỗi đặt lại lá tre: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleClearCache = async (lvl?: string) => {
    setBusy(true);
    try {
      const updated = await clearAudioCache(lvl ?? null);
      setInfo(updated);
      setMsg(
        lvl && lvl !== 'all'
          ? `Đã dọn cache audio của ${lvl}.`
          : 'Đã dọn sạch toàn bộ cache audio.'
      );
    } catch (err) {
      setMsg(`Lỗi dọn cache: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleExportBackup = async () => {
    try {
      const today = new Date().toISOString().slice(0, 10);
      const dest = await save({
        defaultPath: `panda_hsk_backup_${today}.db`,
        filters: [{ name: 'SQLite Database', extensions: ['db'] }],
      });
      if (!dest) return;
      setBusy(true);
      const savedPath = await exportUserBackup(dest);
      setMsg(`Đã xuất bản sao lưu dữ liệu học tập tới: ${savedPath}`);
    } catch (err) {
      setMsg(`Lỗi sao lưu dữ liệu: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleImportBackup = async () => {
    try {
      const src = await open({
        multiple: false,
        filters: [{ name: 'SQLite Database', extensions: ['db'] }],
      });
      if (!src || typeof src !== 'string') return;
      setBusy(true);
      await importUserBackup(src);
      setMsg('Đã khôi phục dữ liệu thành công! (Bản dự phòng user.db.bak đã được lưu an toàn)');
      onBackupRestored?.();
    } catch (err) {
      setMsg(`Lỗi khôi phục dữ liệu: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 bg-[#3E322C]/35 backdrop-blur-xs flex items-center justify-center p-4">
      <div className="w-full max-w-lg max-h-[88vh] overflow-y-auto rounded-3xl bg-[#FFFBF5] border border-[#EDE2D3] p-6 shadow-xl space-y-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <span className="p-2 rounded-2xl bg-[#CFE8FF] border border-[#9CCBFF]">
              <Volume2 className="w-5 h-5 text-[#1D4E89]" />
            </span>
            <div>
              <h2 className="text-lg font-extrabold text-[#3E322C]">
                Cài đặt & Cache Audio Offline
              </h2>
              <p className="text-xs font-semibold text-[#7C6E66]">
                Ưu tiên phát file cục bộ trong AppData/audio_cache, tự fallback zh-CN
              </p>
            </div>
          </div>

          <button
            onClick={onClose}
            className="p-2 rounded-full bg-white border border-[#EDE2D3] hover:bg-[#FFD6E0] cursor-pointer"
            title="Đóng"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Cache Summary */}
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 space-y-3">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2 text-sm font-extrabold text-[#3E322C]">
              <HardDrive className="w-4 h-4 text-[#8C5828]" />
              Dung lượng cache hiện tại
            </div>
            <div className="text-sm font-extrabold text-[#2E9E5B]">
              {info ? `${formatBytes(info.total_bytes)} (${info.file_count} file)` : '...'}
            </div>
          </div>

          {info?.cache_dir && (
            <div className="text-[11px] font-semibold text-[#7C6E66] break-all bg-[#FFFBF5] rounded-xl px-3 py-1.5 border border-[#EDE2D3]">
              Thư mục: {info.cache_dir}
            </div>
          )}

          {info && info.levels.length > 0 && (
            <div className="flex flex-wrap gap-1.5 pt-1">
              {info.levels.map((l) => (
                <span
                  key={l.level}
                  className="px-2.5 py-1 rounded-full bg-[#FBF4E9] border border-[#EDE2D3] text-[11px] font-bold text-[#5C4E46]"
                >
                  {l.level}: {l.file_count} file ({formatBytes(l.total_bytes)})
                </span>
              ))}
            </div>
          )}
        </div>

        {msg && (
          <div className="rounded-2xl bg-[#FFF3B0] border border-[#EED874] px-4 py-2.5 text-xs font-bold text-[#7A5600]">
            {msg}
          </div>
        )}

        {errorMsg && (
          <div className="rounded-2xl bg-[#FFD6E0] border border-[#F6ADC0] px-4 py-2.5 text-xs font-extrabold text-[#7A1C35]">
            {errorMsg}
          </div>
        )}

        {/* Backup & Restore User Data */}
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 space-y-2.5">
          <div>
            <div className="text-sm font-extrabold text-[#3E322C]">
              Sao lưu & Khôi phục dữ liệu (user.db)
            </div>
            <div className="text-xs font-semibold text-[#7C6E66]">
              Tiến độ SRS, lá tre, kỷ lục đua 60s và bài test được tách riêng khỏi kho từ vựng.
            </div>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              disabled={busy}
              onClick={() => void handleExportBackup()}
              className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#A7DFB2] text-xs font-extrabold text-[#1B4332] cursor-pointer disabled:opacity-50"
            >
              <Download className="w-3.5 h-3.5" />
              Xuất sao lưu (.db)
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() => void handleImportBackup()}
              className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-full bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer disabled:opacity-50"
            >
              <Upload className="w-3.5 h-3.5" />
              Khôi phục từ file
            </button>
          </div>
        </div>

        {/* User Profile Summary & Guide/Terms */}
        {userProfile && (
          <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 space-y-2.5">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <span className="p-1.5 rounded-xl bg-[#D8F3DC] border border-[#A7DFB2] text-[#1B4332]">
                  <User className="w-4 h-4" />
                </span>
                <div>
                  <div className="text-sm font-extrabold text-[#3E322C]">
                    {userProfile.display_name || 'Học viên Panda HSK'}
                  </div>
                  <div className="text-[11px] font-semibold text-[#7C6E66]">
                    Ngày sinh: {userProfile.birth_date || '—'} • Trình độ xác nhận: HSK {userProfile.verified_level}
                  </div>
                </div>
              </div>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                disabled={busy}
                onClick={() => setConfirmRename((v) => !v)}
                className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-xs font-extrabold text-[#1B4332] cursor-pointer disabled:opacity-50"
              >
                <Edit3 className="w-3.5 h-3.5" />
                Đổi tên / Cập nhật hồ sơ
              </button>
              {onReplayTour && (
                <button
                  type="button"
                  onClick={() => {
                    onClose();
                    onReplayTour();
                  }}
                  className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer"
                >
                  <Compass className="w-3.5 h-3.5" />
                  Xem lại hướng dẫn sử dụng
                </button>
              )}
              <button
                type="button"
                onClick={() => setShowTerms((v) => !v)}
                className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#FFFBF5] hover:bg-[#F3EBE1] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer"
              >
                <FileText className="w-3.5 h-3.5" />
                {showTerms ? 'Ẩn điều khoản' : 'Xem điều khoản & miễn trừ'}
              </button>
              {userProfile.is_vip_oanh && onReplayVipCard && (
                <button
                  type="button"
                  onClick={() => {
                    onClose();
                    onReplayVipCard();
                  }}
                  className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#FFD6E0] hover:bg-[#FFC2D1] border border-[#F6ADC0] text-xs font-extrabold text-[#7A1C35] cursor-pointer"
                >
                  <Heart className="w-3.5 h-3.5 fill-current" />
                  Xem lại thư của anh
                </button>
              )}
            </div>
            {confirmRename && (
              <div className="rounded-xl bg-[#FFF9D6]/80 border border-[#EED874] p-3 space-y-2">
                <div className="text-xs font-bold text-[#5C4E46]">
                  Bạn muốn đổi tên, ngày sinh hoặc trình độ? Toàn bộ tiến độ học và lá tre vẫn được giữ nguyên.
                </div>
                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => void handleConfirmRename()}
                    className="px-3.5 py-1.5 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-xs font-extrabold cursor-pointer disabled:opacity-50"
                  >
                    {busy ? 'Đang mở...' : 'Xác nhận đổi hồ sơ'}
                  </button>
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => setConfirmRename(false)}
                    className="px-3.5 py-1.5 rounded-full bg-white border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer"
                  >
                    Hủy
                  </button>
                </div>
              </div>
            )}
            {showTerms && (
              <div className="rounded-xl bg-[#FFFBF5] border border-[#EDE2D3] p-3 text-[11px] font-semibold text-[#5C4E46] space-y-1.5 leading-relaxed">
                <p>• Ứng dụng phục vụ mục đích tự học và tham khảo cá nhân, không cấp hoặc thay thế chứng chỉ HSK chính thức.</p>
                <p>• Toàn bộ thông tin cá nhân và tiến độ học lưu cục bộ offline trên máy bạn (user.db), không gửi lên máy chủ bên thứ ba.</p>
                <p>• Âm thanh TTS và bài tập tự sinh có thể có sai lệch nhỏ ở một số từ đa âm/ngữ cảnh.</p>
              </div>
            )}
          </div>
        )}

        {/* Daily Reminder Settings */}
        {reminder && (
          <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 space-y-3">
            <div className="flex items-center justify-between gap-3">
              <div className="min-w-0 flex-1 flex items-start gap-2.5">
                <span className="p-1.5 rounded-xl bg-[#FFE8CC] border border-[#F3C998] text-[#9A3412] shrink-0 mt-0.5">
                  <Bell className="w-4 h-4" />
                </span>
                <div>
                  <div className="text-sm font-extrabold text-[#3E322C]">
                    Nhắc học mỗi ngày lúc {reminder.reminder_time}
                  </div>
                  <div className="text-xs font-semibold text-[#7C6E66]">
                    Tự dừng ngay khi bạn hoàn thành 1 bài học trong ngày ({reminder.lessons_completed_today > 0 ? 'Hôm nay đã xong!' : 'Chưa học hôm nay'})
                  </div>
                </div>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={reminder.reminder_enabled}
                onClick={() =>
                  void handleSaveReminder(
                    !reminder.reminder_enabled,
                    reminder.reminder_time,
                    reminder.reminder_interval_min
                  )
                }
                className={`w-12 h-7 rounded-full transition-colors p-1 cursor-pointer shrink-0 ${
                  reminder.reminder_enabled ? 'bg-[#52B788]' : 'bg-[#DDD0C0]'
                }`}
              >
                <div
                  className={`w-5 h-5 rounded-full bg-white shadow-xs transition-transform ${
                    reminder.reminder_enabled ? 'translate-x-5' : 'translate-x-0'
                  }`}
                />
              </button>
            </div>

            <div className="flex flex-wrap items-center gap-2 pt-1">
              <label className="inline-flex items-center gap-1.5 text-xs font-bold text-[#5C4E46]">
                Giờ nhắc:
                <input
                  type="time"
                  value={reminder.reminder_time}
                  onChange={(e) =>
                    void handleSaveReminder(
                      reminder.reminder_enabled,
                      e.target.value,
                      reminder.reminder_interval_min
                    )
                  }
                  className="px-2.5 py-1 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] text-xs font-extrabold text-[#3E322C]"
                />
              </label>

              <label className="inline-flex items-center gap-1.5 text-xs font-bold text-[#5C4E46]">
                Lặp lại:
                <select
                  value={reminder.reminder_interval_min}
                  onChange={(e) =>
                    void handleSaveReminder(
                      reminder.reminder_enabled,
                      reminder.reminder_time,
                      Number(e.target.value)
                    )
                  }
                  className="px-2.5 py-1 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] text-xs font-extrabold text-[#3E322C]"
                >
                  <option value={30}>Mỗi 30 phút</option>
                  <option value={60}>Mỗi 60 phút</option>
                  <option value={90}>Mỗi 90 phút</option>
                  <option value={120}>Mỗi 120 phút</option>
                </select>
              </label>

              {onTestReminder && (
                <button
                  type="button"
                  onClick={() => {
                    onClose();
                    onTestReminder();
                  }}
                  className="ml-auto px-3 py-1.5 rounded-full bg-[#FFF3B0] hover:bg-[#FCEB8A] border border-[#E5C95C] text-xs font-extrabold text-[#7A5600] cursor-pointer"
                >
                  Gửi thử thông báo (Test cấp độ tiếp theo)
                </button>
              )}
            </div>
          </div>
        )}

        {/* System Tray & Windows Autostart */}
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 space-y-3">
          <div className="flex items-center justify-between gap-3">
            <div className="min-w-0 flex-1">
              <div className="text-sm font-extrabold text-[#3E322C]">
                Thu gọn xuống khay hệ thống khi bấm ×
              </div>
              <div className="text-xs font-semibold text-[#7C6E66]">
                Giữ app chạy ngầm để nhắc học 08:00 sáng đúng giờ
              </div>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={minimizeToTray}
              onClick={() => void handleToggleMinimizeToTray(!minimizeToTray)}
              className={`w-12 h-7 rounded-full transition-colors p-1 cursor-pointer shrink-0 ${
                minimizeToTray ? 'bg-[#52B788]' : 'bg-[#DDD0C0]'
              }`}
            >
              <div
                className={`w-5 h-5 rounded-full bg-white shadow-xs transition-transform ${
                  minimizeToTray ? 'translate-x-5' : 'translate-x-0'
                }`}
              />
            </button>
          </div>

          <div className="pt-2 border-t border-[#EDE2D3] flex items-center justify-between gap-3">
            <div className="min-w-0 flex-1">
              <div className="text-sm font-extrabold text-[#3E322C]">
                Tự khởi động ngầm cùng Windows
              </div>
              <div className="text-xs font-semibold text-[#7C6E66]">
                Mở sẵn Panda HSK 3.0 khi bật máy (mặc định tắt)
              </div>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={autostartEnabled}
              onClick={() => void handleToggleAutostart(!autostartEnabled)}
              className={`w-12 h-7 rounded-full transition-colors p-1 cursor-pointer shrink-0 ${
                autostartEnabled ? 'bg-[#52B788]' : 'bg-[#DDD0C0]'
              }`}
            >
              <div
                className={`w-5 h-5 rounded-full bg-white shadow-xs transition-transform ${
                  autostartEnabled ? 'translate-x-5' : 'translate-x-0'
                }`}
              />
            </button>
          </div>
        </div>

        {/* Auto-Updater */}
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 space-y-2.5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <div className="text-sm font-extrabold text-[#3E322C]">
                Cập nhật ứng dụng (v{appVersion})
              </div>
              <div className="text-xs font-semibold text-[#7C6E66]">
                Tự động cập nhật qua Tauri Updater — dữ liệu cá nhân (user.db) luôn được giữ nguyên
              </div>
            </div>
            <div className="flex items-center gap-2">
              {availableUpdate ? (
                <button
                  type="button"
                  disabled={updateInstalling}
                  onClick={() => void handleInstallUpdate()}
                  className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-xs font-extrabold cursor-pointer disabled:opacity-50"
                >
                  <Download className="w-3.5 h-3.5" />
                  {updateInstalling ? 'Đang cập nhật...' : `Cài đặt v${availableUpdate.version}`}
                </button>
              ) : (
                <button
                  type="button"
                  disabled={updateChecking}
                  onClick={() => void handleCheckUpdate()}
                  className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full bg-[#FFF8EE] hover:bg-[#FFE8CC] border border-[#F3C998] text-xs font-extrabold text-[#7C3D12] cursor-pointer disabled:opacity-50"
                >
                  <RefreshCw className={`w-3.5 h-3.5 ${updateChecking ? 'animate-spin' : ''}`} />
                  {updateChecking ? 'Đang kiểm tra...' : 'Kiểm tra cập nhật'}
                </button>
              )}
            </div>
          </div>
          {updateStatus && (
            <div className="text-xs font-bold text-[#5C4E46] bg-[#FFFBF5] border border-[#EDE2D3] rounded-xl px-3 py-2">
              {updateStatus}
            </div>
          )}
        </div>

        {/* Auto-play Audio Toggle */}
        {onToggleAutoPlayAudio && (
          <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 flex items-center justify-between gap-3">
            <div className="min-w-0 flex-1">
              <div className="text-sm font-extrabold text-[#3E322C]">
                Tự phát âm thanh khi chuyển thẻ
              </div>
              <div className="text-xs font-semibold text-[#7C6E66]">
                Mặc định tắt; chỉ phát khi bấm nút Nghe hoặc phím Space
              </div>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={autoPlayAudio}
              onClick={() => onToggleAutoPlayAudio(!autoPlayAudio)}
              className={`w-12 h-7 rounded-full transition-colors p-1 cursor-pointer shrink-0 ${
                autoPlayAudio ? 'bg-[#52B788]' : 'bg-[#DDD0C0]'
              }`}
            >
              <div
                className={`w-5 h-5 rounded-full bg-white shadow-xs transition-transform ${
                  autoPlayAudio ? 'translate-x-5' : 'translate-x-0'
                }`}
              />
            </button>
          </div>
        )}

        {/* Developer Mode Toggle */}
        <div className="rounded-2xl bg-white border border-[#EDE2D3] p-4 space-y-3">
          <div className="flex items-center justify-between gap-3">
            <div className="min-w-0 flex-1">
              <div className="text-sm font-extrabold text-[#3E322C]">
                Chế độ xem trước
              </div>
              <div className="text-xs font-semibold text-[#7C6E66]">
                Tạm mở khóa tất cả cấp HSK, bài test, chốt chặng và phụ kiện Panda để test (mặc định tắt)
              </div>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={devMode}
              onClick={() => onToggleDevMode(!devMode)}
              className={`w-12 h-7 rounded-full transition-colors p-1 cursor-pointer shrink-0 ${
                devMode ? 'bg-[#52B788]' : 'bg-[#DDD0C0]'
              }`}
            >
              <div
                className={`w-5 h-5 rounded-full bg-white shadow-xs transition-transform ${
                  devMode ? 'translate-x-5' : 'translate-x-0'
                }`}
              />
            </button>
          </div>

          {devMode && (
            <div className="pt-2 border-t border-[#EDE2D3] space-y-2">
              <div className="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void handleDevAddLeaves(200)}
                  className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full bg-[#FFF3B0] hover:bg-[#FCEB8A] border border-[#E5C95C] text-xs font-extrabold text-[#7A5600] cursor-pointer disabled:opacity-50"
                >
                  <Sparkles className="w-3.5 h-3.5" />
                  +200 lá tre (Test)
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void handleDevResetLeaves()}
                  className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full bg-[#FBF4E9] hover:bg-[#F3EBE1] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer disabled:opacity-50"
                >
                  <RotateCcw className="w-3.5 h-3.5" />
                  Đặt lại 0 lá tre
                </button>
              </div>
              {onPreviewUnlockModal && (
                <div className="flex flex-wrap items-center gap-1.5">
                  <button
                    type="button"
                    onClick={() => {
                      onClose();
                      onPreviewUnlockModal('2');
                    }}
                    className="px-3 py-1 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-[11px] font-extrabold text-[#1B4332] cursor-pointer"
                  >
                    Xem thử lên Sơ cấp (HSK 2)
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      onClose();
                      onPreviewUnlockModal('4');
                    }}
                    className="px-3 py-1 rounded-full bg-[#FFE8D6] hover:bg-[#FFD7BA] border border-[#F59A6E] text-[11px] font-extrabold text-[#9A3412] cursor-pointer"
                  >
                    Xem thử lên Trung cấp (HSK 4)
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      onClose();
                      onPreviewUnlockModal('7-9');
                    }}
                    className="px-3 py-1 rounded-full bg-[#FDF8EE] hover:bg-[#FAF0D7] border border-[#E5C77B] text-[11px] font-extrabold text-[#7A5600] cursor-pointer"
                  >
                    Xem thử mở khóa Cao cấp (HSK 7–9)
                  </button>
                  {onPreviewCheckin && (
                    <button
                      type="button"
                      onClick={() => {
                        onClose();
                        onPreviewCheckin();
                      }}
                      className="px-3 py-1 rounded-full bg-[#EBF6FF] hover:bg-[#D7EEFF] border border-[#7EC4F7] text-[11px] font-extrabold text-[#0369A1] cursor-pointer"
                    >
                      Xem thử điểm danh
                    </button>
                  )}
                  {onPreviewTest3Ready && (
                    <button
                      type="button"
                      onClick={() => {
                        onClose();
                        onPreviewTest3Ready();
                      }}
                      className="px-3 py-1 rounded-full bg-[#FFF3B0] hover:bg-[#FCEB8A] border border-[#EED874] text-[11px] font-extrabold text-[#7A5600] cursor-pointer"
                    >
                      Xem thử đủ điều kiện Test 3
                    </button>
                  )}
                </div>
              )}
            </div>
          )}
        </div>

        {/* Footer Actions */}
        <div className="flex items-center justify-between pt-1">
          <button
            disabled={busy || (info?.file_count ?? 0) === 0}
            onClick={() => void handleClearCache('all')}
            className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-[#FFD6E0] hover:bg-[#FFC2D1] border border-[#F6ADC0] text-xs font-extrabold text-[#7D223D] cursor-pointer disabled:opacity-40"
          >
            <Trash2 className="w-4 h-4" />
            Dọn cache
          </button>

          <span className="text-[11px] font-bold text-[#8C7B70]">
            Phiên bản: v{appVersion} • Panda HSK 3.0
          </span>

          <button
            onClick={onClose}
            className="px-5 py-2 rounded-full bg-white border border-[#EDE2D3] hover:bg-[#FFF3E3] text-xs font-extrabold text-[#3E322C] cursor-pointer"
          >
            Đóng
          </button>
        </div>
      </div>
    </div>
  );
};
