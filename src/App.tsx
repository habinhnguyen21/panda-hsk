import { useCallback, useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from '@tauri-apps/plugin-notification';
import {
  checkAndTriggerReminder,
  checkWeeklyLeaderboardPopup,
  claimVipGift,
  completeTour,
  getActiveLevel,
  getAdaptiveBatch,
  getDailyQuests,
  getDueCountForLevel,
  getLessonBatch,
  getLessonsForLevel,
  getPandaProfile,
  getProgressionState,
  getRoadmapSummary,
  getUserProfile,
  getWeakWordsCount,
  getWordsByLevel,
  markBirthdayShown,
  markDailyCheckinShown,
  markModeCompleted,
  markTest3ReadyNotified,
  markUnlockCelebrationShown,
  markWeeklyLeaderboardShown,
  rateWord,
  recordTypingResult,
  setActiveLevelCmd,
  shouldShowDailyCheckin,
} from './api/tauri';
import pandaBeginnerImg from './assets/panda_beginner.png';
import { CharacterFamilyModal } from './components/CharacterFamilyModal';
import { CoachMarksTour } from './components/CoachMarksTour';
import { DailyCheckinModal } from './components/DailyCheckinModal';
import { HeartShower } from './components/HeartShower';
import { LevelUnlockModal } from './components/LevelUnlockModal';
import { OnboardingWizard } from './components/OnboardingWizard';
import { PandaShopModal } from './components/PandaShopModal';
import { PetalShower } from './components/PetalShower';
import { QuickReviewModal } from './components/QuickReviewModal';
import {
  syncAndFetchCloudLeaderboard,
  syncCurrentWeekQuietly,
} from './utils/leaderboardCloud';
import { SettingsModal } from './components/SettingsModal';
import { TitleBar } from './components/TitleBar';
import { Test3ReadyModal } from './components/Test3ReadyModal';
import { VipWelcomeLetterModal } from './components/VipWelcomeLetterModal';
import { WeeklyLeaderboardModal } from './components/WeeklyLeaderboardModal';
import { WhatsNewModal } from './components/WhatsNewModal';
import { isTest3ReadyForLevel, nextHskLevelLabel } from './utils/test3Ready';
import { useAppVersion } from './utils/useAppVersion';
import { checkIsVipOanh } from './utils/vipCheck';
import { Sidebar } from './components/Sidebar';
import { ActiveLevelContext } from './context/ActiveLevelContext';
import { DictionaryPage } from './pages/DictionaryPage';
import { ExamHubPage } from './pages/ExamHubPage';
import { Hsk79Page } from './pages/Hsk79Page';
import { LearnAndTypePage } from './pages/LearnAndTypePage';
import { OverviewPage } from './pages/OverviewPage';
import { PinyinPage } from './pages/PinyinPage';
import { TranslationPage } from './pages/TranslationPage';
import { WeakWordsPage } from './pages/WeakWordsPage';
import type {
  DailyQuestState,
  LessonSummary,
  LevelProgressState,
  NavTab,
  PandaProfile,
  RoadmapSummary,
  SprintGoal,
  SrsRating,
  UserProfile,
  WordWithSrs,
} from './types';

const IS_DEV = import.meta.env.DEV;

export function App() {
  const [activeTab, setActiveTab] = useState<NavTab>('overview');
  const [selectedLevel, setSelectedLevel] = useState<string>('1');
  const [summary, setSummary] = useState<RoadmapSummary | null>(null);
  const [progression, setProgression] = useState<LevelProgressState[]>([]);
  const [rawDevMode, setRawDevMode] = useState<boolean>(false);
  const devMode = IS_DEV ? rawDevMode : false;
  const handleToggleDevMode = useCallback((next: boolean) => {
    if (IS_DEV) setRawDevMode(next);
  }, []);
  const [words, setWords] = useState<WordWithSrs[]>([]);
  const [lessons, setLessons] = useState<LessonSummary[]>([]);
  const [activeLessonNumber, setActiveLessonNumber] = useState<number>(1);
  const [activeStageReview, setActiveStageReview] = useState<boolean>(false);
  const [currentIndex, setCurrentIndex] = useState<number>(0);
  const [settingsOpen, setSettingsOpen] = useState<boolean>(false);
  const [userProfile, setUserProfile] = useState<UserProfile | null>(null);
  const [tourOpen, setTourOpen] = useState<boolean>(false);
  const [birthdayModalOpen, setBirthdayModalOpen] = useState<boolean>(false);
  const [birthdayPetals, setBirthdayPetals] = useState<boolean>(false);
  const [vipCardOpen, setVipCardOpen] = useState<boolean>(false);
  const [vipCardClaimable, setVipCardClaimable] = useState<boolean>(false);
  const [unlockCelebrationLevel, setUnlockCelebrationLevel] = useState<string | null>(null);
  const [unlockCelebrationIsPreview, setUnlockCelebrationIsPreview] = useState<boolean>(false);
  const [quickReviewOpen, setQuickReviewOpen] = useState<boolean>(false);
  const [checkinOpen, setCheckinOpen] = useState<boolean>(false);
  const [leaderboardOpen, setLeaderboardOpen] = useState<boolean>(false);
  const [leaderboardWeekKey, setLeaderboardWeekKey] = useState<string | undefined>(undefined);
  const appVersion = useAppVersion();
  const [whatsNewOpen, setWhatsNewOpen] = useState<boolean>(false);
  const [test3ReadyLevel, setTest3ReadyLevel] = useState<string | null>(null);
  const [test3ReadyIsPreview, setTest3ReadyIsPreview] = useState<boolean>(false);
  const [reminderBanner, setReminderBanner] = useState<{
    level: number;
    title: string;
    body: string;
  } | null>(null);
  const [autoPlayAudio, setAutoPlayAudio] = useState<boolean>(false);
  const [pandaShopOpen, setPandaShopOpen] = useState<boolean>(false);
  const [pandaProfile, setPandaProfile] = useState<PandaProfile>({
    bamboo_leaves: 0,
    total_earned: 0,
    active_theme: 'cream',
    unlocked_themes: ['cream'],
    streak_freezes: 0,
  });
  const [leafToast, setLeafToast] = useState<string | null>(null);
  const [weakWordsCount, setWeakWordsCount] = useState<number>(0);
  const [dueInLevel, setDueInLevel] = useState<number>(0);
  const [sprintGoal, setSprintGoal] = useState<SprintGoal | null>(null);
  const [dailyQuests, setDailyQuests] = useState<DailyQuestState | null>(null);
  const [requestedSubTab, setRequestedSubTab] = useState<{
    tab: 'main' | 'dictation' | 'sprint' | 'measure_quiz' | 'picture_quiz';
    seq: number;
    returnTo?: 'overview' | 'exam';
  } | null>(null);
  const [levelUpBanner, setLevelUpBanner] = useState<string | null>(null);
  const [familyModal, setFamilyModal] = useState<{
    character: string;
    excludeWordId?: number;
  } | null>(null);

  const triggerUnlockCelebration = useCallback(
    (lvl: string, isPreview = false) => {
      if (!isPreview && userProfile?.shown_unlock_levels?.includes(lvl)) {
        return;
      }
      setUnlockCelebrationIsPreview(isPreview);
      setUnlockCelebrationLevel(lvl);
    },
    [userProfile?.shown_unlock_levels]
  );

  const closeUnlockCelebration = useCallback(
    (lvlToMark: string | null) => {
      setUnlockCelebrationLevel(null);
      if (!unlockCelebrationIsPreview && lvlToMark) {
        void markUnlockCelebrationShown(lvlToMark).then((prof) =>
          setUserProfile(prof)
        );
      }
      setUnlockCelebrationIsPreview(false);
    },
    [unlockCelebrationIsPreview]
  );

  const handleSetActiveLevel = useCallback(async (lvl: string) => {
    setSelectedLevel(lvl);
    setActiveLessonNumber(1);
    setActiveStageReview(false);
    setCurrentIndex(0);
    try {
      await setActiveLevelCmd(lvl);
    } catch (err) {
      console.error('Failed to persist active_level:', err);
    }
  }, []);

  const loadWeakCount = useCallback(async () => {
    try {
      const cnt = await getWeakWordsCount();
      setWeakWordsCount(cnt);
    } catch (err) {
      console.error('Failed to load weak words count:', err);
    }
  }, []);

  const refreshPandaProfile = useCallback(async (_showToastIfGained = true) => {
    try {
      const next = await getPandaProfile();
      setPandaProfile(next);
    } catch (err) {
      console.error('Failed to load panda profile:', err);
    }
  }, []);

  const loadSummary = useCallback(async () => {
    try {
      const [s, prog, savedLvl, weakCnt, prof] = await Promise.all([
        getRoadmapSummary(),
        getProgressionState(),
        getActiveLevel(),
        getWeakWordsCount(),
        getUserProfile(),
      ]);
      setSummary(s);
      setProgression(prog);
      setWeakWordsCount(weakCnt);
      setUserProfile(prof);
      if (savedLvl) {
        setSelectedLevel(savedLvl);
      }
      const dueCnt = await getDueCountForLevel(savedLvl || selectedLevel);
      setDueInLevel(dueCnt);
    } catch (err) {
      console.error('Failed to load roadmap summary:', err);
    }
  }, [selectedLevel]);

  const loadLessonsAndWords = useCallback(
    async (level: string, lessonNum: number, stageRev: boolean) => {
      try {
        if (level === 'all') {
          setLessons([]);
          const payload = await getAdaptiveBatch(level, 'learn', 25);
          setWords(payload.words);
          setCurrentIndex(0);
          return;
        }
        const [lessonList, payload, dueCnt] = await Promise.all([
          getLessonsForLevel(level),
          getLessonBatch(level, lessonNum, stageRev),
          getDueCountForLevel(level),
        ]);
        setLessons(lessonList);
        setWords(payload.words);
        setDueInLevel(dueCnt);
        setCurrentIndex(0);
      } catch (err) {
        console.error('Failed to load lesson words:', err);
      }
    },
    []
  );

  useEffect(() => {
    void loadSummary();
    void refreshPandaProfile(false);
  }, [loadSummary, refreshPandaProfile]);

  useEffect(() => {
    document.documentElement.setAttribute(
      'data-theme',
      pandaProfile.active_theme || 'cream'
    );
  }, [pandaProfile.active_theme]);

  const isHsk6Completed = Boolean(
    progression.find((p) => p.hsk_level === '7-9')?.is_unlocked
  );
  const showHsk79Tab = devMode || isHsk6Completed;

  useEffect(() => {
    if (!showHsk79Tab && activeTab === 'hsk79') {
      setActiveTab('overview');
    }
  }, [showHsk79Tab, activeTab]);

  const runReminderCheck = useCallback(async (forceTest = false) => {
    try {
      const res = await checkAndTriggerReminder(forceTest);
      if (res.settings.lessons_completed_today >= 1 && !forceTest) {
        setReminderBanner(null);
      }
      if (!res.should_notify) return;

      setReminderBanner({
        level: res.level,
        title: res.title,
        body: res.body,
      });

      try {
        let granted = await isPermissionGranted();
        if (!granted) {
          const perm = await requestPermission();
          granted = perm === 'granted';
        }
        if (granted) {
          sendNotification({
            title: res.title,
            body: res.body,
          });
        }
      } catch {
        // Fallback smoothly to in-app pastel banner if OS blocks notifications
      }
    } catch (err) {
      console.error('Reminder check failed:', err);
    }
  }, []);

  useEffect(() => {
    const onAudioWarn = (e: Event) => {
      const msg = (e as CustomEvent<string>).detail;
      if (msg) {
        setLeafToast(msg);
        setTimeout(() => setLeafToast(null), 4500);
      }
    };
    window.addEventListener('panda-audio-warning', onAudioWarn);
    return () => window.removeEventListener('panda-audio-warning', onAudioWarn);
  }, []);

  useEffect(() => {
    void getDailyQuests()
      .then((q) => setDailyQuests(q))
      .catch(() => setDailyQuests(null));
  }, []);

  const handleMarkModeCompleted = useCallback(
    async (mode: string, hskLevel: string, passedThreshold: boolean) => {
      try {
        const res = await markModeCompleted(mode, hskLevel, passedThreshold);
        setDailyQuests(res.quest);
        const [prog] = await Promise.all([
          getProgressionState(),
          getPandaProfile().then((p) => setPandaProfile(p)),
        ]);
        setProgression(prog);
      } catch (err) {
        console.error('Failed to mark mode completed:', err);
      }
    },
    []
  );

  useEffect(() => {
    if (!userProfile?.onboarding_completed) return;
    const activeProg = progression.find((p) => p.hsk_level === selectedLevel);
    if (
      activeProg &&
      !activeProg.test3_passed &&
      !activeProg.test3_ready_notified &&
      isTest3ReadyForLevel(activeProg, selectedLevel)
    ) {
      setTest3ReadyIsPreview(false);
      setTest3ReadyLevel(selectedLevel);
      void isPermissionGranted()
        .then((granted) => {
          if (granted) {
            sendNotification({
              title: 'Đã đủ điều kiện thi nâng cấp!',
              body: `Bạn đã đủ điều kiện thi Test 3 lên ${nextHskLevelLabel(selectedLevel)}!`,
            });
          }
        })
        .catch(() => {});
    }
  }, [progression, selectedLevel, userProfile?.onboarding_completed]);

  useEffect(() => {
    if (!userProfile?.onboarding_completed) return;
    void syncCurrentWeekQuietly();
    void checkWeeklyLeaderboardPopup()
      .then(async (res) => {
        if (res.should_show) {
          setLeaderboardWeekKey(res.target_week_key);
          setLeaderboardOpen(true);
          try {
            const cloud = await syncAndFetchCloudLeaderboard(res.target_week_key);
            if (cloud.top1 && cloud.bottom1) {
              const granted = await isPermissionGranted();
              if (granted) {
                sendNotification({
                  title: `🏆 Tổng kết thi đua tuần ${res.target_week_key}`,
                  body: `Top 1: ${cloud.top1.member_name} (${cloud.top1.score}đ) • Top cuối: ${cloud.bottom1.member_name} (${cloud.bottom1.score}đ) — tuần mới cố lên!`,
                });
              }
            }
          } catch {
            // ignore notification errors
          }
        }
      })
      .catch(() => {});
  }, [userProfile?.onboarding_completed]);

  useEffect(() => {
    if (!userProfile?.onboarding_completed || !appVersion) return;
    try {
      const lastSeen = localStorage.getItem('panda_last_seen_version');
      if (lastSeen !== appVersion) {
        setWhatsNewOpen(true);
      }
    } catch {
      // ignore storage errors
    }
  }, [userProfile?.onboarding_completed, appVersion]);

  useEffect(() => {
    if (!userProfile?.onboarding_completed) return;
    void runReminderCheck(false);
    const interval = setInterval(() => {
      void runReminderCheck(false);
    }, 60_000);
    return () => clearInterval(interval);
  }, [userProfile?.onboarding_completed, runReminderCheck]);

  useEffect(() => {
    let unlistenLearn: (() => void) | undefined;
    let unlistenQuick: (() => void) | undefined;
    void listen('tray-navigate-learn', () => {
      setActiveTab('learn_type');
    }).then((fn) => {
      unlistenLearn = fn;
    });
    void listen('tray-navigate-quick-review', () => {
      setQuickReviewOpen(true);
    }).then((fn) => {
      unlistenQuick = fn;
    });
    return () => {
      unlistenLearn?.();
      unlistenQuick?.();
    };
  }, []);

  useEffect(() => {
    if (!userProfile?.onboarding_completed || !userProfile.is_vip_oanh) return;
    const now = new Date();
    const isSept15 = now.getMonth() === 8 && now.getDate() === 15;
    const yr = now.getFullYear();
    if (isSept15 && userProfile.birthday_shown_year < yr) {
      setBirthdayModalOpen(true);
      setBirthdayPetals(true);
      setTimeout(() => setBirthdayPetals(false), 3200);
    }
  }, [userProfile]);

  useEffect(() => {
    void loadLessonsAndWords(selectedLevel, activeLessonNumber, activeStageReview);
  }, [selectedLevel, activeLessonNumber, activeStageReview, loadLessonsAndWords]);

  const maybeTriggerDailyCheckin = useCallback(async () => {
    try {
      const show = await shouldShowDailyCheckin();
      if (show) {
        setCheckinOpen(true);
        await markDailyCheckinShown();
      }
    } catch {
      // ignore
    }
  }, []);

  const handleRateWord = async (wordId: number, rating: SrsRating) => {
    await rateWord(wordId, rating);
    const promises: Promise<unknown>[] = [loadSummary(), refreshPandaProfile(true)];
    if (selectedLevel !== 'all') {
      promises.push(
        getLessonsForLevel(selectedLevel).then((l) => setLessons(l))
      );
    }
    await Promise.all(promises);
    void maybeTriggerDailyCheckin();
  };

  const handleRecordTyping = async (wordId: number, isCorrect: boolean) => {
    await recordTypingResult(wordId, isCorrect);
    await Promise.all([loadSummary(), refreshPandaProfile(isCorrect)]);
  };

  const jumpToWordInTab = async (word: WordWithSrs, tab: NavTab) => {
    // Ensure word is in current list or reset filter to 'all'
    const idx = words.findIndex((w) => w.id === word.id);
    if (idx >= 0) {
      setCurrentIndex(idx);
      setActiveTab(tab);
      return;
    }
    setSelectedLevel('all');
    const allWords = await getWordsByLevel('all');
    setWords(allWords);
    const foundIdx = allWords.findIndex((w) => w.id === word.id);
    setCurrentIndex(foundIdx >= 0 ? foundIdx : 0);
    setActiveTab(tab);
  };

  return (
    <ActiveLevelContext.Provider
      value={{
        activeLevel: selectedLevel,
        setActiveLevel: (lvl) => void handleSetActiveLevel(lvl),
        progression,
        devMode,
      }}
    >
      <div className="relative z-10 flex flex-col h-screen w-screen bg-transparent text-[#3E322C] overflow-hidden">
        <TitleBar />
        <div className="flex flex-1 min-h-0 w-full overflow-hidden">
        <Sidebar
          activeTab={activeTab}
          onSelectTab={setActiveTab}
          selectedLevel={selectedLevel}
          onSelectLevel={(lvl) => void handleSetActiveLevel(lvl)}
          progression={progression}
          devMode={devMode}
          reviewedToday={summary?.reviewed_today ?? 0}
          dailyGoal={10}
          dueToday={dueInLevel}
          streak={summary?.streak ?? 0}
          weakWordsCount={weakWordsCount}
          pandaProfile={pandaProfile}
          onOpenPandaShop={() => setPandaShopOpen(true)}
          onOpenSettings={() => setSettingsOpen(true)}
        />

        <main className="paper-cute-bg flex-1 min-w-0 h-full overflow-y-auto overflow-x-hidden flex flex-col">
          <div className="w-full max-w-6xl 2xl:max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-4 lg:py-6 flex-1 flex flex-col min-w-0 space-y-3">
            {levelUpBanner && (
              <div className="rounded-2xl bg-[#FFF3B0] border border-[#EED874] px-4 py-2.5 flex flex-wrap items-center justify-between gap-2 text-xs md:text-sm font-extrabold text-[#7A5600]">
                <span>🎉 {levelUpBanner}</span>
                <button
                  onClick={() => setLevelUpBanner(null)}
                  className="px-2.5 py-0.5 rounded-full bg-white border border-[#E5C95C] text-xs cursor-pointer"
                >
                  Đóng
                </button>
              </div>
            )}
            {activeTab === 'overview' && (
              <OverviewPage
                summary={summary}
                progression={progression}
                devMode={devMode}
                userProfile={userProfile}
                dailyQuests={dailyQuests}
                weakWordsCount={weakWordsCount}
                activeLessonNumber={activeLessonNumber}
                activeStageReview={activeStageReview}
                onOpenLesson={(lvl, lessonNum, stageRev) => {
                  if (lvl !== selectedLevel) {
                    setSelectedLevel(lvl);
                    void setActiveLevelCmd(lvl);
                  }
                  if (stageRev) {
                    const lesObj = lessons.find(
                      (x) => x.is_stage_review && x.lesson_number === lessonNum
                    );
                    const sIdx = lesObj?.stage_index ?? Math.max(1, Math.ceil(lessonNum / 5));
                    const target = lvl === '1' || lvl === '2' ? 8 : 10;
                    setSprintGoal({
                      mode: 'stage',
                      level: lvl,
                      stageIndex: sIdx,
                      title: lesObj?.title ?? `Chốt chặng 60s (Bài ${Math.max(1, lessonNum - 4)}–${lessonNum})`,
                      targetCorrect: target,
                    });
                    setRequestedSubTab((prev) => ({
                      tab: 'sprint',
                      seq: (prev?.seq ?? 0) + 1,
                    }));
                    setActiveTab('learn_type');
                    return;
                  }
                  setSprintGoal(null);
                  setActiveLessonNumber(lessonNum);
                  setActiveStageReview(false);
                  setCurrentIndex(0);
                  setRequestedSubTab((prev) => ({
                    tab: 'main',
                    seq: (prev?.seq ?? 0) + 1,
                  }));
                  setActiveTab('learn_type');
                }}
                onStartTest3Sprint={(lvl, targetCorrect) => {
                  if (lvl !== selectedLevel) {
                    setSelectedLevel(lvl);
                    void setActiveLevelCmd(lvl);
                  }
                  setSprintGoal({
                    mode: 'test3',
                    level: lvl,
                    title: `Khởi động 60s mở Test 3 — HSK ${lvl}`,
                    targetCorrect,
                  });
                  setRequestedSubTab((prev) => ({
                    tab: 'sprint',
                    seq: (prev?.seq ?? 0) + 1,
                  }));
                  setActiveTab('learn_type');
                }}
                onOpenStudyTab={(lvl, tab) => {
                  if (lvl !== selectedLevel) {
                    setSelectedLevel(lvl);
                    void setActiveLevelCmd(lvl);
                  }
                  setSprintGoal(null);
                  setRequestedSubTab((prev) => ({
                    tab,
                    seq: (prev?.seq ?? 0) + 1,
                  }));
                  setActiveTab('learn_type');
                }}
                onOpenWeakWords={() => setActiveTab('weak_words')}
                onOpenHsk79={() => {
                  void handleSetActiveLevel('7-9');
                  setActiveTab('hsk79');
                }}
                onOpenPandaShop={() => setPandaShopOpen(true)}
                onOpenCheckin={() => setCheckinOpen(true)}
                onStartQuickReview={() => setQuickReviewOpen(true)}
                onOpenLeaderboard={() => {
                  setLeaderboardWeekKey(undefined);
                  setLeaderboardOpen(true);
                }}
                onOpenExamHub={() => setActiveTab('exam')}
                onSelectLevelAndLearn={(lvl) => {
                  void handleSetActiveLevel(lvl);
                  setActiveTab('learn_type');
                }}
                onProgressionUpdated={(next, unlockedNext) => {
                  setProgression(next);
                  void refreshPandaProfile(true);
                  if (unlockedNext) {
                    void handleSetActiveLevel(unlockedNext);
                    triggerUnlockCelebration(unlockedNext, false);
                    setLevelUpBanner(
                      `Chúc mừng bạn đã lên HSK ${unlockedNext}! Học từ mới, Luyện gõ và Luyện dịch đã tự chuyển sang lộ trình HSK ${unlockedNext} (có xen kẽ ôn lại cấp trước).`
                    );
                  }
                }}
              />
            )}

        {activeTab === 'learn_type' && (
          <LearnAndTypePage
            words={words}
            lessons={lessons}
            activeLessonNumber={activeLessonNumber}
            activeStageReview={activeStageReview}
            onSelectLesson={(lessonNum, stageRev) => {
              if (stageRev) {
                const lesObj = lessons.find(
                  (x) => x.is_stage_review && x.lesson_number === lessonNum
                );
                const sIdx = lesObj?.stage_index ?? Math.max(1, Math.ceil(lessonNum / 5));
                const target = selectedLevel === '1' || selectedLevel === '2' ? 8 : 10;
                setSprintGoal({
                  mode: 'stage',
                  level: selectedLevel,
                  stageIndex: sIdx,
                  title: lesObj?.title ?? `Chốt chặng 60s (Bài ${Math.max(1, lessonNum - 4)}–${lessonNum})`,
                  targetCorrect: target,
                });
                setRequestedSubTab((prev) => ({
                  tab: 'sprint',
                  seq: (prev?.seq ?? 0) + 1,
                }));
                return;
              }
              setSprintGoal(null);
              setActiveLessonNumber(lessonNum);
              setActiveStageReview(false);
              setCurrentIndex(0);
            }}
            devMode={devMode}
            currentIndex={currentIndex}
            onChangeIndex={setCurrentIndex}
            selectedLevel={selectedLevel}
            streak={summary?.streak ?? 0}
            onRateWord={handleRateWord}
            onRecordTyping={handleRecordTyping}
            onSelectCharacter={(ch, wordId) =>
              setFamilyModal({ character: ch, excludeWordId: wordId })
            }
            onOpenWeakWords={() => setActiveTab('weak_words')}
            onWeakWordsChanged={() => void loadWeakCount()}
            onStatsUpdated={() => {
              void loadSummary();
              void refreshPandaProfile(true);
            }}
            sprintGoal={sprintGoal}
            requestedSubTab={requestedSubTab}
            onClearSprintGoal={() => setSprintGoal(null)}
            dailyQuests={dailyQuests}
            onMarkModeCompleted={(mode, lvl, passed) =>
              void handleMarkModeCompleted(mode, lvl, passed)
            }
            onGoToOverview={() => setActiveTab('overview')}
            onGoToExamHub={() => setActiveTab('exam')}
            modalOpen={settingsOpen || pandaShopOpen || Boolean(familyModal)}
          />
        )}

        {activeTab === 'translation' && (
          <TranslationPage
            selectedLevel={selectedLevel}
            onStatsUpdated={() => void loadSummary()}
          />
        )}

        {activeTab === 'pinyin' && <PinyinPage />}

        {activeTab === 'dictionary' && (
          <DictionaryPage
            selectedLevel={selectedLevel}
            onSelectCharacter={(ch, wordId) =>
              setFamilyModal({ character: ch, excludeWordId: wordId })
            }
          />
        )}

        {activeTab === 'exam' && (
          <ExamHubPage
            progression={progression}
            devMode={devMode}
            onStartTest3Sprint={(lvl, targetCorrect) => {
              if (lvl !== selectedLevel) {
                setSelectedLevel(lvl);
                void setActiveLevelCmd(lvl);
              }
              setSprintGoal({
                mode: 'test3',
                level: lvl,
                title: `Khởi động 60s mở Test 3 — HSK ${lvl}`,
                targetCorrect,
              });
              setRequestedSubTab((prev) => ({
                tab: 'sprint',
                seq: (prev?.seq ?? 0) + 1,
                returnTo: 'exam',
              }));
              setActiveTab('learn_type');
            }}
            onOpenStudyTab={(lvl, tab) => {
              if (lvl !== selectedLevel) {
                setSelectedLevel(lvl);
                void setActiveLevelCmd(lvl);
              }
              setSprintGoal(null);
              setRequestedSubTab((prev) => ({
                tab,
                seq: (prev?.seq ?? 0) + 1,
                returnTo: 'exam',
              }));
              setActiveTab('learn_type');
            }}
            onSelectLevelAndLearn={(lvl) => {
              void handleSetActiveLevel(lvl);
              setActiveTab('learn_type');
            }}
            onProgressionUpdated={(next, unlockedNext) => {
              setProgression(next);
              void refreshPandaProfile(true);
              if (unlockedNext) {
                void handleSetActiveLevel(unlockedNext);
                triggerUnlockCelebration(unlockedNext, false);
                setLevelUpBanner(
                  `Chúc mừng bạn đã lên HSK ${unlockedNext}! Học từ mới, Luyện gõ và Luyện dịch đã tự chuyển sang lộ trình HSK ${unlockedNext} (có xen kẽ ôn lại cấp trước).`
                );
              }
            }}
          />
        )}

        {activeTab === 'weak_words' && (
          <WeakWordsPage
            activeLevel={selectedLevel}
            onOpenCharacterFamily={(ch, wordId) =>
              setFamilyModal({ character: ch, excludeWordId: wordId })
            }
            onWeakWordsChanged={() => {
              void loadWeakCount();
              void refreshPandaProfile(true);
            }}
          />
        )}

        {activeTab === 'hsk79' && showHsk79Tab && (
          <Hsk79Page
            summary={summary}
            progression={progression}
            devMode={devMode}
            onOpenLesson={(lvl, lessonNum, stageRev) => {
              if (lvl !== selectedLevel) {
                setSelectedLevel(lvl);
                void setActiveLevelCmd(lvl);
              }
              setSprintGoal(null);
              setActiveLessonNumber(lessonNum);
              setActiveStageReview(stageRev);
              setCurrentIndex(0);
              setRequestedSubTab((prev) => ({
                tab: 'main',
                seq: (prev?.seq ?? 0) + 1,
              }));
              setActiveTab('learn_type');
            }}
            onStartLearn={() => {
              void handleSetActiveLevel('7-9');
              setActiveTab('learn_type');
            }}
            onStartTranslation={() => {
              void handleSetActiveLevel('7-9');
              setActiveTab('translation');
            }}
            onStartDictionary={() => {
              void handleSetActiveLevel('7-9');
              setActiveTab('dictionary');
            }}
            onProgressionUpdated={(next) => {
              setProgression(next);
              void refreshPandaProfile(true);
            }}
          />
        )}
        </div>
      </main>

      {leafToast && (
        <div className="fixed bottom-5 right-5 z-50 px-4 py-2 rounded-full bg-[#D8F3DC] border-2 border-[#8AD39B] text-sm font-extrabold text-[#1B4332] shadow-md animate-bounce">
          {leafToast}
        </div>
      )}

      <PandaShopModal
        isOpen={pandaShopOpen}
        onClose={() => setPandaShopOpen(false)}
        profile={pandaProfile}
        devMode={devMode}
        onProfileUpdated={setPandaProfile}
      />

      <SettingsModal
        isOpen={settingsOpen}
        onClose={() => setSettingsOpen(false)}
        devMode={devMode}
        onToggleDevMode={handleToggleDevMode}
        autoPlayAudio={autoPlayAudio}
        onToggleAutoPlayAudio={setAutoPlayAudio}
        userProfile={userProfile}
        onReplayTour={() => setTourOpen(true)}
        onReplayVipCard={() => {
          setVipCardClaimable(false);
          setVipCardOpen(true);
        }}
        onProfileResetForRename={(prof) => setUserProfile(prof)}
        onOpenWhatsNew={() => setWhatsNewOpen(true)}
        onPreviewUnlockModal={(lvl) => triggerUnlockCelebration(lvl, true)}
        onPreviewCheckin={() => setCheckinOpen(true)}
        onPreviewTest3Ready={() => {
          setTest3ReadyIsPreview(true);
          setTest3ReadyLevel(selectedLevel === 'all' ? '1' : selectedLevel);
        }}
        onTestReminder={() => void runReminderCheck(true)}
        onBackupRestored={() => {
          void loadSummary();
          void loadLessonsAndWords(selectedLevel, activeLessonNumber, activeStageReview);
          void refreshPandaProfile(false);
        }}
      />

      {userProfile && !userProfile.onboarding_completed && (
        <OnboardingWizard
          initialProfile={userProfile}
          onCompleteBeginner={(prof) => {
            setUserProfile(prof);
            setSelectedLevel('1');
            void loadSummary();
            void loadLessonsAndWords('1', 1, false);
            setTourOpen(true);
          }}
          onCompletePlacement={(res) => {
            setUserProfile(res.profile);
            setProgression(res.progress);
            setSelectedLevel(res.assigned_level);
            setActiveLessonNumber(1);
            setActiveStageReview(false);
            void loadSummary();
            void loadLessonsAndWords(res.assigned_level, 1, false);
          }}
        />
      )}

      <PetalShower active={birthdayPetals} />
      <HeartShower active={vipCardOpen} />

      <VipWelcomeLetterModal
        isOpen={vipCardOpen}
        onClose={() => {
          setVipCardOpen(false);
          if (vipCardClaimable) {
            setVipCardClaimable(false);
            void claimVipGift().then((p) => {
              setUserProfile(p);
            });
          }
        }}
      />

      {birthdayModalOpen && (
        <div className="fixed inset-0 z-[65] bg-black/35 backdrop-blur-[2px] flex items-center justify-center p-4">
          <div className="w-full max-w-md rounded-3xl bg-[#FFF7FA] border-2 border-[#F6ADC0] p-6 shadow-xl text-center space-y-4">
            <div className="text-4xl">🎂🌸🐼</div>
            <h2 className="text-xl font-extrabold text-[#7A1C35]">
              Chúc mừng sinh nhật Lâm Oanh!
            </h2>
            <p className="text-sm font-semibold text-[#5C4E46] leading-relaxed">
              Chúc Lâm Oanh tuổi mới thật nhiều niềm vui, luôn rạng rỡ và sớm chinh phục mục tiêu HSK cùng bé Panda nhé — <strong>520 (我爱你)</strong>!
            </p>
            <button
              type="button"
              onClick={() => {
                setBirthdayModalOpen(false);
                void markBirthdayShown(new Date().getFullYear()).then((p) =>
                  setUserProfile(p)
                );
              }}
              className="w-full px-6 py-2.5 rounded-full bg-[#FFD6E0] hover:bg-[#FFC2D1] border border-[#F6ADC0] text-sm font-extrabold text-[#7A1C35] cursor-pointer"
            >
              Cảm ơn Panda 🌸
            </button>
          </div>
        </div>
      )}

      <LevelUnlockModal
        level={unlockCelebrationLevel}
        displayName={userProfile?.display_name}
        onEnterLevel={(lvl) => {
          closeUnlockCelebration(lvl);
          void handleSetActiveLevel(lvl);
          setActiveTab(lvl === '7-9' ? 'hsk79' : 'learn_type');
        }}
        onStayOverview={() => {
          closeUnlockCelebration(unlockCelebrationLevel);
          setActiveTab('overview');
        }}
      />

      {reminderBanner && (
        <div className="fixed bottom-5 right-5 z-[90] max-w-md w-[calc(100vw-2.5rem)] rounded-3xl bg-[#FFFDF7] border-2 border-[#F59A6E] shadow-xl p-4 flex items-center gap-3">
          <img
            src={pandaBeginnerImg}
            alt="Panda nhắc học"
            className="w-14 h-14 object-contain shrink-0"
          />
          <div className="min-w-0 flex-1 space-y-1.5">
            <div className="flex items-center justify-between gap-2">
              <span className="px-2 py-0.5 rounded-full bg-[#FFE8D6] border border-[#F59A6E] text-[10px] font-extrabold text-[#9A3412]">
                Nhắc học · Cấp {Math.min(5, reminderBanner.level)}/5
              </span>
              <button
                type="button"
                aria-label="Đóng nhắc nhở"
                onClick={() => setReminderBanner(null)}
                className="text-xs font-extrabold text-[#7C6E66] hover:text-[#3E322C] cursor-pointer px-1"
              >
                ×
              </button>
            </div>
            <p className="text-xs font-bold text-[#3E322C] leading-snug">
              {reminderBanner.body}
            </p>
            <button
              type="button"
              onClick={() => {
                setReminderBanner(null);
                setActiveTab('learn_type');
              }}
              className="inline-flex items-center gap-1 px-3.5 py-1.5 rounded-full bg-[#52B788] hover:bg-[#40916C] text-white text-xs font-extrabold cursor-pointer shadow-2xs"
            >
              Học ngay 1 bài →
            </button>
          </div>
        </div>
      )}

      {leaderboardOpen && (
        <WeeklyLeaderboardModal
          initialWeekKey={leaderboardWeekKey}
          onClose={() => {
            setLeaderboardOpen(false);
            void markWeeklyLeaderboardShown();
          }}
          onStartLearning={() => setActiveTab('learn_type')}
        />
      )}

      <WhatsNewModal
        isOpen={whatsNewOpen}
        version={appVersion}
        onClose={() => {
          setWhatsNewOpen(false);
          try {
            localStorage.setItem('panda_last_seen_version', appVersion);
          } catch {
            // ignore storage errors
          }
        }}
      />

      <Test3ReadyModal
        level={test3ReadyLevel}
        displayName={userProfile?.display_name}
        onGoToExam={() => {
          const lvl = test3ReadyLevel;
          const isPrev = test3ReadyIsPreview;
          setTest3ReadyLevel(null);
          setTest3ReadyIsPreview(false);
          if (lvl && !isPrev) {
            void markTest3ReadyNotified(lvl).then(() =>
              setProgression((prev) =>
                prev.map((p) =>
                  p.hsk_level === lvl ? { ...p, test3_ready_notified: true } : p
                )
              )
            );
          }
          setActiveTab('exam');
        }}
        onDismiss={() => {
          const lvl = test3ReadyLevel;
          const isPrev = test3ReadyIsPreview;
          setTest3ReadyLevel(null);
          setTest3ReadyIsPreview(false);
          if (lvl && !isPrev) {
            void markTest3ReadyNotified(lvl).then(() =>
              setProgression((prev) =>
                prev.map((p) =>
                  p.hsk_level === lvl ? { ...p, test3_ready_notified: true } : p
                )
              )
            );
          }
        }}
      />

      <QuickReviewModal
        isOpen={quickReviewOpen}
        activeLevel={selectedLevel}
        onClose={() => setQuickReviewOpen(false)}
        onCompleted={() => {
          setReminderBanner(null);
          void loadSummary();
          void refreshPandaProfile(true);
          void maybeTriggerDailyCheckin();
        }}
        onGoToFullLesson={() => {
          setQuickReviewOpen(false);
          setActiveTab('learn_type');
        }}
      />

      <DailyCheckinModal
        isOpen={checkinOpen}
        onClose={() => setCheckinOpen(false)}
      />

      <CoachMarksTour
        isOpen={tourOpen}
        onFinish={() => {
          setTourOpen(false);
          void completeTour().then((p) => {
            setUserProfile(p);
            const vipCheck = checkIsVipOanh(p.display_name, p.birth_date);
            if ((p.is_vip_oanh || vipCheck.isVip) && !p.vip_gift_claimed) {
              setVipCardClaimable(true);
              setVipCardOpen(true);
            }
          });
        }}
      />

      <CharacterFamilyModal
        initialCharacter={familyModal?.character ?? null}
        excludeWordId={familyModal?.excludeWordId}
        onClose={() => setFamilyModal(null)}
        onOpenCard={(w) => void jumpToWordInTab(w, 'learn_type')}
        onOpenTyping={(w) => void jumpToWordInTab(w, 'learn_type')}
      />
        </div>
      </div>
    </ActiveLevelContext.Provider>
  );
}

export default App;
