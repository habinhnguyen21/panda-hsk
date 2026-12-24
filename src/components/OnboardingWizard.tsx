import React, { useMemo, useRef, useState } from 'react';
import {
  ArrowLeft,
  ArrowRight,
  Award,
  BookOpen,
  CheckCircle2,
  FileText,
  Keyboard,
  ShieldCheck,
  Sparkles,
  Timer,
  User,
} from 'lucide-react';
import {
  acceptTermsAndFinishOnboarding,
  generatePlacementTest,
  saveOnboardingProfile,
  submitPlacementResult,
} from '../api/tauri';
import pandaGif from '../assets/panda.gif';
import type {
  PlacementSubmitResponse,
  TestQuestion,
  UserProfile,
} from '../types';
import { checkIsVipOanh } from '../utils/vipCheck';

interface OnboardingWizardProps {
  initialProfile?: UserProfile | null;
  onCompleteBeginner: (profile: UserProfile) => void;
  onCompletePlacement: (res: PlacementSubmitResponse) => void;
}

const LEVEL_OPTIONS = [
  { value: 'beginner', label: 'Người mới bắt đầu' },
  { value: '1', label: 'Đã học qua: HSK 1' },
  { value: '2', label: 'Đã học qua: HSK 2' },
  { value: '3', label: 'Đã học qua: HSK 3' },
  { value: '4', label: 'Đã học qua: HSK 4' },
  { value: '5', label: 'Đã học qua: HSK 5' },
  { value: '6', label: 'Đã học qua: HSK 6' },
  { value: '7-9', label: 'Đã học qua: HSK 7–9' },
];

