# Checklist Kiểm Tra Trước Khi Phát Hành — Panda HSK 3.0

Thực hiện đúng **3 bước kiểm tra trên máy sạch (hoặc môi trường mới)** trước khi gửi bộ cài `-setup.exe` cho người dùng:

1. **Test khởi động sạch (Xóa `AppData` & kiểm tra Onboarding):**
   - Xóa (hoặc đổi tên tạm) thư mục dữ liệu ứng dụng tại `%APPDATA%\com.pandahsk.app`.
   - Mở app và xác nhận: tự tạo `user.db` + `content.db` mới trong `AppData` (không báo lỗi quyền ghi), hiển thị đúng **Onboarding Bước ①**, chữ Hán nét rõ, không có ô vuông.
   - Kiểm tra nút **Nghe phát âm** (nếu máy chưa có mạng và chưa cài gói giọng `zh-CN`, app hiển thị hướng dẫn cài giọng đọc Tiếng Trung trong Windows Settings chứ không treo/crash).

2. **Test bộ gõ tiếng Trung (Microsoft Pinyin IME):**
   - Bật bộ gõ **Microsoft Pinyin** trên Windows 10/11 và thử gõ trong **Học tập (Lô 5 từ)**, **Đua tốc độ 60s**, và **Luyện dịch**.
   - Xác nhận nhấn `Enter` để chọn chữ trong bảng ứng viên IME **không bị chấm sai sớm** (`onCompositionStart` / `onCompositionEnd` hoạt động chuẩn).

3. **Build & Kiểm tra bộ cài Windows (`-setup.exe`):**
   - Chạy lệnh:
     ```bash
     npm run tauri build
     ```
   - Kiểm tra file cài đặt sinh ra trong `src-tauri/target/release/bundle/nsis/` (`Panda HSK 3.0_*_x64-setup.exe`).
   - Cài thử không cần quyền Administrator (`installMode: currentUser`), xác nhận app mở bình thường và không thiếu `sqlite3.dll` hay WebView2.
