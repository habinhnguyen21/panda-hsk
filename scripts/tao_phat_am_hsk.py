# -*- coding: utf-8 -*-
"""
Công cụ tạo âm thanh HSK 3.0 cho Tauri + SQLite (Panda HSK 3.0).

Cài đặt:
    pip install edge-tts

Chạy:
    python scripts/tao_phat_am_hsk.py

Đầu vào:
    hsk.csv (UTF-8), có thể tùy chỉnh tên các cột ở phần CẤU HÌNH bên dưới.

Đầu ra:
    - audio/hsk_<cấp>/ : file .mp3 tách theo từng cấp HSK (không ghi đè từ đa âm, không trùng khi đổi giọng/tốc độ/override)
    - hsk_co_am_thanh.csv : dữ liệu kèm đường dẫn tương đối (`audio_word`, `audio_example`) sẵn sàng nạp SQLite
    - can_nghe_lai.csv : danh sách ngắn các mục rủi ro (chữ đa âm, biến điệu 不/一, thanh nhẹ, số/Latinh, override, lỗi tạo)
"""

import asyncio
import csv
import hashlib
import json
import re
from pathlib import Path

import edge_tts

# ================= CẤU HÌNH =================
FILE_VAO = "hsk.csv"
FILE_RA = "hsk_co_am_thanh.csv"
FILE_CAN_NGHE_LAI = "can_nghe_lai.csv"
FILE_OVERRIDE = Path(__file__).resolve().parent.parent / "src" / "data" / "pronunciation_overrides.json"

# Tên cột trong file CSV của bạn (hỗ trợ cả "hanzi" hoặc "Từ")
COT_ID = "id"                  # Nếu không có cột id, script tự dùng số thứ tự dòng
COT_CAP = "hsk_level"          # Nếu không có cột cấp, script sẽ lưu vào audio/hsk_all/
COT_TU = "hanzi"               # Cột chữ Hán của từ mới (tự fallback sang "Từ" nếu có)
COT_PINYIN = "pinyin"          # Pinyin có dấu
COT_PINYIN_NUM = "pinyin_tone_num"  # Ưu tiên dùng cột thanh số (VD: zhang3) để tra override nếu có
COT_VI_DU = "example_zh"       # Cột câu ví dụ (để "" nếu chỉ muốn tạo từ mới)

GIONG = "zh-CN-XiaoxiaoNeural" # Giọng nam: "zh-CN-YunxiNeural"
TOC_DO = "-10%"                # Đọc chậm hơn 10% cho người học
THU_MUC_GOC = Path("audio")

# Chạy theo từng cấp để tránh bị chặn giữa chừng: "all", "1", "2", "3", "4", "5", "6", "7-9"
CAP_LOC = "all"

SO_LUONG_SONG_SONG = 4         # 3–5 là ngưỡng an toàn với edge-tts
SO_LAN_THU_LAI = 3
KICH_THUOC_TOI_THIEU = 100     # Byte: file <= 100 byte coi là rỗng/hỏng và tạo lại


def tai_bang_override() -> dict[str, str]:
    if FILE_OVERRIDE.exists():
        with open(FILE_OVERRIDE, encoding="utf-8") as f:
            data = json.load(f)
            if isinstance(data, dict):
                return {str(k).strip().lower(): str(v).strip() for k, v in data.items()}
    return {}


OVERRIDE_PHAT_AM: dict[str, str] = tai_bang_override()


def lay_chuoi_doc_tts(tu: str, pinyin: str, pinyin_num: str = "") -> tuple[str, bool]:
    """Trả về (chuỗi gửi vào TTS, đã_áp_dụng_override_hay_chưa)."""
    if not tu:
        return "", False
    for py_raw in (pinyin_num, pinyin):
        py_norm = (py_raw or "").strip().lower().replace(" ", "")
        if not py_norm:
            continue
        khoa = f"{tu}|{py_norm}"
        if khoa in OVERRIDE_PHAT_AM:
            return OVERRIDE_PHAT_AM[khoa], True
    return tu, False


# ================= BỘ LỌC RỦI RO PHÁT ÂM =================
CHU_DA_AM = set("长还得行重了地着发觉乐省难为干看分种只转空当教间少正数落曲便")
TU_THANH_NHE_PHO_BIEN = {
    "朋友", "东西", "时候", "孩子", "衣服", "妈妈", "爸爸", "哥哥", "姐姐", "弟弟", "妹妹",
    "喜欢", "知道", "告诉", "意思", "玻璃", "客气", "漂亮", "舒服", "麻烦", "便宜", "事情",
}

RE_LATIN_OR_DIGIT = re.compile(r"[0-9A-Za-z]")
# Chỉ giữ ký tự Hán + dấu câu tiếng Trung cơ bản cho câu ví dụ
RE_CHINESE_CHARS = re.compile(r"[\u4e00-\u9fff0-9A-Za-z，。！？；：、“”‘’（）—…·,.!?;:\s]+")


