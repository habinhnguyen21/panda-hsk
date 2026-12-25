import React from 'react';
import pandaGif from '../assets/panda.gif';

interface PandaLogoProps {
  bambooLeaves?: number;
  onClick?: () => void;
}

export const PandaLogo: React.FC<PandaLogoProps> = ({
  onClick,
}) => {
  return (
    <button
      type="button"
      onClick={onClick}
      title="Bấm để mở Chọn giao diện (8 chủ đề)"
      className="w-full flex items-center gap-2.5 px-1 py-1 rounded-2xl hover:bg-[#FFF8EE] transition text-left cursor-pointer group min-w-0"
    >
      <div className="relative w-20 h-20 rounded-2xl shrink-0 flex items-center justify-center">
        <img
          src={pandaGif}
          alt="Panda HSK"
          className="w-full h-full object-contain object-center scale-[1.1] mix-blend-multiply group-hover:scale-[1.16] transition-transform"
        />
      </div>

      <div className="leading-tight min-w-0 flex-1">
        <div className="text-[17px] font-extrabold tracking-tight text-[#3E322C]">
          Panda
        </div>
        <div className="flex items-center gap-1 flex-wrap">
          <span className="text-[17px] font-extrabold tracking-tight text-[#E85D75]">
            HSK
          </span>
          <span className="rounded-full bg-[#FFE4EC] px-1.5 py-0.5 text-[10px] font-bold text-[#B83B5E] border border-[#F8C4D4]">
            v3.0
          </span>
        </div>
      </div>
    </button>
  );
};
