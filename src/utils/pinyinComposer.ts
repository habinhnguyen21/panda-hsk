import { PINYIN_TO_HANZI } from '../data/pinyinHanziMap';
import type { ToneNumber } from './pinyin';

export const INITIALS: { value: string; label: string }[] = [
  { value: '', label: '∅ (Không)' },
  { value: 'b', label: 'b' },
  { value: 'p', label: 'p' },
  { value: 'm', label: 'm' },
  { value: 'f', label: 'f' },
  { value: 'd', label: 'd' },
  { value: 't', label: 't' },
  { value: 'n', label: 'n' },
  { value: 'l', label: 'l' },
  { value: 'g', label: 'g' },
  { value: 'k', label: 'k' },
  { value: 'h', label: 'h' },
  { value: 'j', label: 'j' },
  { value: 'q', label: 'q' },
  { value: 'x', label: 'x' },
  { value: 'zh', label: 'zh' },
  { value: 'ch', label: 'ch' },
  { value: 'sh', label: 'sh' },
  { value: 'r', label: 'r' },
  { value: 'z', label: 'z' },
  { value: 'c', label: 'c' },
  { value: 's', label: 's' },
];

export const FINALS: string[] = [
  'a', 'o', 'e', 'i', 'u', 'ü',
  'ai', 'ei', 'ao', 'ou',
  'an', 'en', 'ang', 'eng', 'ong', 'er',
  'ia', 'ie', 'iao', 'iou', 'ian', 'in', 'iang', 'ing', 'iong',
  'ua', 'uo', 'uai', 'uei', 'uan', 'uen', 'uang', 'ueng',
  'üe', 'üan', 'ün',
];

// ~405 âm tiết Pinyin chuẩn tiếng Trung phổ thông (dùng v cho ü khi cần phân biệt nǚ/lǜ)
const STANDARD_SYLLABLES_LIST = [
  'a','ai','an','ang','ao','ba','bai','ban','bang','bao','bei','ben','beng','bi','bian','biao','bie','bin','bing','bo','bu',
  'ca','cai','can','cang','cao','ce','cen','ceng','cha','chai','chan','chang','chao','che','chen','cheng','chi','chong','chou','chu','chua','chuai','chuan','chuang','chui','chun','chuo','ci','cong','cou','cu','cuan','cui','cun','cuo',
  'da','dai','dan','dang','dao','de','dei','den','deng','di','dia','dian','diao','die','ding','diu','dong','dou','du','duan','dui','dun','duo',
  'e','ei','en','eng','er','fa','fan','fang','fei','fen','feng','fo','fou','fu',
  'ga','gai','gan','gang','gao','ge','gei','gen','geng','gong','gou','gu','gua','guai','guan','guang','gui','gun','guo',
  'ha','hai','han','hang','hao','he','hei','hen','heng','hong','hou','hu','hua','huai','huan','huang','hui','hun','huo',
  'ji','jia','jian','jiang','jiao','jie','jin','jing','jiong','jiu','ju','juan','jue','jun',
  'ka','kai','kan','kang','kao','ke','ken','keng','kong','kou','ku','kua','kuai','kuan','kuang','kui','kun','kuo',
  'la','lai','lan','lang','lao','le','lei','leng','li','lia','lian','liang','liao','lie','lin','ling','liu','lo','long','lou','lu','luan','lun','luo','lv','lve',
  'ma','mai','man','mang','mao','me','mei','men','meng','mi','mian','miao','mie','min','ming','miu','mo','mou','mu',
  'na','nai','nan','nang','nao','ne','nei','nen','neng','ni','nian','niang','niao','nie','nin','ning','niu','nong','nou','nu','nuan','nuo','nv','nve',
  'o','ou','pa','pai','pan','pang','pao','pei','pen','peng','pi','pian','piao','pie','pin','ping','po','pou','pu',
  'qi','qia','qian','qiang','qiao','qie','qin','qing','qiong','qiu','qu','quan','que','qun',
  'ran','rang','rao','re','ren','reng','ri','rong','rou','ru','rua','ruan','rui','run','ruo',
  'sa','sai','san','sang','sao','se','sen','seng','sha','shai','shan','shang','shao','she','shei','shen','sheng','shi','shou','shu','shua','shuai','shuan','shuang','shui','shun','shuo','si','song','sou','su','suan','sui','sun','suo',
  'ta','tai','tan','tang','tao','te','teng','ti','tian','tiao','tie','ting','tong','tou','tu','tuan','tui','tun','tuo',
  'wa','wai','wan','wang','wei','wen','weng','wo','wu',
  'xi','xia','xian','xiang','xiao','xie','xin','xing','xiong','xiu','xu','xuan','xue','xun',
  'ya','yan','yang','yao','ye','yi','yin','ying','yo','yong','you','yu','yuan','yue','yun',
  'za','zai','zan','zang','zao','ze','zei','zen','zeng','zha','zhai','zhan','zhang','zhao','zhe','zhei','zhen','zheng','zhi','zhong','zhou','zhu','zhua','zhuai','zhuan','zhuang','zhui','zhun','zhuo','zi','zong','zou','zu','zuan','zui','zun','zuo',
];

