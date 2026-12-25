# Panda HSK 3.0 — Cloudflare Workers + D1 Weekly Leaderboard

Backend miễn phí (Cloudflare Free Tier: 100.000 req/ngày, D1 5 triệu dòng đọc/ngày) dùng để đồng bộ bảng thi đua hằng tuần **không cần đăng nhập**.

## Cách deploy trong 3 phút

1. Cài đặt dependency:
   ```bash
   cd cloudflare-leaderboard
   npm install
   ```
2. Đăng nhập Cloudflare (chỉ 1 lần):
   ```bash
   npx wrangler login
   ```
3. Tạo database D1 miễn phí:
   ```bash
   npx wrangler d1 create panda_hsk_leaderboard
   ```
   Copy `database_id` vừa tạo dán vào `wrangler.jsonc`.
4. Khởi tạo bảng `weekly_scores`:
   ```bash
   npx wrangler d1 execute panda_hsk_leaderboard --remote --file=./schema.sql
   ```
5. Deploy Worker:
   ```bash
   npx wrangler deploy
   ```
6. Lấy URL Worker (dạng `https://panda-hsk-leaderboard.<ten-cua-ban>.workers.dev`) dán vào ô **Kết nối Cloudflare** trong Popup Bảng thi đua (hoặc đặt biến `VITE_LEADERBOARD_API_URL` trước khi build bản phát hành).
