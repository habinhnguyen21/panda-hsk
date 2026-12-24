import type { WordWithSrs } from '../types';
import { getToneNumber } from './pinyin';

/**
 * Phát hiện nhanh các quy tắc biến điệu (不, 一, hai thanh 3 liền nhau) hoặc thanh nhẹ
 * để hiển thị ghi chú phát âm ngắn gọn trong khối "Cách dùng".
 */
export function getPronunciationNotes(word: WordWithSrs): string[] {
  const notes: string[] = [];
  const hanzi = word.hanzi || '';
  const syllables = (word.pinyin || '')
    .trim()
    .split(/\s+/)
    .filter(Boolean);
  const tones = syllables.map(getToneNumber);

  if (hanzi.includes('不')) {
    notes.push(
      'Biến điệu 不: Pinyin hiển thị thanh gốc (bù); khi đứng trước âm tiết thanh 4 đọc thành thanh 2 (bú).'
    );
  }

  if (hanzi.includes('一')) {
    notes.push(
      'Biến điệu 一: Pinyin hiển thị thanh gốc (yī); khi ghép câu đọc thành yí (thanh 2) trước thanh 4 và yì (thanh 4) trước thanh 1, 2, 3.'
    );
  }

  let hasConsecutiveTone3 = false;
  for (let i = 0; i < tones.length - 1; i++) {
    if (tones[i] === 3 && tones[i + 1] === 3) {
      hasConsecutiveTone3 = true;
      break;
    }
  }
  if (hasConsecutiveTone3) {
    notes.push(
      'Biến điệu hai thanh 3: Pinyin hiển thị thanh gốc; khi đọc liền âm tiết đầu chuyển sang thanh 2.'
    );
  }

  const hasNeutralTone =
    (word.pinyin_tone_num || '').includes('5') || tones.some((t) => t === 5);
  if (hasNeutralTone && syllables.length > 1) {
    notes.push(
      'Thanh nhẹ: âm tiết không dấu (thanh 5) đọc ngắn, nhẹ và lướt nhanh theo âm tiết trước.'
    );
  }

  return notes;
}
