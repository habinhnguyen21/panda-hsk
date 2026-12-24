import type { LevelProgressState } from '../types';

export function isTest3ReadyForLevel(
  prog: LevelProgressState | undefined,
  level: string
): boolean {
  if (!prog) return false;
  const needPicture = ['1', '2', '3'].includes(level);
  return (
    prog.test2_passed &&
    (prog.test3_unlocked_by_vocab ?? true) &&
    (prog.sprint_passed ?? false) &&
    (prog.dictation_passed ?? false) &&
    (prog.measure_quiz_passed ?? false) &&
    (!needPicture || (prog.picture_quiz_passed ?? false))
  );
}

export function nextHskLevelLabel(level: string): string {
  switch (level) {
    case '1':
      return 'HSK 2';
    case '2':
      return 'HSK 3';
    case '3':
      return 'HSK 4';
    case '4':
      return 'HSK 5';
    case '5':
      return 'HSK 6';
    case '6':
      return 'HSK 7–9';
    default:
      return 'cấp tiếp theo';
  }
}
