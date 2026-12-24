export interface ZhToViGrade {
  level: 'good' | 'close' | 'review';
  label: string;
  scorePercent: number;
  matchedKeywords: string[];
}

export interface ZhCharDiff {
  char: string;
  matched: boolean;
}

export interface ViToZhGrade {
  containsTargetWord: boolean;
  isExact: boolean;
  scorePercent: number;
  diffs: ZhCharDiff[];
}

const VI_STOP_WORDS = new Set([
  'tôi', 'bạn', 'anh', 'chị', 'em', 'cô', 'chú', 'ông', 'bà', 'nó', 'họ',
  'của', 'là', 'và', 'có', 'một', 'những', 'các', 'cái', 'con', 'chiếc',
  'này', 'đó', 'kia', 'ấy', 'ở', 'tại', 'trong', 'ngoài', 'trên', 'dưới',
  'với', 'cho', 'đến', 'từ', 'rất', 'quá', 'lắm', 'đã', 'đang', 'sẽ',
  'thì', 'mà', 'nên', 'vì', 'do', 'nếu', 'rằng', 'nhưng', 'vẫn', 'cũng',
  'được', 'bị', 'làm', 'người', 'hôm', 'nay', 'ngày',
]);

function normalizeViTokens(text: string): string[] {
  return text
    .toLowerCase()
    .replace(/[.,!?;:"'()\[\]{}\-–—/\\]/g, ' ')
    .split(/\s+/)
    .map((t) => t.trim())
    .filter((t) => t.length > 0 && !VI_STOP_WORDS.has(t));
}

export function gradeZhToVi(
  userInput: string,
  meaningVi: string,
  exampleVi: string
): ZhToViGrade {
  const cleanUser = userInput.toLowerCase().trim();
  if (!cleanUser) {
    return {
      level: 'review',
      label: 'Cần xem lại',
      scorePercent: 0,
      matchedKeywords: [],
    };
  }

  // Lấy từ khóa cốt lõi từ nghĩa từ mới + các từ nội dung trong câu ví dụ
  const meaningParts = meaningVi
    .split(/[;,]/)
    .map((p) => p.trim().toLowerCase())
    .filter(Boolean);
  const refTokens = Array.from(new Set(normalizeViTokens(exampleVi)));
  const userTokens = new Set(normalizeViTokens(cleanUser));

  const matchedKeywords: string[] = [];
  for (const tok of refTokens) {
    if (userTokens.has(tok)) {
      matchedKeywords.push(tok);
    }
  }

  const meaningHit = meaningParts.some((m) => cleanUser.includes(m));
  const tokenRatio =
    refTokens.length > 0 ? matchedKeywords.length / refTokens.length : 0;
  const combinedScore = Math.min(
    100,
    Math.round((meaningHit ? 0.35 + tokenRatio * 0.65 : tokenRatio) * 100)
  );

  if (combinedScore >= 60) {
    return {
      level: 'good',
      label: 'Khớp tốt',
      scorePercent: combinedScore,
      matchedKeywords,
    };
  }
  if (combinedScore >= 30 || meaningHit) {
    return {
      level: 'close',
      label: 'Gần đúng',
      scorePercent: Math.max(combinedScore, 35),
      matchedKeywords,
    };
  }
  return {
    level: 'review',
    label: 'Cần xem lại',
    scorePercent: combinedScore,
    matchedKeywords,
  };
}

function stripZhPunct(text: string): string {
  return text
    .trim()
    .replace(/[。？！，、；：“”‘’（）《》〈〉【】.,!?;:"'()\s]/g, '');
}

export function gradeViToZh(
  userInput: string,
  targetHanzi: string,
  exampleZh: string
): ViToZhGrade {
  const cleanUser = stripZhPunct(userInput);
  const cleanRef = stripZhPunct(exampleZh);
  const cleanTarget = stripZhPunct(targetHanzi);

  const containsTargetWord = cleanTarget
    ? cleanUser.includes(cleanTarget)
    : true;
  const isExact = cleanUser.length > 0 && cleanUser === cleanRef;

  const userChars = Array.from(cleanUser);
  const refChars = Array.from(cleanRef);
  const refSet = new Set(refChars);

  // So khớp từng ký tự Hán: xanh nếu đúng vị trí hoặc xuất hiện đúng ngữ cảnh, đỏ nếu lệch/thiếu
  const diffs: ZhCharDiff[] = userChars.map((ch, idx) => ({
    char: ch,
    matched: refChars[idx] === ch || refSet.has(ch),
  }));

  const matchedCount = diffs.filter((d) => d.matched).length;
  const denom = Math.max(refChars.length, userChars.length, 1);
  const scorePercent = Math.round((matchedCount / denom) * 100);

  return {
    containsTargetWord,
    isExact,
    scorePercent,
    diffs,
  };
}