def lam_sach_cap(cap: str) -> str:
    cap = (cap or "all").strip().lower().replace("hsk", "").strip()
    return re.sub(r"[^0-9a-z\-]+", "_", cap) or "all"


def tao_ten_file(loai: str, ma_dong: str, van_ban: str, pinyin: str) -> str:
    """
    Tạo tên file duy nhất theo: loại (w/ex) + mã dòng + hash(chữ + pinyin + giọng + tốc độ).
    Khi truyền `f"{tu}>{chuoi_tts}"`, sửa bảng override sẽ tự động tạo file mới.
    """
    khoa = f"{van_ban}|{pinyin}|{GIONG}|{TOC_DO}".encode("utf-8")
    ma_bam = hashlib.md5(khoa).hexdigest()[:10]
    ma_sach = re.sub(r"[^0-9a-zA-Z_\-]+", "", str(ma_dong)) or "row"
    return f"{loai}_{ma_sach}_{ma_bam}.mp3"


def file_hop_le(path: Path) -> bool:
    return path.exists() and path.stat().st_size > KICH_THUOC_TOI_THIEU


def kiem_tra_rui_ro(tu: str, pinyin: str, vi_du: str) -> list[str]:
    ly_do = []
    if len(tu) == 1 and tu in CHU_DA_AM:
        ly_do.append("Chữ đa âm đứng một mình")
    elif any(c in CHU_DA_AM for c in tu) and len(tu) <= 2:
        ly_do.append("Chứa chữ dễ đọc đa âm")

    if "不" in tu or "一" in tu or "不" in vi_du or "一" in vi_du:
        ly_do.append("Kiểm tra biến điệu 不/一")

    if tu in TU_THANH_NHE_PHO_BIEN or (pinyin and ("5" in pinyin or re.search(r"\s[a-zü]+$", pinyin.strip()))):
        ly_do.append("Kiểm tra thanh nhẹ")

    if RE_LATIN_OR_DIGIT.search(tu) or RE_LATIN_OR_DIGIT.search(vi_du):
        ly_do.append("Chứa số hoặc chữ Latinh")

    return ly_do


def chi_lay_cau_trung(vi_du: str) -> str:
    """Loại bỏ phần dịch tiếng Việt nếu câu ví dụ bị dính sau dấu '/' hoặc xuống dòng."""
    if not vi_du:
        return ""
    dong_dau = vi_du.splitlines()[0].split("/")[0].strip()
    khop = RE_CHINESE_CHARS.search(dong_dau)
    return khop.group(0).strip() if khop else dong_dau


async def tao_am_mot_muc(sem: asyncio.Semaphore, van_ban: str, dich: Path) -> bool:
    if not van_ban:
        return False
    if file_hop_le(dich):
        return True
    if dich.exists():
        # Xóa file 0 KB hoặc hỏng trước khi tạo lại
        dich.unlink(missing_ok=True)

    tam = dich.with_suffix(".tmp")
    async with sem:
        for lan in range(1, SO_LAN_THU_LAI + 1):
            try:
                await edge_tts.Communicate(van_ban, GIONG, rate=TOC_DO).save(str(tam))
                if file_hop_le(tam):
                    tam.replace(dich)
                    return True
                tam.unlink(missing_ok=True)
            except Exception as loi:
                tam.unlink(missing_ok=True)
                print(f"[Lỗi] '{van_ban}' (lần {lan}/{SO_LAN_THU_LAI}): {loi}")
                await asyncio.sleep(2 * lan)
    return False


