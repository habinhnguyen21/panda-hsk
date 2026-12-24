export type ToneNumber = 1 | 2 | 3 | 4 | 5;

const TONE_MARKS: Record<string, ToneNumber> = {
  ā: 1, ē: 1, ī: 1, ō: 1, ū: 1, ǖ: 1, Ā: 1, Ē: 1, Ī: 1, Ō: 1, Ū: 1, Ǖ: 1,
  á: 2, é: 2, í: 2, ó: 2, ú: 2, ǘ: 2, Á: 2, É: 2, Í: 2, Ó: 2, Ú: 2, Ǘ: 2,
  ǎ: 3, ě: 3, ǐ: 3, ǒ: 3, ǔ: 3, ǚ: 3, Ǎ: 3, Ě: 3, Ǐ: 3, Ǒ: 3, Ǔ: 3, Ǚ: 3,
  à: 4, è: 4, ì: 4, ò: 4, ù: 4, ǜ: 4, À: 4, È: 4, Ì: 4, Ò: 4, Ù: 4, Ǜ: 4,
};

export function getToneNumber(syllable: string): ToneNumber {
  for (const ch of syllable) {
    if (TONE_MARKS[ch]) return TONE_MARKS[ch];
  }
  const m = syllable.match(/([1-5])$/);
  if (m) return Number(m[1]) as ToneNumber;
  return 5;
}

export function getToneColorClass(tone: ToneNumber): string {
  switch (tone) {
    case 1:
      return 'text-[#2B7DE9]'; // Thanh 1: xanh dương
    case 2:
      return 'text-[#2E9E5B]'; // Thanh 2: xanh lá
    case 3:
      return 'text-[#D97706]'; // Thanh 3: cam / vàng đậm
    case 4:
      return 'text-[#E11D48]'; // Thanh 4: đỏ / hồng đậm
    case 5:
    default:
      return 'text-[#8C827A]'; // Thanh nhẹ: xám
  }
}
