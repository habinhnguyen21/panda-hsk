import React from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Minus, Square, X } from 'lucide-react';
import appIcon from '../assets/app_icon.png';

export const TitleBar: React.FC = () => {
  const handleMinimize = () => {
    void getCurrentWindow().minimize();
  };

  const handleToggleMaximize = () => {
    void getCurrentWindow().toggleMaximize();
  };

  const handleClose = () => {
    void getCurrentWindow().close();
  };

  return (
    <header
      data-tauri-drag-region
      onDoubleClick={handleToggleMaximize}
      style={{
        backgroundColor: 'var(--bg-sidebar)',
        borderColor: 'var(--border-soft)',
        color: 'var(--text-primary)',
      }}
      className="h-9 shrink-0 w-full flex items-center justify-between px-3 border-b select-none z-40"
    >
      <div
        data-tauri-drag-region
        className="flex items-center gap-2 min-w-0 pointer-events-none"
      >
        <img
          src={appIcon}
          alt="Panda HSK 3.0"
          className="w-5 h-5 rounded-md object-contain shrink-0"
        />
        <span className="text-xs font-semibold tracking-tight truncate">
          Panda HSK 3.0
        </span>
      </div>

      <div className="flex items-center gap-1 shrink-0">
        <button
          type="button"
          aria-label="Thu nhỏ"
          title="Thu nhỏ"
          onClick={handleMinimize}
          className="w-7 h-7 rounded-lg flex items-center justify-center hover:bg-black/5 transition cursor-pointer"
        >
          <Minus className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          aria-label="Phóng to hoặc thu gọn"
          title="Phóng to / Thu gọn"
          onClick={handleToggleMaximize}
          className="w-7 h-7 rounded-lg flex items-center justify-center hover:bg-black/5 transition cursor-pointer"
        >
          <Square className="w-3 h-3" />
        </button>
        <button
          type="button"
          aria-label="Đóng"
          title="Đóng"
          onClick={handleClose}
          className="w-7 h-7 rounded-lg flex items-center justify-center hover:bg-[#FFD6E0] hover:text-[#9D174D] transition cursor-pointer"
        >
          <X className="w-3.5 h-3.5" />
        </button>
      </div>
    </header>
  );
};
