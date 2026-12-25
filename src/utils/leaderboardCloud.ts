import {
  getLeaderboardSyncPayload,
  getWeeklyLeaderboard,
} from '../api/tauri';
import type {
  WeeklyLeaderboardEntry,
  WeeklyLeaderboardResponse,
} from '../types';

export interface CloudLeaderboardResult {
  response: WeeklyLeaderboardResponse;
  isCloud: boolean;
  apiUrl: string;
  groupCode: string;
  top1: WeeklyLeaderboardEntry | null;
  bottom1: WeeklyLeaderboardEntry | null;
}

const DEFAULT_LEADERBOARD_API_URL =
  'https://panda-hsk-leaderboard.habinhnguyen21.workers.dev';

function resolveApiUrl(dbUrl: string): string {
  const cleanDb = (dbUrl || '').trim().replace(/\/+$/, '');
  if (cleanDb) return cleanDb;
  const envUrl = (
    (import.meta.env?.VITE_LEADERBOARD_API_URL as string | undefined) || ''
  )
    .trim()
    .replace(/\/+$/, '');
  return envUrl || DEFAULT_LEADERBOARD_API_URL;
}

async function fetchWithTimeout(
  url: string,
  init?: RequestInit,
  timeoutMs = 4500
): Promise<Response> {
  const ctrl = new AbortController();
  const timer = setTimeout(() => ctrl.abort(), timeoutMs);
  try {
    return await fetch(url, { ...init, signal: ctrl.signal });
  } finally {
    clearTimeout(timer);
  }
}

export async function syncAndFetchCloudLeaderboard(
  weekKey?: string
): Promise<CloudLeaderboardResult> {
  const [offlineRes, payload] = await Promise.all([
    getWeeklyLeaderboard(weekKey),
    getLeaderboardSyncPayload(weekKey),
  ]);

  const apiUrl = resolveApiUrl(payload.api_url);
  const groupCode = payload.group_code || 'global';

  if (apiUrl) {
    try {
      await fetchWithTimeout(`${apiUrl}/leaderboard/sync`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          week_key: payload.week_key,
          group_code: groupCode,
          user_id: payload.user_id,
          member_name: payload.member_name,
          words_reviewed: payload.words_reviewed,
          lessons_completed: payload.lessons_completed,
          typing_accuracy: payload.typing_accuracy,
          streak_days: payload.streak_days,
          score: payload.score,
          hsk_level: payload.hsk_level || '1',
        }),
      });

      const listRes = await fetchWithTimeout(
        `${apiUrl}/leaderboard?week=${encodeURIComponent(
          payload.week_key
        )}&group=${encodeURIComponent(groupCode)}&user_id=${encodeURIComponent(
          payload.user_id
        )}`
      );

      if (listRes.ok) {
        const json = (await listRes.json()) as {
          entries?: WeeklyLeaderboardEntry[];
          top1?: WeeklyLeaderboardEntry | null;
          bottom1?: WeeklyLeaderboardEntry | null;
        };
        const entries = Array.isArray(json.entries)
          ? json.entries
          : offlineRes.entries;
        return {
          response: {
            ...offlineRes,
            entries,
          },
          isCloud: true,
          apiUrl,
          groupCode,
          top1: json.top1 ?? (entries.length > 0 ? entries[0] : null),
          bottom1:
            json.bottom1 ??
            (entries.length >= 2 ? entries[entries.length - 1] : null),
        };
      }
    } catch {
      // Silent fallback to offline SQLite leaderboard
    }
  }

  const entries = offlineRes.entries;
  return {
    response: offlineRes,
    isCloud: false,
    apiUrl,
    groupCode,
    top1: entries.length > 0 ? entries[0] : null,
    bottom1: entries.length >= 2 ? entries[entries.length - 1] : null,
  };
}

export async function syncCurrentWeekQuietly(): Promise<void> {
  try {
    const payload = await getLeaderboardSyncPayload();
    const apiUrl = resolveApiUrl(payload.api_url);
    if (!apiUrl) return;
    // Sync current week using current_week_key
    const curPayload = await getLeaderboardSyncPayload(payload.current_week_key);
    await fetchWithTimeout(`${apiUrl}/leaderboard/sync`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        week_key: curPayload.week_key,
        group_code: curPayload.group_code || 'global',
        user_id: curPayload.user_id,
        member_name: curPayload.member_name,
        words_reviewed: curPayload.words_reviewed,
        lessons_completed: curPayload.lessons_completed,
        typing_accuracy: curPayload.typing_accuracy,
        streak_days: curPayload.streak_days,
        score: curPayload.score,
        hsk_level: curPayload.hsk_level || '1',
      }),
    });
  } catch {
    // Ignore offline/network errors
  }
}