export const VALID_PINYIN_SYLLABLES = new Set<string>(STANDARD_SYLLABLES_LIST);

const VOWEL_TONES: Record<string, [string, string, string, string, string]> = {
  a: ['ā', 'á', 'ǎ', 'à', 'a'],
  o: ['ō', 'ó', 'ǒ', 'ò', 'o'],
  e: ['ē', 'é', 'ě', 'è', 'e'],
  i: ['ī', 'í', 'ǐ', 'ì', 'i'],
  u: ['ū', 'ú', 'ǔ', 'ù', 'u'],
  ü: ['ǖ', 'ǘ', 'ǚ', 'ǜ', 'ü'],
};

const ZERO_INITIAL_I: Record<string, string> = {
  i: 'yi',
  in: 'yin',
  ing: 'ying',
  ia: 'ya',
  ie: 'ye',
  iao: 'yao',
  iou: 'you',
  ian: 'yan',
  iang: 'yang',
  iong: 'yong',
};

const ZERO_INITIAL_U: Record<string, string> = {
  u: 'wu',
  ua: 'wa',
  uo: 'wo',
  uai: 'wai',
  uei: 'wei',
  uan: 'wan',
  uen: 'wen',
  uang: 'wang',
  ueng: 'weng',
};

const ZERO_INITIAL_U_UMLAUT: Record<string, string> = {
  'ü': 'yu',
  'üe': 'yue',
  'üan': 'yuan',
  'ün': 'yun',
};

function applyToneMark(syllable: string, tone: ToneNumber): string {
  if (tone === 5) return syllable;
  const idx = tone - 1;

  // 1. Ưu tiên a -> o -> e
  for (const v of ['a', 'o', 'e']) {
    const pos = syllable.indexOf(v);
    if (pos !== -1) {
      return (
        syllable.slice(0, pos) +
        VOWEL_TONES[v][idx] +
        syllable.slice(pos + 1)
      );
    }
  }

  // 2. Nếu là iu hoặc ui, đặt dấu lên nguyên âm ĐỨNG SAU
  const iuPos = syllable.indexOf('iu');
  if (iuPos !== -1) {
    return (
      syllable.slice(0, iuPos + 1) +
      VOWEL_TONES.u[idx] +
      syllable.slice(iuPos + 2)
    );
  }
  const uiPos = syllable.indexOf('ui');
  if (uiPos !== -1) {
    return (
      syllable.slice(0, uiPos + 1) +
      VOWEL_TONES.i[idx] +
      syllable.slice(uiPos + 2)
    );
  }

  // 3. Trường hợp còn lại đặt lên nguyên âm duy nhất (i, u, ü)
  for (let i = 0; i < syllable.length; i++) {
    const ch = syllable[i];
    if (VOWEL_TONES[ch]) {
      return (
        syllable.slice(0, i) +
        VOWEL_TONES[ch][idx] +
        syllable.slice(i + 1)
      );
    }
  }

  return syllable;
}

