import React from 'react';

interface RubyTextProps {
  hanzi: string;
  pinyin?: string;
  showPinyin: boolean;
  className?: string;
}

export const RubyText: React.FC<RubyTextProps> = ({
  hanzi,
  pinyin,
  showPinyin,
  className = '',
}) => {
  const cleanPy = (pinyin || '').trim();
  if (!showPinyin || !cleanPy) {
    return <span className={`font-hanzi leading-normal ${className}`}>{hanzi}</span>;
  }

  // Với câu/đoạn dài, xếp Pinyin ngay phía trên từng câu để tránh bị trôi lệch ngang như <ruby> cả đoạn
  if (hanzi.length > 10) {
    return (
      <span className={`inline-flex flex-col gap-0.5 align-top ${className}`}>
        <span className="font-sans text-xs font-semibold text-[#7C6E66] leading-relaxed">
          {cleanPy}
        </span>
        <span className="font-hanzi leading-normal">{hanzi}</span>
      </span>
    );
  }

  return (
    <ruby className={`font-hanzi ${className}`}>
      {hanzi}
      <rt className="font-sans font-semibold text-[#7C6E66] select-none">
        {cleanPy}
      </rt>
    </ruby>
  );
};
