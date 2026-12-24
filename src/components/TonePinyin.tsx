import React from 'react';
import { getToneColorClass, getToneNumber } from '../utils/pinyin';

interface TonePinyinProps {
  pinyin: string;
  className?: string;
}

export const TonePinyin: React.FC<TonePinyinProps> = ({ pinyin, className = '' }) => {
  const tokens = pinyin.trim().split(/(\s+)/);

  return (
    <span className={`inline-flex flex-wrap items-baseline leading-relaxed ${className}`}>
      {tokens.map((token, idx) => {
        if (/^\s+$/.test(token)) {
          return (
            <span key={idx} className="whitespace-pre">
              {token}
            </span>
          );
        }
        const tone = getToneNumber(token);
        const colorCls = getToneColorClass(tone);
        return (
          <span key={idx} className={`${colorCls} font-bold`}>
            {token}
          </span>
        );
      })}
    </span>
  );
};