export const OnboardingWizard: React.FC<OnboardingWizardProps> = ({
  initialProfile = null,
  onCompleteBeginner,
  onCompletePlacement,
}) => {
  const initialParts = (initialProfile?.birth_date ?? '').split('-');
  const [step, setStep] = useState<1 | 2 | 3 | 'placement'>(1);
  const [displayName, setDisplayName] = useState(initialProfile?.display_name ?? '');
  const [birthDay, setBirthDay] = useState(initialParts[2] ?? '');
  const [birthMonth, setBirthMonth] = useState(initialParts[1] ?? '');
  const [birthYear, setBirthYear] = useState(initialParts[0] ?? '');
  const [selfLevel, setSelfLevel] = useState(initialProfile?.self_reported_level || 'beginner');
  const [step1Done, setStep1Done] = useState(false);
  const [step2Done, setStep2Done] = useState(false);
  const [termsChecked, setTermsChecked] = useState(false);
  const [busy, setBusy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  // VIP Easter Egg theme state
  const [isVipTheme, setIsVipTheme] = useState(false);

  // Placement Test state
  const [questions, setQuestions] = useState<TestQuestion[]>([]);
  const [qIdx, setQIdx] = useState(0);
  const [answers, setAnswers] = useState<Record<number, string>>({});
  const [imeVal, setImeVal] = useState('');
  const [placementRes, setPlacementRes] = useState<PlacementSubmitResponse | null>(null);
  const isComposingRef = useRef(false);

  const currentYear = new Date().getFullYear();
  const years = useMemo(
    () => Array.from({ length: 90 }, (_, i) => String(currentYear - i)),
    [currentYear]
  );
  const months = useMemo(
    () => Array.from({ length: 12 }, (_, i) => String(i + 1).padStart(2, '0')),
    []
  );
  const days = useMemo(
    () => Array.from({ length: 31 }, (_, i) => String(i + 1).padStart(2, '0')),
    []
  );

  const birthDate =
    birthYear && birthMonth && birthDay
      ? `${birthYear}-${birthMonth}-${birthDay}`
      : '';
  const todayStr = new Date().toISOString().slice(0, 10);

  const isValidCalendarDate = useMemo(() => {
    if (!birthDate) return false;
    const d = new Date(`${birthDate}T00:00:00`);
    if (Number.isNaN(d.getTime())) return false;
    return (
      d.getFullYear() === Number(birthYear) &&
      d.getMonth() + 1 === Number(birthMonth) &&
      d.getDate() === Number(birthDay) &&
      birthDate <= todayStr
    );
  }, [birthDate, birthYear, birthMonth, birthDay, todayStr]);

  const isStep1Valid = displayName.trim().length >= 2 && isValidCalendarDate;

  const handleNextStep1 = async () => {
    if (!isStep1Valid || busy) return;
    setErrorMsg(null);
    setBusy(true);
    try {
      const vipCheck = checkIsVipOanh(displayName, birthDate);
      const prof = await saveOnboardingProfile(displayName.trim(), birthDate, selfLevel);
      const isVip = prof.is_vip_oanh || vipCheck.isVip;
      setStep1Done(true);
      setIsVipTheme(isVip);
      setStep(2);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleFinishTerms = async () => {
    if (!step1Done || !step2Done || !termsChecked || busy) return;
    setErrorMsg(null);
    setBusy(true);
    try {
      const profile = await acceptTermsAndFinishOnboarding();
      if (profile.self_reported_level === 'beginner') {
        onCompleteBeginner(profile);
      } else {
        const qs = await generatePlacementTest(profile.self_reported_level);
        setQuestions(qs);
        setQIdx(0);
        setAnswers({});
        setImeVal('');
        setPlacementRes(null);
        setStep('placement');
      }
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSubmitPlacement = async () => {
    if (busy || questions.length === 0) return;
    setBusy(true);
    try {
      let correct = 0;
      for (const q of questions) {
        const ans = (answers[q.id] ?? '').trim();
        if (ans && ans === q.correct_answer.trim()) {
          correct++;
        }
      }
      const res = await submitPlacementResult(selfLevel, correct, questions.length);
      setPlacementRes(res);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setBusy(false);
    }
  };

  const curQ = questions[qIdx];

  return (
    <div className="fixed inset-0 z-50 bg-[#FFFBF5] text-[#3E322C] min-h-screen w-full flex items-center justify-center p-4 md:p-8 overflow-y-auto overflow-x-hidden">
      <div className="max-w-5xl w-full rounded-3xl overflow-hidden grid grid-cols-1 md:grid-cols-12 shadow-sm border border-[#EDE2D3] bg-white">
        {/* Left Hero Column */}
        <div
          className={`md:col-span-4 p-5 flex flex-col items-center justify-center relative overflow-hidden border-b md:border-b-0 md:border-r transition-colors duration-700 ${
            isVipTheme
              ? 'bg-gradient-to-b from-[#FFE6EE] to-[#FFF4F7] border-[#FAD0DD]'
              : 'bg-gradient-to-b from-[#EAF7EC] to-[#F3FAF0] border-[#E2EFE4]'
          }`}
        >
          {/* Slender decorative bamboo leaves & soft sparkles */}
          <svg
            className={`absolute top-2 right-2 w-24 h-24 opacity-30 pointer-events-none ${
              isVipTheme ? 'text-[#F48FB1]' : 'text-[#52B788]'
            }`}
            viewBox="0 0 80 80"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
          >
            <path d="M72 8C54 14 42 26 34 40" strokeLinecap="round" />
            <path d="M56 16C48 16 42 20 39 26C47 26 53 22 56 16Z" fill="currentColor" opacity="0.45" />
            <path d="M64 24C56 26 51 31 49 38C57 36 62 31 64 24Z" fill="currentColor" opacity="0.35" />
          </svg>
          <svg
            className={`absolute bottom-2 left-2 w-24 h-24 opacity-25 pointer-events-none ${
              isVipTheme ? 'text-[#F48FB1]' : 'text-[#52B788]'
            }`}
            viewBox="0 0 80 80"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
          >
            <path d="M8 72C24 66 36 54 44 40" strokeLinecap="round" />
            <path d="M24 64C32 64 38 60 41 54C33 54 27 58 24 64Z" fill="currentColor" opacity="0.45" />
            <path d="M16 56C24 54 29 49 31 42C23 44 18 49 16 56Z" fill="currentColor" opacity="0.35" />
          </svg>
          <Sparkles className="absolute top-6 left-6 w-4 h-4 text-[#E9C46A] opacity-65 pointer-events-none" />
          <Sparkles className="absolute bottom-8 right-6 w-4 h-4 text-[#E9C46A] opacity-65 pointer-events-none" />

          <img
            src={pandaGif}
            alt="Panda HSK"
            className="w-60 h-60 md:w-64 md:h-64 object-contain mix-blend-multiply relative z-10"
          />
          <p
            className={`mt-1 text-xs font-extrabold tracking-wide text-center relative z-10 ${
              isVipTheme ? 'text-[#9D174D]' : 'text-[#2D6A4F]'
            }`}
          >
            {isVipTheme ? 'Chào mừng Lâm Oanh 🌸' : 'Cùng Panda chinh phục HSK 3.0'}
          </p>
        </div>

        {/* Right Content & Form Column */}
        <div className="md:col-span-8 bg-white p-6 md:p-8 flex flex-col justify-between space-y-5 min-w-0">
          <div className="space-y-4">
            <div className="space-y-1">
              <h1 className="text-xl md:text-2xl font-extrabold text-[#3E322C]">
                {step === 'placement'
                  ? `Kiểm tra xác nhận trình độ HSK ${selfLevel}`
                  : 'Chào mừng đến với Panda HSK 3.0'}
              </h1>
              <p className="text-xs md:text-sm font-semibold text-[#7C6E66]">
                {step === 'placement'
                  ? 'Hoàn thành bài kiểm tra đạt ≥ 80% để mở khóa đúng cấp độ của bạn'
                  : 'Thiết lập lộ trình học tiếng Trung cá nhân hóa (100% offline)'}
              </p>
            </div>

            {step !== 'placement' && (
              <div className="flex flex-wrap items-center gap-1.5 text-[11px] font-extrabold pb-2 border-b border-[#F2E9DD]">
                <span
                  className={`px-3 py-1 rounded-full border ${
                    step === 1
                      ? 'bg-[#D8F3DC] border-[#8AD39B] text-[#1B4332]'
                      : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#7C6E66]'
                  }`}
                >
                  ① Thông tin & Trình độ
                </span>
                <span className="text-[#C2B5A7]">→</span>
                <span
                  className={`px-3 py-1 rounded-full border ${
                    step === 2
                      ? 'bg-[#CFE8FF] border-[#9CCBFF] text-[#1D4E78]'
                      : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#7C6E66]'
                  }`}
                >
                  ② Hướng dẫn sử dụng
                </span>
                <span className="text-[#C2B5A7]">→</span>
                <span
                  className={`px-3 py-1 rounded-full border ${
                    step === 3
                      ? 'bg-[#FFD6E0] border-[#F6ADC0] text-[#7A1C35]'
                      : 'bg-[#FFFBF5] border-[#EDE2D3] text-[#7C6E66]'
                  }`}
                >
                  ③ Điều khoản & Đồng ý
                </span>
              </div>
            )}

            {errorMsg && (
              <div className="rounded-xl bg-[#FFD6E0] border border-[#F6ADC0] px-4 py-2 text-xs font-extrabold text-[#7A1C35]">
                {errorMsg}
              </div>
            )}

            {/* STEP 1 */}
            {step === 1 && (
              <div className="space-y-4">
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <div className="space-y-1.5">
                    <label className="flex items-center gap-1.5 text-xs font-extrabold text-[#5C4E46]">
                      <User className="w-3.5 h-3.5" />
                      Họ tên / Biệt danh <span className="text-[#E63946]">*</span>
                    </label>
                    <input
                      type="text"
                      value={displayName}
                      onChange={(e) => setDisplayName(e.target.value)}
                      placeholder="VD: Minh Anh (tối thiểu 2 ký tự)"
                      className="w-full px-4 py-2.5 rounded-2xl border border-[#D9CCBE] bg-[#FFFBF5] text-sm font-bold text-[#3E322C] focus:outline-none focus:border-[#52B788]"
                    />
                  </div>

                  <div className="space-y-1.5">
                    <label className="text-xs font-extrabold text-[#5C4E46] block">
                      Ngày tháng năm sinh <span className="text-[#E63946]">*</span>
                    </label>
                    <div className="grid grid-cols-3 gap-1.5">
                      <select
                        value={birthDay}
                        onChange={(e) => setBirthDay(e.target.value)}
                        className="px-2.5 py-2.5 rounded-2xl border border-[#D9CCBE] bg-[#FFFBF5] text-xs font-bold text-[#3E322C] outline-none focus:border-[#52B788] cursor-pointer"
                      >
                        <option value="">Ngày</option>
                        {days.map((d) => (
                          <option key={d} value={d}>
                            {d}
                          </option>
                        ))}
                      </select>
                      <select
                        value={birthMonth}
                        onChange={(e) => setBirthMonth(e.target.value)}
                        className="px-2.5 py-2.5 rounded-2xl border border-[#D9CCBE] bg-[#FFFBF5] text-xs font-bold text-[#3E322C] outline-none focus:border-[#52B788] cursor-pointer"
                      >
                        <option value="">Tháng</option>
                        {months.map((m) => (
                          <option key={m} value={m}>
                            Tháng {Number(m)}
                          </option>
                        ))}
                      </select>
                      <select
                        value={birthYear}
                        onChange={(e) => setBirthYear(e.target.value)}
                        className="px-2.5 py-2.5 rounded-2xl border border-[#D9CCBE] bg-[#FFFBF5] text-xs font-bold text-[#3E322C] outline-none focus:border-[#52B788] cursor-pointer"
                      >
                        <option value="">Năm</option>
                        {years.map((y) => (
                          <option key={y} value={y}>
                            {y}
                          </option>
                        ))}
                      </select>
                    </div>
                    <div className="text-[11px] font-semibold text-[#8C7B70]">
                      Định dạng: ngày/tháng/năm
                    </div>
                  </div>
                </div>

                <div className="space-y-2">
                  <label className="text-xs font-extrabold text-[#5C4E46] block">
                    Trình độ tiếng Trung hiện tại của bạn:
                  </label>
                  <div className="grid grid-cols-2 sm:grid-cols-4 gap-2.5 items-stretch">
                    {LEVEL_OPTIONS.map((opt) => {
                      const active = selfLevel === opt.value;
                      return (
                        <button
                          key={opt.value}
                          type="button"
                          onClick={() => setSelfLevel(opt.value)}
                          className={`h-full min-h-[48px] flex items-center justify-center text-center px-3 py-2.5 gap-1.5 rounded-2xl border text-xs font-extrabold transition cursor-pointer ${
                            active
                              ? 'bg-[#D8F3DC] border-[#52B788] text-[#1B4332] shadow-2xs'
                              : 'bg-[#FFFBF5] hover:bg-[#FBF4E9] border-[#EDE2D3] text-[#5C4E46]'
                          }`}
                        >
                          <span className="leading-snug">{opt.label}</span>
                          {active && (
                            <CheckCircle2 className="w-4 h-4 text-[#2E9E5B] shrink-0" />
                          )}
                        </button>
                      );
                    })}
                  </div>
                  {selfLevel !== 'beginner' && (
                    <p className="text-[11px] font-bold text-[#7A5600] bg-[#FFF3B0]/70 border border-[#EED874] rounded-xl px-3 py-1.5">
                      Lưu ý: Với cấp HSK {selfLevel}, bạn sẽ làm nhanh 1 bài kiểm tra xác nhận (≥ 80%) ở cuối thiết lập để mở khóa đúng cấp độ.
                    </p>
                  )}
                </div>

                <div className="flex justify-end pt-1">
                  <button
                    type="button"
                    disabled={!isStep1Valid || busy}
                    onClick={() => void handleNextStep1()}
                    className="inline-flex items-center gap-1.5 px-6 py-2.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-sm font-extrabold text-[#1B4332] cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed"
                  >
                    Tiếp tục <ArrowRight className="w-4 h-4" />
                  </button>
                </div>
              </div>
            )}

            {/* STEP 2 */}
            {step === 2 && (
              <div className="space-y-4">
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                  <div className="rounded-2xl bg-[#D8F3DC]/45 border border-[#A7DFB2] p-3.5 space-y-1">
                    <div className="flex items-center gap-2 text-xs md:text-sm font-extrabold text-[#1B4332]">
                      <BookOpen className="w-4 h-4 shrink-0" />
                      1. Lô 5 từ + SRS tự động
                    </div>
                    <p className="text-xs font-semibold text-[#3E322C] leading-relaxed">
                      Mỗi bài chia lô 5 từ với 3 vòng: Nạp nhanh → Gõ xáo trộn → Nghe chép câu. Tự xếp hạng SRS & nhắc từ hay quên.
                    </p>
                  </div>

                  <div className="rounded-2xl bg-[#CFE8FF]/45 border border-[#9CCBFF] p-3.5 space-y-1">
                    <div className="flex items-center gap-2 text-xs md:text-sm font-extrabold text-[#1D4E78]">
                      <Keyboard className="w-4 h-4 shrink-0" />
                      2. Gõ Pinyin IME & Họ hàng chữ
                    </div>
                    <p className="text-xs font-semibold text-[#3E322C] leading-relaxed">
                      Gõ chữ Hán bằng bộ gõ Pinyin. Bấm trực tiếp vào từng chữ Hán trên thẻ để mở Cây họ hàng (Học 1 biết 5).
                    </p>
                  </div>

                  <div className="rounded-2xl bg-[#FFF3B0]/55 border border-[#EED874] p-3.5 space-y-1">
                    <div className="flex items-center gap-2 text-xs md:text-sm font-extrabold text-[#7A5600]">
                      <Timer className="w-4 h-4 shrink-0" />
                      3. Chốt chặng 60s & 3 bài test
                    </div>
                    <p className="text-xs font-semibold text-[#3E322C] leading-relaxed">
                      Sau mỗi 5 bài có Chốt chặng 60s. Đậu 3 bài test mỗi cấp để lên cấp mới (HSK 1–2 có Pinyin, HSK 3+ ẩn Pinyin).
                    </p>
                  </div>

                  <div className="rounded-2xl bg-[#FFD6E0]/45 border border-[#F6ADC0] p-3.5 space-y-1">
                    <div className="flex items-center gap-2 text-xs md:text-sm font-extrabold text-[#7A1C35]">
                      <Sparkles className="w-4 h-4 shrink-0" />
                      4. Phím tắt & Bảo vệ mắt
                    </div>
                    <p className="text-xs font-semibold text-[#3E322C] leading-relaxed">
                      <kbd className="px-1.5 py-0.5 rounded bg-white border border-[#EDE2D3]">Space</kbd> nghe,{' '}
                      <kbd className="px-1.5 py-0.5 rounded bg-white border border-[#EDE2D3]">Enter</kbd> kiểm tra,{' '}
                      <kbd className="px-1.5 py-0.5 rounded bg-white border border-[#EDE2D3]">P</kbd> ẩn/hiện Pinyin,{' '}
                      <kbd className="px-1.5 py-0.5 rounded bg-white border border-[#EDE2D3]">Esc</kbd> đóng modal.
                    </p>
                  </div>
                </div>

                <div className="flex items-center justify-between pt-1">
                  <button
                    type="button"
                    onClick={() => setStep(1)}
                    className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer"
                  >
                    <ArrowLeft className="w-4 h-4" /> Quay lại
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      setStep2Done(true);
                      setStep(3);
                    }}
                    className="inline-flex items-center gap-1.5 px-6 py-2.5 rounded-full bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-sm font-extrabold text-[#1D4E78] cursor-pointer"
                  >
                    Đã hiểu hướng dẫn <ArrowRight className="w-4 h-4" />
                  </button>
                </div>
              </div>
            )}

            {/* STEP 3 */}
            {step === 3 && (
              <div className="space-y-4">
                <div className="rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3] p-4 max-h-52 overflow-y-auto space-y-2 text-xs text-[#3E322C] leading-relaxed">
                  <div className="flex items-center gap-2 font-extrabold text-[#7A1C35]">
                    <FileText className="w-4 h-4 shrink-0" />
                    Điều khoản sử dụng & Miễn trừ trách nhiệm
                  </div>
                  <p>
                    • Ứng dụng <strong>Panda HSK 3.0</strong> phục vụ mục đích <strong>tự học và tham khảo cá nhân</strong>; không phải đơn vị khảo thí và <strong>không cấp hoặc thay thế chứng chỉ HSK chính thức</strong>.
                  </p>
                  <p>
                    • Toàn bộ thông tin cá nhân (tên, ngày sinh) và tiến độ học tập được <strong>lưu cục bộ hoàn toàn offline trên máy của bạn</strong> (<code className="px-1 bg-white rounded">user.db</code>), không gửi lên máy chủ bên thứ ba.
                  </p>
                  <p>
                    • Âm thanh đọc mẫu TTS và một số bài tập tự sinh có thể có sai lệch nhỏ ở một vài từ đa âm hoặc ngữ cảnh đặc biệt; bạn có thể cập nhật bộ từ hoặc sao lưu dữ liệu trong mục <strong>Cài đặt</strong>.
                  </p>
                </div>

                <label className="flex items-start gap-2.5 rounded-2xl bg-[#FFF9D6]/60 border border-[#EED874] p-3 cursor-pointer select-none">
                  <input
                    type="checkbox"
                    checked={termsChecked}
                    onChange={(e) => setTermsChecked(e.target.checked)}
                    className="mt-0.5 w-4 h-4 accent-[#2E9E5B] cursor-pointer"
                  />
                  <span className="text-xs font-extrabold text-[#3E322C]">
                    Tôi đã đọc hướng dẫn sử dụng, hiểu và đồng ý với các điều khoản & miễn trừ trách nhiệm.
                  </span>
                </label>

                <div className="flex items-center justify-between pt-1">
                  <button
                    type="button"
                    onClick={() => setStep(2)}
                    className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer"
                  >
                    <ArrowLeft className="w-4 h-4" /> Quay lại
                  </button>
                  <button
                    type="button"
                    disabled={!step1Done || !step2Done || !termsChecked || busy}
                    onClick={() => void handleFinishTerms()}
                    className="inline-flex items-center gap-1.5 px-6 py-2.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-sm font-extrabold text-[#1B4332] cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed"
                  >
                    <ShieldCheck className="w-4 h-4" />
                    {busy ? 'Đang thiết lập...' : 'Đồng ý & Bắt đầu'}
                  </button>
                </div>
              </div>
            )}

            {/* PLACEMENT TEST */}
            {step === 'placement' && (
              <div className="space-y-4">
                {placementRes ? (
                  <div className="rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3] p-5 text-center space-y-3">
                    <Award
                      className={`w-11 h-11 mx-auto ${
                        placementRes.passed ? 'text-[#2E9E5B]' : 'text-[#D97706]'
                      }`}
                    />
                    <div className="text-2xl font-extrabold text-[#3E322C]">
                      Kết quả: {placementRes.score_percent.toFixed(0)}%
                    </div>
                    <p className="text-xs md:text-sm font-bold text-[#5C4E46]">
                      {placementRes.message}
                    </p>
                    <button
                      type="button"
                      onClick={() => onCompletePlacement(placementRes)}
                      className="inline-flex items-center gap-2 px-6 py-2.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-sm font-extrabold text-[#1B4332] cursor-pointer"
                    >
                      <CheckCircle2 className="w-4 h-4" />
                      Vào học ngay ở HSK {placementRes.assigned_level}
                    </button>
                  </div>
                ) : curQ ? (
                  <>
                    <div className="rounded-xl bg-[#FFF3B0]/70 border border-[#EED874] px-3.5 py-2 flex flex-wrap items-center justify-between gap-2 text-xs font-extrabold text-[#7A5600]">
                      <span>Đạt ≥ 80% để mở khóa HSK {selfLevel}</span>
                      <span>
                        Câu {qIdx + 1} / {questions.length}
                      </span>
                    </div>

                    <div className="rounded-2xl bg-[#FFFBF5] border border-[#EDE2D3] p-4 space-y-3">
                      <div className="space-y-1">
                        <div className="font-hanzi text-xl md:text-2xl font-bold text-[#3E322C] break-words">
                          {curQ.prompt}
                        </div>
                        {curQ.prompt_sub && (
                          <div className="text-xs font-semibold text-[#7C6E66]">
                            {curQ.prompt_sub}
                          </div>
                        )}
                      </div>

                      {curQ.kind === 'ime_type' ? (
                        <input
                          type="text"
                          value={imeVal}
                          onChange={(e) => {
                            setImeVal(e.target.value);
                            setAnswers((prev) => ({ ...prev, [curQ.id]: e.target.value }));
                          }}
                          onCompositionStart={() => {
                            isComposingRef.current = true;
                          }}
                          onCompositionEnd={(e) => {
                            isComposingRef.current = false;
                            const v = e.currentTarget.value;
                            setImeVal(v);
                            setAnswers((prev) => ({ ...prev, [curQ.id]: v }));
                          }}
                          onKeyDown={(e) => {
                            if (e.key === 'Enter') {
                              if (isComposingRef.current || e.nativeEvent.isComposing) return;
                              e.preventDefault();
                              if (qIdx + 1 < questions.length) {
                                const nextQ = questions[qIdx + 1];
                                setQIdx(qIdx + 1);
                                setImeVal(answers[nextQ.id] ?? '');
                              } else {
                                void handleSubmitPlacement();
                              }
                            }
                          }}
                          placeholder="Gõ chữ Hán bằng bộ gõ Pinyin..."
                          className="w-full px-4 py-2.5 rounded-2xl border-2 border-[#CFE8FF] bg-white font-hanzi text-lg font-bold text-[#3E322C] focus:outline-none focus:border-[#4A90E2]"
                        />
                      ) : (
                        <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
                          {curQ.options.map((opt) => {
                            const selected = answers[curQ.id] === opt;
                            return (
                              <button
                                key={opt}
                                type="button"
                                onClick={() =>
                                  setAnswers((prev) => ({ ...prev, [curQ.id]: opt }))
                                }
                                className={`px-3.5 py-2.5 rounded-2xl border text-left text-xs md:text-sm font-bold transition cursor-pointer ${
                                  selected
                                    ? 'bg-[#CFE8FF] border-[#4A90E2] text-[#1D4E78]'
                                    : 'bg-white hover:bg-[#FBF4E9] border-[#EDE2D3] text-[#3E322C]'
                                }`}
                              >
                                {opt}
                              </button>
                            );
                          })}
                        </div>
                      )}
                    </div>

                    <div className="flex items-center justify-between">
                      <button
                        type="button"
                        disabled={qIdx === 0}
                        onClick={() => {
                          const prevQ = questions[qIdx - 1];
                          setQIdx((i) => i - 1);
                          setImeVal(answers[prevQ?.id] ?? '');
                        }}
                        className="px-4 py-2 rounded-full bg-[#FFFBF5] border border-[#EDE2D3] text-xs font-extrabold text-[#5C4E46] cursor-pointer disabled:opacity-40"
                      >
                        ← Câu trước
                      </button>

                      {qIdx + 1 < questions.length ? (
                        <button
                          type="button"
                          onClick={() => {
                            const nextQ = questions[qIdx + 1];
                            setQIdx((i) => i + 1);
                            setImeVal(answers[nextQ?.id] ?? '');
                          }}
                          className="px-5 py-2 rounded-full bg-[#CFE8FF] hover:bg-[#B8DCFF] border border-[#9CCBFF] text-xs font-extrabold text-[#1D4E78] cursor-pointer"
                        >
                          Câu tiếp →
                        </button>
                      ) : (
                        <button
                          type="button"
                          disabled={busy}
                          onClick={() => void handleSubmitPlacement()}
                          className="px-6 py-2.5 rounded-full bg-[#D8F3DC] hover:bg-[#C0ECC6] border border-[#8AD39B] text-sm font-extrabold text-[#1B4332] cursor-pointer"
                        >
                          {busy ? 'Đang chấm...' : 'Nộp bài kiểm tra'}
                        </button>
                      )}
                    </div>
                  </>
                ) : null}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
