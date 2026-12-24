export function normalizeViName(raw: string): string {
  return raw
    .normalize('NFC')
    .trim()
    .replace(/\s+/g, ' ')
    .toLowerCase();
}

export function normalizeBirthDate(raw: string): string {
  const s = raw.trim();
  if (/^\d{4}-\d{2}-\d{2}$/.test(s)) {
    return s;
  }
  const dmy = s.match(/^(\d{1,2})[\/\-](\d{1,2})[\/\-](\d{4})$/);
  if (dmy) {
    const dd = dmy[1].padStart(2, '0');
    const mm = dmy[2].padStart(2, '0');
    const yyyy = dmy[3];
    return `${yyyy}-${mm}-${dd}`;
  }
  return s;
}

export function checkIsVipOanh(
  rawName: string,
  rawBirthDate: string
): {
  rawName: string;
  normalizedName: string;
  rawBirthDate: string;
  normalizedDate: string;
  isVip: boolean;
} {
  const normalizedName = normalizeViName(rawName);
  const noAccent = normalizedName
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/đ/g, 'd');
  const normalizedDate = normalizeBirthDate(rawBirthDate);
  const isVip =
    (normalizedName === 'lâm oanh' || noAccent === 'lam oanh') &&
    normalizedDate === '2003-09-15';
  return {
    rawName,
    normalizedName,
    rawBirthDate,
    normalizedDate,
    isVip,
  };
}