async def xu_ly_dong(sem: asyncio.Semaphore, idx: int, d: dict, cot_tu: str) -> dict | None:
    ma_dong = (d.get(COT_ID) or str(idx)).strip()
    cap = lam_sach_cap(d.get(COT_CAP, "all"))
    tu = (d.get(cot_tu) or "").strip()
    pinyin = (d.get(COT_PINYIN) or "").strip()
    pinyin_num = (d.get(COT_PINYIN_NUM) or "").strip()
    vi_du_goc = (d.get(COT_VI_DU) or "").strip() if COT_VI_DU else ""
    vi_du = chi_lay_cau_trung(vi_du_goc)

    if CAP_LOC != "all" and cap != lam_sach_cap(CAP_LOC):
        return None

    thu_muc_cap = THU_MUC_GOC / f"hsk_{cap}"
    thu_muc_cap.mkdir(parents=True, exist_ok=True)

    # 1. Tạo âm thanh cho từ mới (tự động áp dụng OVERRIDE nếu là chữ đa âm dễ đọc sai)
    audio_word = ""
    ok_word = False
    da_override = False
    if tu:
        chuoi_tts, da_override = lay_chuoi_doc_tts(tu, pinyin, pinyin_num)
        ten_word = tao_ten_file("w", ma_dong, f"{tu}>{chuoi_tts}", pinyin_num or pinyin)
        dich_word = thu_muc_cap / ten_word
        ok_word = await tao_am_mot_muc(sem, chuoi_tts, dich_word)
        if ok_word:
            audio_word = f"hsk_{cap}/{ten_word}"

    # 2. Tạo âm thanh cho câu ví dụ (giữ nguyên câu ví dụ khi gửi TTS)
    audio_example = ""
    ok_ex = True
    if vi_du:
        ten_ex = tao_ten_file("ex", ma_dong, vi_du, "")
        dich_ex = thu_muc_cap / ten_ex
        ok_ex = await tao_am_mot_muc(sem, vi_du, dich_ex)
        if ok_ex:
            audio_example = f"hsk_{cap}/{ten_ex}"

    d["audio_word"] = audio_word
    d["audio_example"] = audio_example

    # 3. Ghi nhận danh sách cần nghe kiểm tra
    ly_do = kiem_tra_rui_ro(tu, pinyin_num or pinyin, vi_du)
    if da_override:
        ly_do.append("Đã áp dụng override phát âm (nghe xác nhận lại)")
    if tu and not ok_word:
        ly_do.append("THIẾU/LỖI audio từ mới")
    if vi_du and not ok_ex:
        ly_do.append("THIẾU/LỖI audio câu ví dụ")

    if ly_do:
        return {
            "id": ma_dong,
            "hsk_level": cap,
            "hanzi": tu,
            "pinyin": pinyin_num or pinyin,
            "example_zh": vi_du,
            "audio_word": audio_word,
            "audio_example": audio_example,
            "ly_do": "; ".join(ly_do),
        }
    return None


async def main():
    file_vao = Path(FILE_VAO)
    if not file_vao.exists():
        raise SystemExit(f"Không tìm thấy file đầu vào: {FILE_VAO}")

    with open(file_vao, encoding="utf-8-sig", newline="") as f:
        dong = list(csv.DictReader(f))
    if not dong:
        raise SystemExit(f"File {FILE_VAO} rỗng.")

    cot_tu = COT_TU if COT_TU in dong[0] else ("Từ" if "Từ" in dong[0] else "")
    if not cot_tu:
        raise SystemExit(f"Không thấy cột '{COT_TU}' hoặc 'Từ' trong {FILE_VAO}")

    sem = asyncio.Semaphore(SO_LUONG_SONG_SONG)
    tasks = [xu_ly_dong(sem, i, d, cot_tu) for i, d in enumerate(dong, 1)]
    ket_qua = await asyncio.gather(*tasks)
    can_nghe_lai = [r for r in ket_qua if r is not None]

    # Ghi CSV đầu ra cho Tauri/SQLite (giữ nguyên cột cũ + 2 cột mới)
    cot_ra = list(dong[0].keys())
    for c in ("audio_word", "audio_example"):
        if c not in cot_ra:
            cot_ra.append(c)

    with open(FILE_RA, "w", encoding="utf-8-sig", newline="") as f:
        ghi = csv.DictWriter(f, fieldnames=cot_ra)
        ghi.writeheader()
        ghi.writerows(dong)

    # Ghi báo cáo các từ cần nghe kiểm tra lại
    if can_nghe_lai:
        with open(FILE_CAN_NGHE_LAI, "w", encoding="utf-8-sig", newline="") as f:
            ghi = csv.DictWriter(
                f,
                fieldnames=["id", "hsk_level", "hanzi", "pinyin", "example_zh", "audio_word", "audio_example", "ly_do"],
            )
            ghi.writeheader()
            ghi.writerows(can_nghe_lai)

    # Quét kiểm tra file rỗng / hỏng còn sót lại trong thư mục audio
    file_hong = [str(p) for p in THU_MUC_GOC.rglob("*.mp3") if not file_hop_le(p)]
    thieu_tu = sum(1 for d in dong if d.get(cot_tu, "").strip() and not d.get("audio_word"))

    print("===== HOÀN TẤT =====")
    print(f"Đã nạp {len(OVERRIDE_PHAT_AM)} quy tắc override phát âm từ {FILE_OVERRIDE.name}")
    print(f"File dữ liệu: {FILE_RA}")
    print(f"Số dòng cần nghe lại / kiểm tra: {len(can_nghe_lai)} -> {FILE_CAN_NGHE_LAI}")
    print(f"Dòng thiếu audio từ mới: {thieu_tu}")
    print(f"File .mp3 hỏng/rỗng còn sót: {len(file_hong)}")


if __name__ == "__main__":
    asyncio.run(main())
