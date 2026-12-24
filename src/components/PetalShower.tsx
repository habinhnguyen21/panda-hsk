import React from 'react';

interface PetalShowerProps {
  active: boolean;
}

const PETALS = Array.from({ length: 22 }, (_, i) => ({
  id: i,
  left: `${(i * 4.5 + (i % 3) * 2) % 98}%`,
  delay: `${(i % 7) * 0.2}s`,
  duration: `${2.2 + (i % 5) * 0.3}s`,
  symbol: i % 3 === 0 ? '🩷' : '🌸',
}));

export const PetalShower: React.FC<PetalShowerProps> = ({ active }) => {
  if (!active) return null;
  return (
    <div className="fixed inset-0 z-[110] pointer-events-none overflow-hidden">
      {PETALS.map((p) => (
        <span
          key={p.id}
          style={{
            left: p.left,
            animationDelay: p.delay,
            animationDuration: p.duration,
          }}
          className="absolute -top-6 text-xl select-none animate-petal"
        >
          {p.symbol}
        </span>
      ))}
    </div>
  );
};
