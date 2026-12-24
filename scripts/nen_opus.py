# -*- coding: utf-8 -*-
"""
Nén toàn bộ file .mp3 trong thư mục audio/ sang .opus mono 18 kbps bằng ffmpeg
nhằm giảm khoảng 50% dung lượng gói âm thanh cho Panda HSK 3.0.

Yêu cầu:
    - Cài ffmpeg và thêm vào PATH (kiểm tra bằng: ffmpeg -version)

Cách dùng:
    python scripts/nen_opus.py
    python scripts/nen_opus.py --xoa-mp3   (xóa file .mp3 gốc sau khi nén .opus thành công)
"""

import argparse
import shutil
import subprocess
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

THU_MUC_AUDIO = Path("audio")
BITRATE = "18k"  # 16k - 20k rất gọn mà vẫn rõ giọng đọc
KICH_THUOC_TOI_THIEU = 80


def nen_mot_file(mp3_path: Path, xoa_mp3: bool) -> tuple[bool, int, int]:
    opus_path = mp3_path.with_suffix(".opus")
    if opus_path.exists() and opus_path.stat().st_size > KICH_THUOC_TOI_THIEU:
        if xoa_mp3 and mp3_path.exists():
            mp3_path.unlink(missing_ok=True)
        return True, mp3_path.stat().st_size if mp3_path.exists() else 0, opus_path.stat().st_size

    tmp_path = mp3_path.with_suffix(".opus.tmp")
    cmd = [
        "ffmpeg",
        "-y",
        "-loglevel",
        "error",
        "-i",
        str(mp3_path),
        "-c:a",
        "libopus",
        "-ac",
        "1",
        "-b:a",
        BITRATE,
        "-vbr",
        "on",
        str(tmp_path),
    ]
    try:
        res = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if res.returncode == 0 and tmp_path.exists() and tmp_path.stat().st_size > KICH_THUOC_TOI_THIEU:
            tmp_path.replace(opus_path)
            orig_size = mp3_path.stat().st_size
            new_size = opus_path.stat().st_size
            if xoa_mp3:
                mp3_path.unlink(missing_ok=True)
            return True, orig_size, new_size
        tmp_path.unlink(missing_ok=True)
        return False, 0, 0
    except Exception:
        tmp_path.unlink(missing_ok=True)
        return False, 0, 0


def main():
    parser = argparse.ArgumentParser(description="Nén audio .mp3 sang .opus mono 16-20 kbps")
    parser.add_argument("--thu-muc", default="audio", help="Thư mục chứa file .mp3 (mặc định: audio)")
    parser.add_argument("--xoa-mp3", action="store_true", help="Xóa file .mp3 gốc sau khi nén thành công")
    args = parser.parse_args()

    if not shutil.which("ffmpeg"):
        raise SystemExit("Không tìm thấy 'ffmpeg' trong PATH. Vui lòng cài đặt ffmpeg trước khi chạy.")

    root = Path(args.thu_muc)
    if not root.exists():
        raise SystemExit(f"Không tìm thấy thư mục: {root}")

    mp3_files = sorted(root.rglob("*.mp3"))
    if not mp3_files:
        print("Không có file .mp3 nào để nén.")
        return

    print(f"Đang nén {len(mp3_files)} file .mp3 sang .opus ({BITRATE} mono)...")
    ok_count = 0
    fail_count = 0
    total_orig = 0
    total_new = 0

    with ThreadPoolExecutor(max_workers=4) as ex:
        futures = [ex.submit(nen_mot_file, p, args.xoa_mp3) for p in mp3_files]
        for fut in as_completed(futures):
            ok, orig_sz, new_sz = fut.result()
            if ok:
                ok_count += 1
                total_orig += orig_sz
                total_new += new_sz
            else:
                fail_count += 1

    print("===== KẾT QUẢ NÉN OPUS =====")
    print(f"Thành công: {ok_count} | Lỗi: {fail_count}")
    if total_orig > 0:
        pct = (1 - total_new / total_orig) * 100
        print(f"Dung lượng: {total_orig / 1024 / 1024:.2f} MB -> {total_new / 1024 / 1024:.2f} MB (giảm {pct:.1f}%)")


if __name__ == "__main__":
    main()
