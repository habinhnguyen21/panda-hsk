import React from 'react';

interface HeartShowerProps {
  active: boolean;
}

interface HeartParticle {
  id: number;
  left: string;
  size: number;
  color: string;
  duration: string;
  delay: string;
  sway: string;
  swayEnd: string;
  rStart: string;
  rMid: string;
  rEnd: string;
  isPetal: boolean;
}

const HEART_COLORS = ['#F9A8D4', '#FB7185', '#E11D48', '#FBCFE8', '#F472B6'];

const PARTICLES: HeartParticle[] = Array.from({ length: 48 }, (_, i) => {
  const leftVal = ((i * 19 + (i % 5) * 7) % 97) + 1;
  const size = 14 + ((i * 7) % 19); // 14px - 32px
  const durationSec = 4.2 + ((i * 11) % 43) / 10; // 4.2s - 8.4s
  const negativeDelay = -(((i * 17) % 75) / 10); // -7.4s .. 0s so hearts are visible immediately
  const swayPx = (i % 2 === 0 ? 1 : -1) * (16 + (i % 4) * 10);
  const swayEndPx = -swayPx * 0.7;
  const rStart = -20 + (i % 5) * 10;
  return {
    id: i,
    left: `${leftVal}%`,
    size,
    color: HEART_COLORS[i % HEART_COLORS.length],
    duration: `${durationSec.toFixed(1)}s`,
    delay: `${negativeDelay.toFixed(1)}s`,
    sway: `${swayPx}px`,
    swayEnd: `${swayEndPx.toFixed(0)}px`,
    rStart: `${rStart}deg`,
    rMid: `${rStart + 22}deg`,
    rEnd: `${rStart + 44}deg`,
    isPetal: i % 6 === 5,
  };
});

export const HeartShower: React.FC<HeartShowerProps> = ({ active }) => {
  if (!active) return null;

  return (
    <div
      aria-hidden="true"
      className="fixed inset-0 pointer-events-none z-[110] overflow-hidden"
    >
      {PARTICLES.map((p) => (
        <span
          key={p.id}
          style={
            {
              left: p.left,
              width: `${p.size}px`,
              height: `${p.size}px`,
              animationDuration: p.duration,
              animationDelay: p.delay,
              '--sway': p.sway,
              '--sway-end': p.swayEnd,
              '--r-start': p.rStart,
              '--r-mid': p.rMid,
              '--r-end': p.rEnd,
            } as React.CSSProperties
          }
          className="absolute -top-10 select-none animate-heart-fall will-change-transform"
        >
          {p.isPetal ? (
            <svg viewBox="0 0 24 24" className="w-full h-full drop-shadow-xs">
              <path
                d="M12 2C16.5 6 19 11 16.5 16.5C15 19.5 13 21 12 21C11 21 9 19.5 7.5 16.5C5 11 7.5 6 12 2Z"
                fill={p.color}
                fillOpacity="0.88"
              />
            </svg>
          ) : (
            <svg viewBox="0 0 24 24" className="w-full h-full drop-shadow-xs">
              <path
                d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"
                fill={p.color}
                fillOpacity="0.9"
              />
            </svg>
          )}
        </span>
      ))}
    </div>
  );
};
