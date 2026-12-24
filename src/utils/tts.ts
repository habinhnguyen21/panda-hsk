import { getOrFetchTts, readCachedAudio } from '../api/tauri';
import pronunciationOverrides from '../data/pronunciation_overrides.json';
import type { AudioPayload } from '../types';

const OVERRIDE_MAP = pronunciationOverrides as Record<string, string>;

export interface PlayAudioResult {
  sourceUsed: 'audio_cache' | 'tts_cache' | 'speech_synthesis' | 'unavailable';
  voiceName: string;
  warning?: string;
}

export interface WordAudioTarget {
  hanzi: string;
  pinyin?: string;
  pinyin_tone_num?: string;
  audio_word?: string;
}

export function getOverrideHanzi(
  hanzi: string,
  pinyinToneNum?: string | null
): string | null {
  const cleanHz = (hanzi || '').trim();
  const pyNorm = (pinyinToneNum || '').trim().toLowerCase().replace(/\s+/g, '');
  if (!cleanHz || !pyNorm) return null;
  return OVERRIDE_MAP[`${cleanHz}|${pyNorm}`] ?? null;
}

let activeAudio: HTMLAudioElement | null = null;
let activeObjectUrl: string | null = null;

function cleanupActiveAudio(): void {
  if (activeAudio) {
    activeAudio.pause();
    activeAudio = null;
  }
  if (activeObjectUrl) {
    URL.revokeObjectURL(activeObjectUrl);
    activeObjectUrl = null;
  }
}

async function getZhVoice(): Promise<SpeechSynthesisVoice | undefined> {
  if (typeof window === 'undefined' || !('speechSynthesis' in window)) {
    return undefined;
  }
  let voices = window.speechSynthesis.getVoices();
  if (voices.length === 0) {
    await new Promise<void>((resolve) => {
      const timer = setTimeout(resolve, 250);
      const onChanged = () => {
        clearTimeout(timer);
        window.speechSynthesis.removeEventListener('voiceschanged', onChanged);
        resolve();
      };
      window.speechSynthesis.addEventListener('voiceschanged', onChanged);
    });
    voices = window.speechSynthesis.getVoices();
  }
  return (
    voices.find((v) => v.lang.toLowerCase().startsWith('zh-cn')) ||
    voices.find((v) => v.lang.toLowerCase().startsWith('zh'))
  );
}

async function playPayload(
  payload: AudioPayload,
  playbackRate = 1.0
): Promise<void> {
  cleanupActiveAudio();
  const mime = payload.mime || 'audio/mpeg';
  const u8 = new Uint8Array(payload.bytes);
  const blob = new Blob([u8], { type: mime });
  const url = URL.createObjectURL(blob);
  activeObjectUrl = url;
  const audio = new Audio(url);
  audio.playbackRate = playbackRate;
  audio.preservesPitch = true;
  (audio as unknown as { webkitPreservesPitch?: boolean }).webkitPreservesPitch = true;
  activeAudio = audio;
  audio.onended = cleanupActiveAudio;
  audio.onerror = cleanupActiveAudio;
  try {
    await audio.play();
  } catch (blobErr) {
    console.warn('[AUDIO] Blob playback failed, retrying with data URI:', blobErr);
    cleanupActiveAudio();
    let binary = '';
    const chunkSize = 0x8000;
    for (let i = 0; i < u8.length; i += chunkSize) {
      binary += String.fromCharCode(...u8.subarray(i, i + chunkSize));
    }
    const dataUrl = `data:${mime};base64,${btoa(binary)}`;
    const fallbackAudio = new Audio(dataUrl);
    fallbackAudio.playbackRate = playbackRate;
    fallbackAudio.preservesPitch = true;
    (fallbackAudio as unknown as { webkitPreservesPitch?: boolean }).webkitPreservesPitch = true;
    activeAudio = fallbackAudio;
    fallbackAudio.onended = cleanupActiveAudio;
    fallbackAudio.onerror = cleanupActiveAudio;
    await fallbackAudio.play();
  }
}

