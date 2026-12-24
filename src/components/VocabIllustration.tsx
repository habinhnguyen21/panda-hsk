import React from 'react';

interface IconSpec {
  bg: string;
  render: () => React.ReactNode;
}

const VOCAB_SVG_MAP: Record<string, IconSpec> = {
  // === CON VẬT ===
  猫: {
    bg: '#FFE8D6',
    render: () => (
      <g>
        <polygon points="24,36 30,18 44,30" fill="#F4A261" stroke="#3E322C" strokeWidth="2.5" strokeLinejoin="round" />
        <polygon points="76,36 70,18 56,30" fill="#F4A261" stroke="#3E322C" strokeWidth="2.5" strokeLinejoin="round" />
        <circle cx="50" cy="54" r="28" fill="#F8B88B" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="40" cy="50" r="3.5" fill="#3E322C" />
        <circle cx="60" cy="50" r="3.5" fill="#3E322C" />
        <polygon points="47,57 53,57 50,61" fill="#E76F51" />
        <path d="M43 65 Q50 70 57 65" fill="none" stroke="#3E322C" strokeWidth="2.2" strokeLinecap="round" />
        <path d="M22 54 L34 56 M22 60 L34 60 M78 54 L66 56 M78 60 L66 60" stroke="#3E322C" strokeWidth="2" strokeLinecap="round" />
      </g>
    ),
  },
  狗: {
    bg: '#FFF3B0',
    render: () => (
      <g>
        <ellipse cx="24" cy="48" rx="9" ry="18" fill="#A67B5B" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="76" cy="48" rx="9" ry="18" fill="#A67B5B" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="50" cy="52" r="26" fill="#E6C29F" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="40" cy="48" r="3.5" fill="#3E322C" />
        <circle cx="60" cy="48" r="3.5" fill="#3E322C" />
        <ellipse cx="50" cy="57" rx="5" ry="3.5" fill="#3E322C" />
        <path d="M44 65 Q50 71 56 65" fill="none" stroke="#3E322C" strokeWidth="2.2" strokeLinecap="round" />
      </g>
    ),
  },
  鸟: {
    bg: '#CFE8FF',
    render: () => (
      <g>
        <ellipse cx="48" cy="56" rx="24" ry="20" fill="#60A5FA" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="62" cy="40" r="14" fill="#60A5FA" stroke="#3E322C" strokeWidth="2.5" />
        <polygon points="75,38 88,43 75,47" fill="#FBBF24" stroke="#3E322C" strokeWidth="2" strokeLinejoin="round" />
        <circle cx="65" cy="38" r="2.8" fill="#3E322C" />
        <path d="M32 54 Q46 42 54 58" fill="#93C5FD" stroke="#3E322C" strokeWidth="2" />
      </g>
    ),
  },
  鱼: {
    bg: '#E0F2FE',
    render: () => (
      <g>
        <polygon points="26,50 12,35 12,65" fill="#FB923C" stroke="#3E322C" strokeWidth="2.5" strokeLinejoin="round" />
        <ellipse cx="54" cy="50" rx="28" ry="18" fill="#FDBA74" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="68" cy="46" r="3.2" fill="#3E322C" />
        <path d="M46 40 Q52 50 46 60" fill="none" stroke="#EA580C" strokeWidth="2.5" />
      </g>
    ),
  },
  熊猫: {
    bg: '#D8F3DC',
    render: () => (
      <g>
        <circle cx="28" cy="30" r="10" fill="#3E322C" />
        <circle cx="72" cy="30" r="10" fill="#3E322C" />
        <circle cx="50" cy="54" r="27" fill="#FFFFFF" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="39" cy="50" rx="7" ry="9" transform="rotate(-15 39 50)" fill="#3E322C" />
        <ellipse cx="61" cy="50" rx="7" ry="9" transform="rotate(15 61 50)" fill="#3E322C" />
        <circle cx="40" cy="49" r="2.2" fill="#FFFFFF" />
        <circle cx="60" cy="49" r="2.2" fill="#FFFFFF" />
        <ellipse cx="50" cy="58" rx="4" ry="2.5" fill="#3E322C" />
        <circle cx="32" cy="60" r="4" fill="#FDA4AF" opacity="0.7" />
        <circle cx="68" cy="60" r="4" fill="#FDA4AF" opacity="0.7" />
      </g>
    ),
  },
  兔子: {
    bg: '#FFD6E0',
    render: () => (
      <g>
        <ellipse cx="38" cy="28" rx="7" ry="18" fill="#FFFFFF" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="62" cy="28" rx="7" ry="18" fill="#FFFFFF" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="38" cy="29" rx="3.5" ry="12" fill="#FDA4AF" />
        <ellipse cx="62" cy="29" rx="3.5" ry="12" fill="#FDA4AF" />
        <circle cx="50" cy="58" r="24" fill="#FFFFFF" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="41" cy="55" r="3" fill="#3E322C" />
        <circle cx="59" cy="55" r="3" fill="#3E322C" />
        <polygon points="48,61 52,61 50,64" fill="#FB7185" />
      </g>
    ),
  },
  牛: {
    bg: '#F3EBE1',
    render: () => (
      <g>
        <path d="M26 32 Q18 20 30 22" fill="none" stroke="#D97706" strokeWidth="4" strokeLinecap="round" />
        <path d="M74 32 Q82 20 70 22" fill="none" stroke="#D97706" strokeWidth="4" strokeLinecap="round" />
        <circle cx="50" cy="50" r="24" fill="#FDE68A" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="50" cy="64" rx="18" ry="12" fill="#FDA4AF" stroke="#3E322C" strokeWidth="2" />
        <circle cx="41" cy="45" r="3" fill="#3E322C" />
        <circle cx="59" cy="45" r="3" fill="#3E322C" />
        <circle cx="44" cy="64" r="2.2" fill="#3E322C" />
        <circle cx="56" cy="64" r="2.2" fill="#3E322C" />
      </g>
    ),
  },
  猪: {
    bg: '#FFE4EC',
    render: () => (
      <g>
        <polygon points="26,38 24,20 40,28" fill="#F9A8D4" stroke="#3E322C" strokeWidth="2.5" />
        <polygon points="74,38 76,20 60,28" fill="#F9A8D4" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="50" cy="54" r="26" fill="#FBCFE8" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="50" cy="60" rx="11" ry="8" fill="#F472B6" stroke="#3E322C" strokeWidth="2" />
        <circle cx="46" cy="60" r="2" fill="#3E322C" />
        <circle cx="54" cy="60" r="2" fill="#3E322C" />
        <circle cx="39" cy="48" r="3" fill="#3E322C" />
        <circle cx="61" cy="48" r="3" fill="#3E322C" />
      </g>
    ),
  },
  羊: {
    bg: '#EAF9ED',
    render: () => (
      <g>
        <circle cx="50" cy="50" r="28" fill="#FFFFFF" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="50" cy="54" rx="16" ry="18" fill="#FDE68A" stroke="#3E322C" strokeWidth="2.2" />
        <circle cx="44" cy="51" r="2.8" fill="#3E322C" />
        <circle cx="56" cy="51" r="2.8" fill="#3E322C" />
        <path d="M46 60 Q50 64 54 60" fill="none" stroke="#3E322C" strokeWidth="2" strokeLinecap="round" />
      </g>
    ),
  },
  鸡: {
    bg: '#FFF3B0',
    render: () => (
      <g>
        <path d="M42 22 C44 12, 54 12, 56 22" fill="#EF4444" stroke="#3E322C" strokeWidth="2" />
        <circle cx="50" cy="52" r="24" fill="#FDE047" stroke="#3E322C" strokeWidth="2.5" />
        <polygon points="46,54 54,54 50,62" fill="#F97316" stroke="#3E322C" strokeWidth="2" />
        <circle cx="41" cy="47" r="3" fill="#3E322C" />
        <circle cx="59" cy="47" r="3" fill="#3E322C" />
      </g>
    ),
  },
  鸭: {
    bg: '#E0F2FE',
    render: () => (
      <g>
        <circle cx="50" cy="48" r="23" fill="#FEF08A" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="50" cy="59" rx="13" ry="6" fill="#FB923C" stroke="#3E322C" strokeWidth="2.2" />
        <circle cx="41" cy="44" r="3" fill="#3E322C" />
        <circle cx="59" cy="44" r="3" fill="#3E322C" />
      </g>
    ),
  },
  马: {
    bg: '#F3EBE1',
    render: () => (
      <g>
        <polygon points="34,32 30,16 44,24" fill="#92400E" stroke="#3E322C" strokeWidth="2" />
        <polygon points="66,32 70,16 56,24" fill="#92400E" stroke="#3E322C" strokeWidth="2" />
        <rect x="34" y="26" width="32" height="46" rx="15" fill="#B45309" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="50" cy="62" rx="14" ry="10" fill="#FDE68A" stroke="#3E322C" strokeWidth="2" />
        <circle cx="42" cy="44" r="3" fill="#FFFFFF" />
        <circle cx="58" cy="44" r="3" fill="#FFFFFF" />
        <circle cx="42" cy="44" r="1.5" fill="#3E322C" />
        <circle cx="58" cy="44" r="1.5" fill="#3E322C" />
      </g>
    ),
  },

  // === TRÁI CÂY ===
  苹果: {
    bg: '#FFD6E0',
    render: () => (
      <g>
        <path d="M50 28 C52 18, 60 16, 64 20" fill="none" stroke="#65A30D" strokeWidth="3" strokeLinecap="round" />
        <ellipse cx="59" cy="23" rx="7" ry="4" fill="#84CC16" stroke="#3E322C" strokeWidth="1.8" />
        <path d="M50 32 C30 26, 22 48, 28 66 C34 80, 46 80, 50 74 C54 80, 66 80, 72 66 C78 48, 70 26, 50 32 Z" fill="#EF4444" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="38" cy="44" rx="4" ry="8" transform="rotate(-15 38 44)" fill="#FCA5A5" opacity="0.7" />
      </g>
    ),
  },
  香蕉: {
    bg: '#FFF3B0',
    render: () => (
      <g>
        <path d="M24 68 Q46 82 78 32 Q68 58 24 68 Z" fill="#FACC15" stroke="#3E322C" strokeWidth="2.5" strokeLinejoin="round" />
        <path d="M28 60 Q50 70 72 28" fill="none" stroke="#CA8A04" strokeWidth="2" />
      </g>
    ),
  },
  西瓜: {
    bg: '#D8F3DC',
    render: () => (
      <g>
        <path d="M18 46 A32 32 0 0 0 82 46 Z" fill="#22C55E" stroke="#3E322C" strokeWidth="2.5" />
        <path d="M24 46 A26 26 0 0 0 76 46 Z" fill="#F43F5E" />
        <circle cx="40" cy="56" r="2" fill="#3E322C" />
        <circle cx="50" cy="60" r="2" fill="#3E322C" />
        <circle cx="60" cy="56" r="2" fill="#3E322C" />
      </g>
    ),
  },
  橘子: {
    bg: '#FFE8D6',
    render: () => (
      <g>
        <ellipse cx="56" cy="24" rx="7" ry="4" fill="#22C55E" stroke="#3E322C" strokeWidth="2" />
        <circle cx="50" cy="54" r="25" fill="#FB923C" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="40" cy="44" r="3" fill="#FED7AA" opacity="0.8" />
      </g>
    ),
  },
  橙子: {
    bg: '#FFE8D6',
    render: () => (
      <g>
        <circle cx="50" cy="52" r="26" fill="#F97316" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="50" cy="52" r="20" fill="#FDBA74" />
        <path d="M50 32 L50 72 M30 52 L70 52 M36 38 L64 66 M64 38 L36 66" stroke="#FFFFFF" strokeWidth="2" />
      </g>
    ),
  },
  草莓: {
    bg: '#FFD6E0',
    render: () => (
      <g>
        <path d="M32 32 Q50 22 68 32 L58 38 L50 32 L42 38 Z" fill="#22C55E" stroke="#3E322C" strokeWidth="2" />
        <path d="M30 36 C24 54, 40 78, 50 80 C60 78, 76 54, 70 36 Z" fill="#F43F5E" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="42" cy="48" r="1.8" fill="#FEF08A" />
        <circle cx="58" cy="48" r="1.8" fill="#FEF08A" />
        <circle cx="50" cy="60" r="1.8" fill="#FEF08A" />
        <circle cx="44" cy="66" r="1.8" fill="#FEF08A" />
      </g>
    ),
  },
  葡萄: {
    bg: '#E9D8FD',
    render: () => (
      <g>
        <path d="M50 18 L50 30" stroke="#65A30D" strokeWidth="3" strokeLinecap="round" />
        <circle cx="40" cy="38" r="9" fill="#9333EA" stroke="#3E322C" strokeWidth="2" />
        <circle cx="60" cy="38" r="9" fill="#9333EA" stroke="#3E322C" strokeWidth="2" />
        <circle cx="34" cy="52" r="9" fill="#A855F7" stroke="#3E322C" strokeWidth="2" />
        <circle cx="50" cy="52" r="9" fill="#9333EA" stroke="#3E322C" strokeWidth="2" />
        <circle cx="66" cy="52" r="9" fill="#A855F7" stroke="#3E322C" strokeWidth="2" />
        <circle cx="42" cy="66" r="9" fill="#A855F7" stroke="#3E322C" strokeWidth="2" />
        <circle cx="58" cy="66" r="9" fill="#9333EA" stroke="#3E322C" strokeWidth="2" />
        <circle cx="50" cy="78" r="8" fill="#7E22CE" stroke="#3E322C" strokeWidth="2" />
      </g>
    ),
  },
  芒果: {
    bg: '#FFF3B0',
    render: () => (
      <g>
        <path d="M36 28 C58 20, 76 38, 68 62 C60 80, 32 76, 30 56 C28 42, 28 32, 36 28 Z" fill="#FBBF24" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="44" cy="44" rx="5" ry="9" transform="rotate(-20 44 44)" fill="#FEF08A" opacity="0.7" />
      </g>
    ),
  },
  梨: {
    bg: '#D8F3DC',
    render: () => (
      <g>
        <path d="M50 18 L54 26" stroke="#78350F" strokeWidth="3" strokeLinecap="round" />
        <path d="M44 30 C40 42, 28 50, 30 64 C32 78, 68 78, 70 64 C72 50, 60 42, 56 30 Z" fill="#BEF264" stroke="#3E322C" strokeWidth="2.5" />
      </g>
    ),
  },
  桃子: {
    bg: '#FFD6E0',
    render: () => (
      <g>
        <ellipse cx="56" cy="24" rx="7" ry="4" fill="#4ADE80" stroke="#3E322C" strokeWidth="2" />
        <path d="M50 32 C30 28, 22 54, 50 78 C78 54, 70 28, 50 32 Z" fill="#FDA4AF" stroke="#3E322C" strokeWidth="2.5" />
      </g>
    ),
  },
  菠萝: {
    bg: '#FFF3B0',
    render: () => (
      <g>
        <polygon points="50,14 40,34 60,34" fill="#22C55E" stroke="#3E322C" strokeWidth="2" />
        <polygon points="36,20 44,36 52,34" fill="#16A34A" stroke="#3E322C" strokeWidth="2" />
        <polygon points="64,20 56,36 48,34" fill="#16A34A" stroke="#3E322C" strokeWidth="2" />
        <ellipse cx="50" cy="58" rx="20" ry="24" fill="#FACC15" stroke="#3E322C" strokeWidth="2.5" />
        <path d="M36 46 L64 70 M64 46 L36 70" stroke="#CA8A04" strokeWidth="2" />
      </g>
    ),
  },
  柠檬: {
    bg: '#FEF9C3',
    render: () => (
      <g>
        <ellipse cx="50" cy="52" rx="28" ry="20" transform="rotate(-15 50 52)" fill="#FDE047" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="24" cy="58" r="4" fill="#FDE047" stroke="#3E322C" strokeWidth="2" />
        <circle cx="76" cy="46" r="4" fill="#FDE047" stroke="#3E322C" strokeWidth="2" />
      </g>
    ),
  },

  // === ĐỒ VẬT ===
  手机: {
    bg: '#CFE8FF',
    render: () => (
      <g>
        <rect x="32" y="18" width="36" height="64" rx="7" fill="#3E322C" />
        <rect x="36" y="24" width="28" height="48" rx="3" fill="#60A5FA" />
        <circle cx="50" cy="77" r="2.5" fill="#FFFFFF" />
      </g>
    ),
  },
  桌子: {
    bg: '#F3EBE1',
    render: () => (
      <g>
        <rect x="18" y="34" width="64" height="10" rx="3" fill="#D97706" stroke="#3E322C" strokeWidth="2.5" />
        <rect x="24" y="44" width="7" height="34" fill="#B45309" stroke="#3E322C" strokeWidth="2" />
        <rect x="69" y="44" width="7" height="34" fill="#B45309" stroke="#3E322C" strokeWidth="2" />
      </g>
    ),
  },
  椅子: {
    bg: '#F3EBE1',
    render: () => (
      <g>
        <rect x="32" y="20" width="36" height="28" rx="4" fill="#F59E0B" stroke="#3E322C" strokeWidth="2.5" />
        <rect x="28" y="48" width="44" height="8" rx="3" fill="#D97706" stroke="#3E322C" strokeWidth="2.5" />
        <line x1="34" y1="56" x2="34" y2="80" stroke="#3E322C" strokeWidth="4" strokeLinecap="round" />
        <line x1="66" y1="56" x2="66" y2="80" stroke="#3E322C" strokeWidth="4" strokeLinecap="round" />
      </g>
    ),
  },
  杯子: {
    bg: '#CFE8FF',
    render: () => (
      <g>
        <path d="M68 40 C80 40, 80 60, 68 60" fill="none" stroke="#3E322C" strokeWidth="4" />
        <rect x="28" y="32" width="40" height="44" rx="8" fill="#93C5FD" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="48" cy="32" rx="20" ry="5" fill="#EFF6FF" stroke="#3E322C" strokeWidth="2" />
      </g>
    ),
  },
  碗: {
    bg: '#FFE8D6',
    render: () => (
      <g>
        <path d="M20 42 C20 68, 34 74, 50 74 C66 74, 80 68, 80 42 Z" fill="#FCA5A5" stroke="#3E322C" strokeWidth="2.5" />
        <rect x="38" y="74" width="24" height="6" rx="2" fill="#EF4444" stroke="#3E322C" strokeWidth="2" />
      </g>
    ),
  },
  筷子: {
    bg: '#FFF3B0',
    render: () => (
      <g>
        <line x1="22" y1="76" x2="72" y2="20" stroke="#D97706" strokeWidth="5" strokeLinecap="round" />
        <line x1="34" y1="80" x2="80" y2="24" stroke="#B45309" strokeWidth="5" strokeLinecap="round" />
      </g>
    ),
  },
  雨伞: {
    bg: '#E9D8FD',
    render: () => (
      <g>
        <path d="M18 50 A32 28 0 0 1 82 50 Z" fill="#A855F7" stroke="#3E322C" strokeWidth="2.5" />
        <path d="M50 50 L50 74 C50 82, 40 82, 40 75" fill="none" stroke="#3E322C" strokeWidth="3.5" strokeLinecap="round" />
      </g>
    ),
  },
  钥匙: {
    bg: '#FFF3B0',
    render: () => (
      <g>
        <circle cx="34" cy="50" r="14" fill="#FBBF24" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="34" cy="50" r="5" fill="#FFF3B0" stroke="#3E322C" strokeWidth="2" />
        <rect x="48" y="46" width="32" height="8" rx="3" fill="#FBBF24" stroke="#3E322C" strokeWidth="2.5" />
        <rect x="64" y="54" width="5" height="8" fill="#FBBF24" stroke="#3E322C" strokeWidth="2" />
        <rect x="73" y="54" width="5" height="10" fill="#FBBF24" stroke="#3E322C" strokeWidth="2" />
      </g>
    ),
  },
  眼镜: {
    bg: '#CFE8FF',
    render: () => (
      <g>
        <circle cx="32" cy="52" r="14" fill="#E0F2FE" stroke="#3E322C" strokeWidth="3" />
        <circle cx="68" cy="52" r="14" fill="#E0F2FE" stroke="#3E322C" strokeWidth="3" />
        <path d="M46 52 Q50 47 54 52" fill="none" stroke="#3E322C" strokeWidth="3" />
      </g>
    ),
  },
  手表: {
    bg: '#D8F3DC',
    render: () => (
      <g>
        <rect x="40" y="16" width="20" height="68" rx="5" fill="#52B788" stroke="#3E322C" strokeWidth="2.5" />
        <circle cx="50" cy="50" r="17" fill="#FFFFFF" stroke="#3E322C" strokeWidth="2.5" />
        <line x1="50" y1="50" x2="50" y2="39" stroke="#3E322C" strokeWidth="2.5" strokeLinecap="round" />
        <line x1="50" y1="50" x2="59" y2="50" stroke="#EF4444" strokeWidth="2.2" strokeLinecap="round" />
      </g>
    ),
  },
  衣服: {
    bg: '#FFD6E0',
    render: () => (
      <g>
        <path d="M36 24 L20 38 L28 48 L34 42 L34 78 L66 78 L66 42 L72 48 L80 38 L64 24 L56 30 Q50 34 44 30 Z" fill="#FB7185" stroke="#3E322C" strokeWidth="2.5" strokeLinejoin="round" />
      </g>
    ),
  },
  裤子: {
    bg: '#CFE8FF',
    render: () => (
      <g>
        <path d="M30 22 L70 22 L74 78 L56 78 L50 48 L44 78 L26 78 Z" fill="#3B82F6" stroke="#3E322C" strokeWidth="2.5" strokeLinejoin="round" />
      </g>
    ),
  },
  鞋子: {
    bg: '#FFE8D6',
    render: () => (
      <g>
        <path d="M24 44 L44 44 L52 56 L76 58 C82 58, 82 70, 74 70 L24 70 Z" fill="#F97316" stroke="#3E322C" strokeWidth="2.5" strokeLinejoin="round" />
        <rect x="22" y="68" width="58" height="6" rx="3" fill="#FFFFFF" stroke="#3E322C" strokeWidth="2" />
      </g>
    ),
  },
  包: {
    bg: '#FFD6E0',
    render: () => (
      <g>
        <path d="M38 36 C38 22, 62 22, 62 36" fill="none" stroke="#3E322C" strokeWidth="3.5" />
        <rect x="24" y="36" width="52" height="40" rx="8" fill="#F472B6" stroke="#3E322C" strokeWidth="2.5" />
        <rect x="44" y="50" width="12" height="8" rx="2" fill="#FDE047" stroke="#3E322C" strokeWidth="2" />
      </g>
    ),
  },
  充电宝: {
    bg: '#D8F3DC',
    render: () => (
      <g>
        <rect x="30" y="24" width="40" height="56" rx="8" fill="#34D399" stroke="#3E322C" strokeWidth="2.5" />
        <polygon points="52,36 42,54 50,54 46,68 58,48 50,48" fill="#FEF08A" stroke="#3E322C" strokeWidth="1.8" />
      </g>
    ),
  },
  耳机: {
    bg: '#E9D8FD',
    render: () => (
      <g>
        <path d="M24 54 A26 26 0 0 1 76 54" fill="none" stroke="#3E322C" strokeWidth="4.5" strokeLinecap="round" />
        <rect x="18" y="48" width="12" height="24" rx="6" fill="#A855F7" stroke="#3E322C" strokeWidth="2.5" />
        <rect x="70" y="48" width="12" height="24" rx="6" fill="#A855F7" stroke="#3E322C" strokeWidth="2.5" />
      </g>
    ),
  },

  // === MÓN ĂN ===
  包子: {
    bg: '#FFF3B0',
    render: () => (
      <g>
        <path d="M22 64 C20 38, 38 26, 50 26 C62 26, 80 38, 78 64 C78 72, 22 72, 22 64 Z" fill="#FFFDF5" stroke="#3E322C" strokeWidth="2.5" />
        <path d="M44 27 Q50 36 56 27 M38 30 Q48 38 50 32 M62 30 Q52 38 50 32" fill="none" stroke="#D4C0A8" strokeWidth="2" strokeLinecap="round" />
      </g>
    ),
  },
  饺子: {
    bg: '#FFE8D6',
    render: () => (
      <g>
        <path d="M20 56 C26 32, 74 32, 80 56 C74 72, 26 72, 20 56 Z" fill="#FEF3C7" stroke="#3E322C" strokeWidth="2.5" />
        <path d="M26 48 Q38 40 50 44 Q62 40 74 48" fill="none" stroke="#D97706" strokeWidth="2" />
      </g>
    ),
  },
  馒头: {
    bg: '#F3EBE1',
    render: () => (
      <g>
        <path d="M24 66 C22 40, 36 30, 50 30 C64 30, 78 40, 76 66 Z" fill="#FFFBF0" stroke="#3E322C" strokeWidth="2.5" />
      </g>
    ),
  },
  面条: {
    bg: '#FFE8D6',
    render: () => (
      <g>
        <path d="M22 50 C22 72, 34 78, 50 78 C66 78, 78 72, 78 50 Z" fill="#F97316" stroke="#3E322C" strokeWidth="2.5" />
        <path d="M30 48 Q38 32 46 48 M44 48 Q52 30 60 48 M58 48 Q66 32 72 48" fill="none" stroke="#FDE047" strokeWidth="4" strokeLinecap="round" />
        <line x1="56" y1="22" x2="78" y2="34" stroke="#78350F" strokeWidth="3.5" strokeLinecap="round" />
      </g>
    ),
  },
  米饭: {
    bg: '#CFE8FF',
    render: () => (
      <g>
        <path d="M24 48 C24 30, 76 30, 76 48 Z" fill="#FFFFFF" stroke="#3E322C" strokeWidth="2.5" />
        <path d="M20 48 C20 72, 34 78, 50 78 C66 78, 80 72, 80 48 Z" fill="#60A5FA" stroke="#3E322C" strokeWidth="2.5" />
      </g>
    ),
  },
  鸡蛋: {
    bg: '#FFF3B0',
    render: () => (
      <g>
        <ellipse cx="50" cy="52" rx="22" ry="28" fill="#FDE68A" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="42" cy="42" rx="4" ry="8" transform="rotate(-15 42 42)" fill="#FFFFFF" opacity="0.65" />
      </g>
    ),
  },
  牛奶: {
    bg: '#E0F2FE',
    render: () => (
      <g>
        <polygon points="34,34 50,20 66,34" fill="#93C5FD" stroke="#3E322C" strokeWidth="2.5" strokeLinejoin="round" />
        <rect x="34" y="34" width="32" height="44" rx="3" fill="#FFFFFF" stroke="#3E322C" strokeWidth="2.5" />
        <rect x="34" y="50" width="32" height="14" fill="#60A5FA" />
      </g>
    ),
  },
  茶: {
    bg: '#D8F3DC',
    render: () => (
      <g>
        <rect x="28" y="36" width="44" height="38" rx="10" fill="#86EFAC" stroke="#3E322C" strokeWidth="2.5" />
        <ellipse cx="50" cy="36" rx="22" ry="5" fill="#22C55E" stroke="#3E322C" strokeWidth="2" />
        <path d="M40 24 Q44 18 40 14 M54 24 Q58 18 54 14" fill="none" stroke="#6B7280" strokeWidth="2.2" strokeLinecap="round" />
      </g>
    ),
  },
};

export function hasVocabIcon(hanzi: string): boolean {
  return Boolean(VOCAB_SVG_MAP[hanzi.trim()]);
}

interface VocabIllustrationProps {
  hanzi: string;
  className?: string;
}

export const VocabIllustration: React.FC<VocabIllustrationProps> = ({
  hanzi,
  className = 'w-36 h-36',
}) => {
  const spec = VOCAB_SVG_MAP[hanzi.trim()];
  if (!spec) return null;

  return (
    <div
      style={{ backgroundColor: spec.bg }}
      className={`${className} rounded-3xl border-2 border-[#EDE2D3] flex items-center justify-center p-2 shadow-2xs select-none`}
    >
      <svg viewBox="0 0 100 100" className="w-full h-full">
        {spec.render()}
      </svg>
    </div>
  );
};
