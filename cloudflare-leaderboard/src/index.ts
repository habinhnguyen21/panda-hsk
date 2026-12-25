export interface Env {
  DB: D1Database;
}

interface SyncPayload {
  week_key: string;
  group_code?: string;
  user_id: string;
  member_name: string;
  words_reviewed?: number;
  lessons_completed?: number;
  typing_accuracy?: number;
  streak_days?: number;
  score: number;
  hsk_level?: string;
}

const CORS_HEADERS: Record<string, string> = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type",
};

function jsonResponse(data: unknown, status = 200): Response {
  return new Response(JSON.stringify(data), {
    status,
    headers: {
      "Content-Type": "application/json; charset=utf-8",
      ...CORS_HEADERS,
    },
  });
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: CORS_HEADERS });
    }

    const url = new URL(request.url);

    if (url.pathname === "/health") {
      return jsonResponse({ ok: true, service: "panda-hsk-leaderboard" });
    }

    if (url.pathname === "/leaderboard/sync" && request.method === "POST") {
      try {
        const body = (await request.json()) as SyncPayload;
        const weekKey = (body.week_key || "").trim();
        const groupCode = (body.group_code || "global").trim() || "global";
        const userId = (body.user_id || "").trim();
        const memberName = (body.member_name || "").trim();

        if (!weekKey || !userId || !memberName) {
          return jsonResponse(
            { error: "Missing week_key, user_id, or member_name" },
            400
          );
        }

        const wordsReviewed = Math.max(0, Math.floor(body.words_reviewed ?? 0));
        const lessonsCompleted = Math.max(
          0,
          Math.floor(body.lessons_completed ?? 0)
        );
        const typingAccuracy = Math.max(
          0,
          Math.min(100, Number(body.typing_accuracy ?? 0))
        );
        const streakDays = Math.max(0, Math.floor(body.streak_days ?? 0));
        const score = Math.max(0, Math.floor(body.score ?? 0));
        const hskLevel = (body.hsk_level || "1").trim() || "1";
        const updatedAt = new Date().toISOString();

        await env.DB.prepare(
          `INSERT INTO weekly_scores
            (week_key, group_code, user_id, member_name, words_reviewed, lessons_completed, typing_accuracy, streak_days, score, hsk_level, updated_at)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
           ON CONFLICT(week_key, group_code, user_id) DO UPDATE SET
             member_name = excluded.member_name,
             words_reviewed = excluded.words_reviewed,
             lessons_completed = excluded.lessons_completed,
             typing_accuracy = excluded.typing_accuracy,
             streak_days = excluded.streak_days,
             score = excluded.score,
             hsk_level = excluded.hsk_level,
             updated_at = excluded.updated_at`
        )
          .bind(
            weekKey,
            groupCode,
            userId,
            memberName,
            wordsReviewed,
            lessonsCompleted,
            typingAccuracy,
            streakDays,
            score,
            hskLevel,
            updatedAt
          )
          .run();

        return jsonResponse({ ok: true, week_key: weekKey, group_code: groupCode });
      } catch (err) {
        return jsonResponse({ error: String(err) }, 500);
      }
    }

    if (url.pathname === "/leaderboard" && request.method === "GET") {
      try {
        const weekKey = (url.searchParams.get("week") || "").trim();
        const groupCode = (url.searchParams.get("group") || "global").trim() || "global";
        const selfUserId = (url.searchParams.get("user_id") || "").trim();

        if (!weekKey) {
          return jsonResponse({ error: "Missing ?week= parameter" }, 400);
        }

        const { results } = await env.DB.prepare(
          `SELECT week_key, user_id, member_name, words_reviewed, lessons_completed,
                  typing_accuracy, streak_days, score, COALESCE(hsk_level, '1') AS hsk_level, updated_at
           FROM weekly_scores
           WHERE week_key = ?1 AND group_code = ?2
           ORDER BY score DESC, words_reviewed DESC, updated_at ASC
           LIMIT 100`
        )
          .bind(weekKey, groupCode)
          .all();

        const entries = (results || []).map((row: Record<string, unknown>, idx: number) => ({
          id: idx + 1,
          week_key: String(row.week_key || weekKey),
          user_id: String(row.user_id || ""),
          member_name: String(row.member_name || "Bạn học"),
          is_self: selfUserId !== "" && String(row.user_id || "") === selfUserId,
          words_reviewed: Number(row.words_reviewed || 0),
          lessons_completed: Number(row.lessons_completed || 0),
          typing_accuracy: Number(row.typing_accuracy || 0),
          streak_days: Number(row.streak_days || 0),
          score: Number(row.score || 0),
          hsk_level: String(row.hsk_level || "1"),
          updated_at: String(row.updated_at || ""),
        }));

        const top1 = entries.length > 0 ? entries[0] : null;
        const bottom1 = entries.length >= 2 ? entries[entries.length - 1] : null;

        return jsonResponse({
          week_key: weekKey,
          group_code: groupCode,
          entries,
          top1,
          bottom1,
        });
      } catch (err) {
        return jsonResponse({ error: String(err) }, 500);
      }
    }

    return jsonResponse({ error: "Not found" }, 404);
  },
};