/**
 * Ưu tiên 1: phát file cục bộ từ AppData/audio_cache/ (nếu có).
 * Ưu tiên 2: phát từ AppData/audio_cache/tts/ (tự tải & lưu cache offline khi có mạng).
 * Ưu tiên 3 (fallback): dùng window.speechSynthesis CHỈ KHI có giọng zh-CN / zh.
 */
export async function playAudio(
  relativePath: string | undefined | null,
  fallbackText: string,
  playbackRate = 1.0
): Promise<PlayAudioResult> {
  const cleanRel = (relativePath || '').trim();
  const cleanText = fallbackText.trim();

  if (cleanRel) {
    try {
      const payload = await readCachedAudio(cleanRel);
      if (payload && payload.bytes.length > 0) {
        await playPayload(payload, playbackRate);
        return { sourceUsed: 'audio_cache', voiceName: cleanRel };
      }
    } catch (err) {
      console.error('[AUDIO ERROR] readCachedAudio/playPayload failed:', err);
    }
  }

  if (cleanText) {
    let ttsPayload: AudioPayload | null = null;
    try {
      ttsPayload = await getOrFetchTts(cleanText);
    } catch (err) {
      console.error('[AUDIO ERROR] getOrFetchTts failed:', err);
    }

    if (ttsPayload && ttsPayload.bytes.length > 0) {
      try {
        await playPayload(ttsPayload, playbackRate);
        return { sourceUsed: 'tts_cache', voiceName: 'zh-CN (TTS Cache)' };
      } catch (err) {
        console.error('[AUDIO ERROR] TTS playPayload failed:', err);
      }
    }

    const zhVoice = await getZhVoice();
    if (!zhVoice) {
      return {
        sourceUsed: 'unavailable',
        voiceName: 'none',
        warning:
          'Máy chưa cài giọng đọc tiếng Trung (zh-CN) trong Windows và không tải được TTS online. Vui lòng kiểm tra mạng hoặc nạp gói audio trong Cài đặt.',
      };
    }

    cleanupActiveAudio();
    window.speechSynthesis.cancel();
    const utter = new SpeechSynthesisUtterance(cleanText);
    utter.voice = zhVoice;
    utter.lang = zhVoice.lang || 'zh-CN';
    utter.rate = Math.max(0.5, Math.min(2.0, playbackRate));
    utter.pitch = 1.0;
    window.speechSynthesis.speak(utter);

    return {
      sourceUsed: 'speech_synthesis',
      voiceName: `${zhVoice.name} (${zhVoice.lang})`,
    };
  }

  return {
    sourceUsed: 'unavailable',
    voiceName: 'none',
    warning: 'Không có nội dung chữ Hán để phát âm.',
  };
}

/**
 * Phát âm từ vựng/âm tiết với cơ chế OVERRIDE chữ đa âm:
 * - Ưu tiên 1: phát file audio_cache/ nếu có.
 * - Ưu tiên 2: kiểm tra `pronunciation_overrides.json` theo `hanzi|pinyin_tone_num`
 *   để truyền chữ đồng âm chuẩn vào TTS/speechSynthesis (giữ nguyên chữ gốc trên UI).
 */
export async function playWordAudio(word: WordAudioTarget): Promise<PlayAudioResult> {
  const overrideHanzi = getOverrideHanzi(word.hanzi, word.pinyin_tone_num);
  const textSentToTTS = overrideHanzi ?? word.hanzi;
  const res = await playAudio(word.audio_word, textSentToTTS);
  if (res.sourceUsed === 'unavailable' && res.warning && typeof window !== 'undefined') {
    window.dispatchEvent(
      new CustomEvent('panda-audio-warning', { detail: res.warning })
    );
  }
  return res;
}

export function speakZh(text: string, audioPath?: string): void {
  void playAudio(audioPath, text).then((res) => {
    if (res.sourceUsed === 'unavailable' && res.warning && typeof window !== 'undefined') {
      window.dispatchEvent(
        new CustomEvent('panda-audio-warning', { detail: res.warning })
      );
    }
  });
}