export interface ComposedPinyinResult {
  displayPinyin: string;
  plainSyllable: string;
  lookupKey: string;
  hanzi: string | null;
  isValidSyllable: boolean;
  hasAudioHanzi: boolean;
  ruleNotes: string[];
}

export function composePinyin(
  initial: string,
  final: string,
  tone: ToneNumber
): ComposedPinyinResult {
  const init = initial.trim().toLowerCase();
  let fin = final.trim().toLowerCase();
  const ruleNotes: string[] = [];

  if (!fin) {
    return {
      displayPinyin: '',
      plainSyllable: '',
      lookupKey: '',
      hanzi: null,
      isValidSyllable: false,
      hasAudioHanzi: false,
      ruleNotes: ['Vận mẫu là bắt buộc.'],
    };
  }

  let plainSyllable = '';

  if (init === '') {
    if (ZERO_INITIAL_I[fin]) {
      plainSyllable = ZERO_INITIAL_I[fin];
      ruleNotes.push(`Đứng riêng không thanh mẫu: ${fin} → ${plainSyllable}.`);
    } else if (ZERO_INITIAL_U[fin]) {
      plainSyllable = ZERO_INITIAL_U[fin];
      ruleNotes.push(`Đứng riêng không thanh mẫu: ${fin} → ${plainSyllable}.`);
    } else if (ZERO_INITIAL_U_UMLAUT[fin]) {
      plainSyllable = ZERO_INITIAL_U_UMLAUT[fin];
      ruleNotes.push(`Đứng riêng với ü: ${fin} → ${plainSyllable} (bỏ dấu hai chấm sau y).`);
    } else {
      plainSyllable = fin;
    }
  } else {
    // Rút gọn vận mẫu khi có thanh mẫu đứng trước
    if (fin === 'iou') {
      fin = 'iu';
      ruleNotes.push('Rút gọn vận mẫu khi có thanh mẫu: iou → iu.');
    } else if (fin === 'uei') {
      fin = 'ui';
      ruleNotes.push('Rút gọn vận mẫu khi có thanh mẫu: uei → ui.');
    } else if (fin === 'uen') {
      fin = 'un';
      ruleNotes.push('Rút gọn vận mẫu khi có thanh mẫu: uen → un.');
    }

    // Bỏ dấu hai chấm của ü sau j, q, x
    if ((init === 'j' || init === 'q' || init === 'x') && fin.includes('ü')) {
      const prevFin = fin;
      fin = fin.replace(/ü/g, 'u');
      ruleNotes.push(`Sau ${init}, bỏ dấu hai chấm của ü: ${init} + ${prevFin} → ${init}${fin}.`);
    } else if ((init === 'n' || init === 'l') && fin.includes('ü')) {
      ruleNotes.push(`Giữ nguyên dấu ü sau ${init} (${init}${fin}) để phân biệt với ${init}u.`);
    }

    plainSyllable = init + fin;
  }

  const normalizedForLookup = plainSyllable.replace(/ü/g, 'v');
  const isValidSyllable = VALID_PINYIN_SYLLABLES.has(normalizedForLookup);
  const displayPinyin = applyToneMark(plainSyllable, tone);
  const lookupKey = `${normalizedForLookup}${tone}`;
  const hanzi = isValidSyllable ? PINYIN_TO_HANZI[lookupKey] ?? null : null;

  return {
    displayPinyin,
    plainSyllable,
    lookupKey,
    hanzi,
    isValidSyllable,
    hasAudioHanzi: Boolean(hanzi),
    ruleNotes,
  };
}
