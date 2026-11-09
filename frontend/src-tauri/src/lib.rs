pub mod alerts;
pub mod analyze;
#[cfg(target_os = "android")]
mod android;
pub mod builtin;
pub mod collect;
pub mod compare;
pub mod dashboard;
pub mod database;
pub mod discover;
pub mod enrich;
pub mod feed;
pub mod flowsint;
#[cfg(desktop)]
pub mod fresh_install;
pub mod graph;
pub mod indicators;
pub mod investigations;
#[cfg(desktop)]
pub mod live;
/// Android: no live sessions (no capture, Whisper or voices on the phone); what the rest asks of them.
#[cfg(mobile)]
pub mod live {
    pub mod session {
        pub fn busy() -> bool {
            false
        }
        pub fn active() -> Option<String> {
            None
        }
        pub fn model_in_use(_model: &str) -> bool {
            false
        }
    }
}
pub mod llm;
pub mod net;
pub mod prefs;
pub mod providers;
pub mod rag;
pub mod scandals;
pub mod settings;
pub mod spending;
pub mod state;
#[cfg(desktop)]
pub mod tray;
#[cfg(desktop)]
pub mod window_state;
#[cfg(test)]
mod live_tests;


use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "android")]
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("voga"));
    let context = tauri::generate_context!();
    // Before anything opens the database or the webview
    #[cfg(desktop)]
    fresh_install::wipe_once(&context.config().identifier);

    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| tray::show_window(app)))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());

    builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            #[cfg(desktop)]
            {
                window_state::restore(app.handle());
                if let Err(e) = tray::install(app.handle()) {
                    log::error!("Failed to create the tray icon: {e}");
                }
            }
            // The bundled ONNX Runtime (speech detection and voices of live sessions)
            #[cfg(windows)]
            if let Ok(runtime) = app.path().resolve("onnxruntime.dll", tauri::path::BaseDirectory::Resource) {
                match ort::init_from(runtime.to_string_lossy().into_owned()).with_telemetry(false).commit() {
                    Ok(_) => log::info!("ONNX Runtime from {}", runtime.display()),
                    Err(e) => log::error!("Failed to load the ONNX Runtime from {}: {e}", runtime.display()),
                }
            }
            let data_dir = app.path().app_data_dir()?;
            builtin::set_data_dir(data_dir.clone());
            let db_manager = tauri::async_runtime::block_on(database::DatabaseManager::shared(&data_dir))
                .map_err(|e| format!("Failed to open the database: {e}"))?;
            app.manage(state::AppState { db_manager });
            #[cfg(desktop)]
            {
                let pool = app.state::<state::AppState>().db_manager.pool().clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = live::session::recover(&pool).await {
                        log::error!("Failed to close the interrupted live sessions: {e}");
                    }
                });
            }
            collect::scheduler::start(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            #[cfg(desktop)]
            if window.label() == "main" {
                match event {
                    // Closing hides the window: collection goes on from the tray
                    tauri::WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                    tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Moved(_) => window_state::remember(window.app_handle()),
                    _ => {}
                }
            }
            #[cfg(mobile)]
            let _ = (window, event);
        })
        .invoke_handler(tauri::generate_handler![
            settings::get_ai_settings,
            settings::save_ai_settings,
            settings::save_api_key,
            settings::list_ollama_models,
            settings::test_ai_model,
            providers::list_provider_models,
            builtin::commands::builtin_ai_list_models,
            builtin::commands::builtin_ai_download_model,
            builtin::commands::builtin_ai_cancel_download,
            builtin::commands::builtin_ai_delete_model,
            builtin::commands::builtin_ai_get_recommended_model,
            builtin::commands::builtin_ai_computer_profile,
            prefs::get_collect_settings,
            prefs::save_collect_settings,
            investigations::list_investigations,
            investigations::create_investigation,
            investigations::update_investigation,
            investigations::set_investigation_kind,
            investigations::delete_investigation,
            investigations::list_targets,
            investigations::save_target,
            investigations::delete_target,
            investigations::find_official_matches,
            investigations::link_official,
            investigations::list_sources,
            investigations::add_source,
            investigations::update_source,
            investigations::delete_source,
            investigations::run_source_now,
            investigations::collect_status,
            investigations::list_documents,
            investigations::get_document,
            investigations::delete_document,
            compare::compare_investigations,
            compare::compare_summary,
            dashboard::dashboard,
            dashboard::scoreboard,
            scandals::mark_scandal,
            scandals::list_scandals,
            scandals::delete_scandal,
            feed::list_feed,
            feed::mark_read,
            feed::mark_all_read,
            feed::set_document_flags,
            graph::investigation_graph,
            enrich::enrich_entity,
            spending::find_spending,
            spending::follow_spending,
            spending::spending_overview,
            spending::list_spending,
            spending::get_spending,
            alerts::list_alerts,
            alerts::mark_alerts_seen,
            discover::get_discovery,
            discover::save_discovery,
            collect::schedule::get_collect_schedule,
            collect::schedule::save_collect_schedule,
            discover::approve_source,
            discover::reject_source,
            discover::suggest_sources,
            discover::websearch::get_websearch_settings,
            discover::websearch::save_websearch_settings,
            discover::websearch::test_websearch,
            flowsint::get_flowsint_settings,
            flowsint::save_flowsint_settings,
            flowsint::test_flowsint,
            flowsint::create_flowsint_account,
            flowsint::push_to_flowsint,
            flowsint::flowsint_sync,
            flowsint::flowsint_local_status,
            flowsint::flowsint_local_install,
            flowsint::flowsint_local_start,
            flowsint::flowsint_local_stop,
            flowsint::flowsint_local_remove,
            flowsint::open_docker,
            analyze::list_claims,
            analyze::set_finding_status,
            analyze::delete_claim,
            analyze::analysis_status,
            rag::search_documents,
            rag::ask_question,
            rag::list_ask_history,
            rag::get_ask_answer,
            #[cfg(desktop)]
            live::commands::live_status,
            #[cfg(desktop)]
            live::commands::live_save_settings,
            #[cfg(desktop)]
            live::commands::live_start,
            #[cfg(desktop)]
            live::commands::live_stop,
            #[cfg(desktop)]
            live::commands::live_list_sessions,
            #[cfg(desktop)]
            live::commands::live_get_session,
            #[cfg(desktop)]
            live::commands::live_update_session,
            #[cfg(desktop)]
            live::commands::live_delete_session,
            #[cfg(desktop)]
            live::commands::live_resolve_voice,
            #[cfg(desktop)]
            live::commands::live_set_line_voice,
            #[cfg(desktop)]
            live::commands::live_voice_sample,
            #[cfg(desktop)]
            live::commands::live_clip,
            #[cfg(desktop)]
            live::commands::live_set_check_status,
            #[cfg(desktop)]
            live::commands::live_check_now,
            #[cfg(desktop)]
            live::commands::live_detect_person,
            #[cfg(desktop)]
            live::commands::debate_start,
            #[cfg(desktop)]
            live::commands::debate_list,
            #[cfg(desktop)]
            live::commands::debate_people,
            #[cfg(desktop)]
            live::commands::debate_add_participant,
        ])
        .build(context)
        .expect("error while building tauri application")
        .run(|app, event| match event {
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => tray::show_window(app),
            tauri::RunEvent::Exit => {
                #[cfg(desktop)]
                live::session::shutdown();
                builtin::stop_helpers();
                if let Some(state) = app.try_state::<state::AppState>() {
                    tauri::async_runtime::block_on(state.db_manager.cleanup());
                }
            }
            _ => {}
        });
}
