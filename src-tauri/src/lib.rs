pub mod commands;
pub mod db;
pub mod exam_generator;
pub mod models;
pub mod points;

use db::{init_split_db, DbState};
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, WindowEvent,
};

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Unable to resolve app data dir: {e}"))?;
            let user_db_path = app_data_dir.join("user.db");
            let content_db_path = app_data_dir.join("content.db");
            let legacy_db_path = app_data_dir.join("panda_hsk.db");
            let resource_content_db = app
                .path()
                .resource_dir()
                .ok()
                .map(|d| d.join("content.db"));
            let conn = init_split_db(
                &user_db_path,
                &content_db_path,
                resource_content_db.as_deref(),
                Some(&legacy_db_path),
            )?;
            app.manage(DbState(Mutex::new(conn)));

            // Build System Tray
            let open_i = MenuItem::with_id(app, "open", "Mở Panda HSK 3.0", true, None::<&str>)?;
            let learn_i = MenuItem::with_id(app, "learn", "Vào học ngay", true, None::<&str>)?;
            let quick_i = MenuItem::with_id(app, "quick_review", "Ôn nhanh 3 phút", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Thoát hoàn toàn", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&open_i, &learn_i, &quick_i, &quit_i])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .tooltip("Panda HSK 3.0")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main_window(app),
                    "learn" => {
                        show_main_window(app);
                        let _ = app.emit("tray-navigate-learn", ());
                    }
                    "quick_review" => {
                        show_main_window(app);
                        let _ = app.emit("tray-navigate-quick-review", ());
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let state = window.state::<DbState>();
                    let should_hide = state
                        .0
                        .lock()
                        .map(|c| commands::should_minimize_to_tray_internal(&c))
                        .unwrap_or(true);
                    if should_hide {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_roadmap_summary,
            commands::get_words_by_level,
            commands::search_words_fts,
            commands::get_measure_words,
            commands::rate_word,
            commands::record_typing_result,
            commands::import_words_json,
            commands::get_audio_cache_info,
            commands::read_cached_audio,
            commands::get_or_fetch_tts,
            commands::import_audio_pack,
            commands::clear_audio_cache,
            commands::get_progression_state,
            commands::generate_level_test,
            commands::submit_test_result,
            commands::get_exam_test,
            commands::generate_exam_test,
            commands::submit_exam_attempt,
            commands::import_exam_json,
            commands::get_character_family,
            commands::get_translation_batch,
            commands::record_translation_result,
            commands::get_active_level,
            commands::set_active_level,
            commands::get_adaptive_batch,
            commands::get_weak_words,
            commands::get_weak_words_count,
            commands::resolve_weak_word,
            commands::record_sprint_wrong,
            commands::save_sprint_result,
            commands::get_sprint_best,
            commands::get_confusable_pairs,
            commands::get_panda_profile,
            commands::unlock_panda_theme,
            commands::apply_panda_theme,
            commands::export_user_backup,
            commands::import_user_backup,
            commands::record_dictation_result,
            commands::get_lessons_for_level,
            commands::get_lesson_batch,
            commands::get_due_count_for_level,
            commands::get_confusable_for_word,
            commands::get_sprint_words_for_stage,
            commands::get_user_profile,
            commands::save_onboarding_profile,
            commands::accept_terms_and_finish_onboarding,
            commands::complete_tour,
            commands::generate_placement_test,
            commands::submit_placement_result,
            commands::claim_vip_gift,
            commands::reset_onboarding_for_rename,
            commands::mark_birthday_shown,
            commands::mark_unlock_celebration_shown,
            commands::dev_add_bamboo_leaves,
            commands::dev_reset_bamboo_leaves,
            commands::get_reminder_settings,
            commands::update_reminder_settings,
            commands::mark_lesson_completed_today,
            commands::check_and_trigger_reminder,
            commands::get_minimize_to_tray,
            commands::set_minimize_to_tray,
            commands::get_study_heatmap,
            commands::get_dialogues_by_level,
            commands::lookup_word_exact,
            commands::add_word_to_weak_list,
            commands::get_quick_review_session,
            commands::complete_quick_review,
            commands::get_measure_word_quiz,
            commands::record_measure_quiz_result,
            commands::get_picture_quiz_words,
            commands::record_picture_quiz_result,
            commands::should_show_daily_checkin,
            commands::mark_daily_checkin_shown,
            commands::get_daily_quests,
            commands::mark_mode_completed,
            commands::get_weekly_leaderboard,
            commands::export_my_weekly_code,
            commands::import_friend_weekly_code,
            commands::delete_leaderboard_member,
            commands::check_weekly_leaderboard_popup,
            commands::mark_weekly_leaderboard_shown,
            commands::get_recent_exam_attempts,
            commands::get_exam_history,
            commands::get_exam_attempt_detail,
            commands::get_hsk30_mock_exam,
            commands::submit_hsk30_mock_exam,
            commands::get_leaderboard_sync_payload,
            commands::set_leaderboard_cloud_config,
            commands::mark_test3_ready_notified,
            commands::get_vocab_hub_counts,
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
