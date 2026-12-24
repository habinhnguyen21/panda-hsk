import React, { useEffect } from 'react';
import thiepLamOanhImg from '../assets/thiep_lam_oanh.png';

interface VipWelcomeLetterModalProps {
  isOpen: boolean;
  busy?: boolean;
  onClose: () => void;
}

export const VipWelcomeLetterModal: React.FC<VipWelcomeLetterModalProps> = ({
  isOpen,
  busy = false,
  onClose,
}) => {
  useEffect(() => {
    if (!isOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (busy) return;
      if (e.key === 'Enter' || e.key === 'Escape') {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [isOpen, busy, onClose]);

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-[100] flex items-center justify-center bg-[#FCE4EC]/95 backdrop-blur-sm p-4">
      <div className="relative max-w-4xl w-full rounded-3xl overflow-hidden shadow-2xl">
        <img
          src={thiepLamOanhImg}
          alt="Thư chào mừng dành riêng cho Lâm Oanh"
          className="w-full h-auto block select-none pointer-events-none"
          draggable={false}
        />

        {/* Transparent interactive button aligned with "×" on the card */}
        <button
          type="button"
          aria-label="Đóng thư"
          disabled={busy}
          onClick={onClose}
          className="absolute top-[16.5%] right-[17.5%] w-[3.8%] h-[6.5%] min-w-[28px] min-h-[28px] rounded-full bg-transparent hover:bg-white/25 focus-visible:ring-2 focus-visible:ring-[#F47C98] transition cursor-pointer disabled:opacity-50"
        />

        {/* Transparent interactive button aligned with "Bắt đầu học thôi →" on the card */}
        <button
          type="button"
          aria-label="Bắt đầu học thôi"
          disabled={busy}
          onClick={onClose}
          className="absolute bottom-[16.5%] left-[49%] w-[22%] h-[9%] rounded-full bg-transparent hover:bg-white/20 hover:shadow-[0_0_18px_rgba(255,255,255,0.45)] focus-visible:ring-2 focus-visible:ring-[#F47C98] transition cursor-pointer disabled:opacity-50"
        />
      </div>
    </div>
  );
};
