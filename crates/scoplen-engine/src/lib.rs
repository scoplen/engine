// SPDX-License-Identifier: Apache-2.0

//! Shared Scoplen commands, profile ownership and native runtime.

pub mod account_registration;
pub mod cli;
pub mod commands;
pub mod events;
pub mod file_drop;
pub mod forwards;
pub mod frames;
pub mod generated_open_ssh;
pub mod hosted_sync;
pub mod inventory;
pub mod local_data;
pub mod password_change;
pub mod password_sign_in;
pub mod personal_entry;
pub mod personal_inventory;
pub mod personal_server;
pub mod portable_archives;
pub mod profile_context;
pub mod session_directory_copy;
pub mod session_directory_sync;
pub mod session_editor;
pub mod session_transfers;
pub mod smoke;
pub mod snippets;
pub mod ssh;
pub mod sync_migration;
pub mod team_access_requests;
pub mod team_authoring;
pub mod team_grants;
pub mod team_inventory_import;
pub mod team_ssh;
pub mod teams;
pub mod terminal_profiles;
pub mod window_state;
pub mod workspaces;

use tauri::Manager as _;
use tauri_plugin_dialog::DialogExt as _;
use tauri_specta::Builder;

#[derive(Default)]
struct ForwardShutdown {
    requested: std::sync::atomic::AtomicBool,
    completed: std::sync::atomic::AtomicBool,
}

/// Register shared operations and any commands owned by the host application.
///
/// The host supplies its optional operations here so they are available through
/// the same typed command registry and never appear in standalone builds.
#[macro_export]
macro_rules! workspace_ipc {
    ($($module:ident::$command:ident),* $(,)?) => {{
        use $crate as engine;
        ::tauri_specta::Builder::<::tauri::Wry>::new()
        .commands(::tauri_specta::collect_commands![
            engine::commands::app_info,
            engine::commands::shell_ready,
            engine::commands::paste_text,
            $($module::$command,)*
            engine::account_registration::account_profiles_snapshot,
            engine::account_registration::registration_status,
            engine::account_registration::choose_registration_setup,
            engine::account_registration::stage_registration_setup,
            engine::personal_entry::registration_setup_pending,
            engine::personal_entry::hosted_personal_available,
            engine::personal_entry::hosted_personal_official,
            engine::personal_entry::open_hosted_personal,
            engine::hosted_sync::start_hosted_sync,
            engine::hosted_sync::poll_hosted_sync,
            engine::hosted_sync::cancel_hosted_sync,
            engine::sync_migration::review_local_sync,
            engine::sync_migration::apply_local_sync,
            engine::account_registration::clear_registration_setup,
            engine::account_registration::prepare_account_registration,
            engine::account_registration::save_registration_recovery,
            engine::account_registration::exchange_account_registration,
            engine::account_registration::stop_account_operation,
            engine::account_registration::discard_registration_preparation,
            engine::account_registration::select_account_profile,
            engine::account_registration::install_registered_profile,
            engine::password_sign_in::password_sign_in_status,
            engine::password_sign_in::begin_password_sign_in,
            engine::password_sign_in::exchange_password_sign_in,
            engine::password_sign_in::discard_password_sign_in,
            engine::password_sign_in::install_password_sign_in_profile,
            engine::password_change::password_change_status,
            engine::password_change::begin_password_change,
            engine::password_change::exchange_password_change,
            engine::password_change::discard_password_change,
            engine::forwards::forward_start,
            engine::forwards::forward_list,
            engine::forwards::forward_snapshot,
            engine::forwards::forward_respond,
            engine::forwards::forward_stop,
            engine::forwards::session_forward_list,
            engine::forwards::session_forward_stop,
            engine::ssh::session_respond,
            engine::ssh::session_reserve_transport,
            engine::ssh::session_connect,
            engine::ssh::session_host_sample,
            engine::ssh::session_input,
            engine::snippets::snippets_list,
            engine::snippets::snippets_create,
            engine::snippets::snippets_update,
            engine::snippets::snippets_delete,
            engine::snippets::snippets_prepare,
            engine::snippets::team_snippets,
            engine::snippets::prepare_team_snippet,
            engine::snippets::send_team_snippet,
            engine::terminal_profiles::terminal_profiles_list,
            engine::terminal_profiles::terminal_profiles_create,
            engine::terminal_profiles::terminal_profiles_save,
            engine::terminal_profiles::terminal_profiles_reset_default,
            engine::terminal_profiles::terminal_profiles_delete,
            engine::workspaces::workspaces_list,
            engine::workspaces::workspaces_create,
            engine::workspaces::workspaces_open,
            engine::workspaces::workspaces_delete,
            engine::ssh::session_resize,
            engine::ssh::session_list_files,
            engine::ssh::session_preview_file,
            engine::ssh::session_compare_files,
            engine::session_editor::session_edit_file,
            engine::session_editor::session_editor_snapshot,
            engine::session_editor::session_editor_open,
            engine::session_editor::session_editor_upload,
            engine::session_editor::session_editor_stop,
            engine::session_directory_sync::session_prepare_directory_sync,
            engine::session_directory_sync::session_apply_directory_sync,
            engine::session_directory_sync::session_discard_directory_sync,
            engine::session_directory_copy::session_prepare_directory_copy,
            engine::session_directory_copy::session_enqueue_directory_copy,
            engine::session_directory_copy::session_discard_directory_copy,
            engine::session_transfers::session_transfer_queue,
            engine::session_transfers::session_enqueue_upload,
            engine::session_transfers::session_enqueue_download,
            engine::session_transfers::session_cancel_transfer,
            engine::session_transfers::session_pause_transfer,
            engine::session_transfers::session_resume_transfer,
            engine::session_transfers::session_acknowledge_transfer,
            engine::file_drop::session_arm_file_drop,
            engine::file_drop::session_revoke_file_drop,
            engine::file_drop::session_consume_file_drop,
            engine::file_drop::session_cancel_file_drop,
            engine::ssh::session_create_remote_directory,
            engine::ssh::session_rename_remote_entry,
            engine::ssh::session_delete_remote_entry,
            engine::ssh::session_cancel_file_operation,
            engine::ssh::session_retry_transport,
            engine::ssh::session_stop_reconnecting,
            engine::ssh::session_fail_transport,
            engine::ssh::session_close_transport,
            engine::ssh::session_save_output,
            engine::inventory::session_saved_output,
            engine::inventory::inventory_areas,
            engine::inventory::inventory_groups,
            engine::inventory::inventory_hosts,
            engine::inventory::inventory_parse_quick_connect,
            engine::inventory::inventory_recent_sessions,
            engine::inventory::session_open,
            engine::inventory::session_close,
            engine::inventory::session_reconnect,
            engine::inventory::session_forget,
            engine::inventory::inventory_host,
            engine::inventory::inventory_add_host,
            engine::inventory::inventory_set_favorite,
            engine::inventory::inventory_update_host,
            engine::inventory::inventory_create_group,
            engine::inventory::inventory_update_group,
            engine::inventory::inventory_access_profiles,
            engine::inventory::inventory_forwards,
            engine::inventory::inventory_create_forward,
            engine::inventory::inventory_update_forward,
            engine::inventory::inventory_delete_forward,
            engine::inventory::inventory_create_access_profile,
            engine::inventory::inventory_update_access_profile,
            engine::inventory::inventory_delete_access_profile,
            engine::inventory::inventory_restore_orphaned_host,
            engine::inventory::inventory_restore_orphaned_object,
            engine::inventory::inventory_credentials,
            engine::inventory::inventory_create_credential,
            engine::inventory::inventory_update_credential,
            engine::inventory::inventory_delete_credential,
            engine::inventory::inventory_routes,
            engine::inventory::inventory_create_route,
            engine::inventory::inventory_update_route,
            engine::inventory::inventory_delete_route,
            engine::inventory::inventory_delete_host,
            engine::inventory::inventory_undo_delete,
            engine::inventory::inventory_preview_open_ssh_config,
            engine::inventory::inventory_import_open_ssh_config,
            engine::inventory::inventory_preview_open_ssh_export,
            engine::inventory::inventory_export_open_ssh_config,
            engine::generated_open_ssh::generated_open_ssh_status,
            engine::generated_open_ssh::generated_open_ssh_preview,
            engine::generated_open_ssh::generated_open_ssh_generate,
            engine::generated_open_ssh::generated_open_ssh_clear,
            engine::generated_open_ssh::generated_open_ssh_discard,
            engine::inventory::choose_open_ssh_config,
            engine::inventory::choose_key_file,
            engine::portable_archives::portable_archive_preview,
            engine::portable_archives::portable_archive_import,
            engine::portable_archives::portable_archive_export,
            engine::portable_archives::portable_archive_discard,
            engine::local_data::local_data_status,
            engine::local_data::unlock_local_data,
            engine::local_data::create_local_passphrase,
            engine::local_data::set_local_passphrase,
            engine::local_data::remove_local_passphrase,
            engine::local_data::start_with_empty_local_data,
            engine::personal_server::personal_server_status,
            engine::personal_server::personal_account_snapshot,
            engine::personal_server::query_personal_account,
            engine::personal_server::authenticate_personal_server,
            engine::personal_server::revalidate_retained_device,
            engine::personal_server::personal_sync_key_status,
            engine::personal_server::connect_personal_sync,
            engine::personal_server::personal_sync_background_status,
            engine::teams::teams_page,
            engine::teams::team_capabilities,
            engine::teams::team_assets,
            engine::teams::refresh_team_assets,
            engine::team_authoring::team_authoring_page,
            engine::team_authoring::team_authoring_resource,
            engine::team_authoring::pending_team_authoring,
            engine::team_authoring::prepare_team_authoring,
            engine::team_authoring::submit_team_authoring,
            engine::team_authoring::discard_team_authoring,
            engine::team_authoring::update_team_authoring,
            engine::team_authoring::delete_team_authoring,
            engine::team_authoring::preview_team_simple_rule,
            engine::team_inventory_import::choose_team_inventory_import,
            engine::team_inventory_import::retained_team_inventory_imports,
            engine::team_inventory_import::clear_team_inventory_import_preview,
            engine::team_inventory_import::prepare_team_inventory_import,
            engine::team_inventory_import::pending_team_inventory_import,
            engine::team_inventory_import::submit_team_inventory_import,
            engine::team_inventory_import::review_team_inventory_import,
            engine::team_inventory_import::discard_team_inventory_import,
            engine::team_access_requests::check_team_access_request,
            engine::team_access_requests::team_access_request_page,
            engine::team_access_requests::review_team_access_request,
            engine::team_access_requests::prepare_team_access_request,
            engine::team_access_requests::prepare_team_access_request_action,
            engine::team_access_requests::pending_team_access_request,
            engine::team_access_requests::submit_team_access_request,
            engine::team_access_requests::discard_team_access_request,
            engine::team_access_requests::team_access_request_logins,
            engine::team_grants::team_grants_page,
            engine::team_grants::withdraw_team_grant,
            engine::team_ssh::team_ssh_operations,
            engine::team_ssh::team_user_ca,
            engine::team_ssh::save_team_user_ca_krl,
            engine::team_ssh::prepare_team_user_ca,
            engine::team_ssh::confirm_team_ssh_operation,
            engine::team_ssh::discard_team_ssh_operation,
            engine::teams::team_settings,
            engine::teams::update_team_name,
            engine::teams::pending_team_creation,
            engine::teams::prepare_team_creation,
            engine::teams::submit_team_creation,
            engine::teams::discard_team_creation,
            engine::teams::pending_team_operations,
            engine::teams::prepare_team_invitation,
            engine::teams::preview_team_invitation,
            engine::teams::prepare_team_acceptance,
            engine::teams::prepare_team_dissolution,
            engine::teams::submit_team_operation,
            engine::teams::discard_team_operation,
            engine::teams::reveal_team_invitation_password,
            engine::teams::copy_team_invitation_password,
            engine::teams::copy_team_invitation_link,
            engine::teams::team_invitations,
            engine::teams::team_members,
            engine::teams::confirm_shared_vault_deployment_key,
            engine::teams::shared_vaults_for_review,
            engine::teams::prepare_shared_vault_recipient_review,
            engine::teams::confirm_shared_vault_recipient_review,
            engine::teams::prepare_teammate_key_review,
            engine::teams::choose_teammate_safety_qr,
            engine::teams::confirm_teammate_key_review,
            engine::teams::revoke_team_invitation,
            engine::teams::update_team_member,
            engine::teams::remove_team_member,
            engine::personal_inventory::personal_inventory_status,
            engine::personal_inventory::preview_personal_inventory,
            engine::personal_inventory::synchronize_personal_inventory,
            engine::personal_inventory::restore_personal_inventory,
            engine::personal_inventory::restore_personal_inventory_recovery,
            engine::personal_inventory::query_personal_inventory_history,
            engine::personal_inventory::restore_personal_inventory_history,
        ])
        .events(::tauri_specta::collect_events![
            engine::events::StoreChanged,
            engine::profile_context::ProfileChanged,
            engine::events::SessionChanged,
            engine::events::PersonalSyncChanged,
            engine::personal_entry::RegistrationSetupOpened,
            engine::forwards::ForwardChanged,
            engine::file_drop::SessionFileDrag
        ])
    }};
}

/// The standalone command registry. No desktop updater is linked.
pub fn ipc() -> Builder<tauri::Wry> {
    workspace_ipc!()
}

/// Start the desktop with its own assets, plugins and startup hook.
pub fn run_desktop(
    context: tauri::Context<tauri::Wry>,
    builder: tauri::Builder<tauri::Wry>,
    ipc: Builder<tauri::Wry>,
    setup: fn(&tauri::AppHandle),
) {
    run_native(context, builder, ipc, Some(setup), false);
}

struct DesktopCli {
    ipc: fn() -> Builder<tauri::Wry>,
    context: fn() -> tauri::Context<tauri::Wry>,
    builder: fn() -> tauri::Builder<tauri::Wry>,
    setup: fn(&tauri::AppHandle),
}

// The packaged CLI owns desktop update commands. Defer all native setup until
// a command actually needs a workspace. Direct SSH never opens a WebView.
static DESKTOP: std::sync::OnceLock<DesktopCli> = std::sync::OnceLock::new();

/// Run the CLI bundled with the desktop, including its update commands.
pub fn run_desktop_cli(
    version: &'static str,
    ipc: fn() -> Builder<tauri::Wry>,
    context: fn() -> tauri::Context<tauri::Wry>,
    builder: fn() -> tauri::Builder<tauri::Wry>,
    setup: fn(&tauri::AppHandle),
) -> std::process::ExitCode {
    if DESKTOP.set(DesktopCli { ipc, context, builder, setup }).is_err() {
        eprintln!("The command runtime is already active.");
        return std::process::ExitCode::FAILURE;
    }
    cli::run(version)
}

fn workspace_ipc() -> Builder<tauri::Wry> {
    DESKTOP.get().map_or_else(ipc, |host| (host.ipc)())
}

fn run_workspace(version: &str) -> ! {
    let (mut context, builder, setup) = match DESKTOP.get() {
        Some(host) => ((host.context)(), (host.builder)(), Some(host.setup)),
        #[cfg(feature = "standalone")]
        None => (tauri::generate_context!(), tauri::Builder::default(), None),
        #[cfg(not(feature = "standalone"))]
        None => {
            eprintln!("The host did not provide a workspace context.");
            std::process::exit(1);
        }
    };
    context.package_info_mut().version =
        version.parse().expect("the CLI package has a valid version");
    run_native(context, builder, workspace_ipc(), setup, true);
    std::process::exit(1);
}

fn run_native(
    mut context: tauri::Context<tauri::Wry>,
    builder: tauri::Builder<tauri::Wry>,
    ipc: Builder<tauri::Wry>,
    setup: Option<fn(&tauri::AppHandle)>,
    workspace: bool,
) {
    let smoke = smoke::SmokeTest::from_env();
    #[cfg(windows)]
    let builder = if workspace {
        builder
    } else {
        builder.plugin(tauri_plugin_single_instance::init(|app, arguments, _| {
            personal_entry::open_forwarded_setup(app, arguments);
        }))
    };
    let builder = if workspace {
        let window = &mut context.config_mut().app.windows[0];
        window.visible = false;
        window.focus = false;
        window.skip_taskbar = true;
        window.url = tauri::WebviewUrl::App("workspace.html".into());
        builder.channel_interceptor(cli::workspace::channel)
    } else {
        builder
    };
    builder
        .plugin(tauri_plugin_dialog::init())
        .manage(personal_entry::RegistrationSetupLaunch::at_startup())
        .manage(hosted_sync::PendingSync::default())
        .manage(std::sync::Arc::new(scoplen_client_core::profiles::LocalSyncReviews::default()))
        .manage(smoke)
        .invoke_handler(ipc.invoke_handler())
        .setup(move |app| {
            ipc.mount_events(app);
            // Opening two profile catalogs would invalidate the first process's generation.
            let dir = if let Some(path) = std::env::var_os("SPL_DATA_DIR") {
                std::path::PathBuf::from(path)
            } else { app.path().app_data_dir()? };
            std::fs::create_dir_all(&dir)?;
            let lock = std::fs::File::options().create(true).read(true).write(true).truncate(false).open(dir.join(".workspace.lock"))?;
            if lock.try_lock().is_err() {
                if workspace {
                    eprintln!("The workspace is open. Close the desktop or other workspace session before retrying.");
                    std::process::exit(1);
                }
                app.dialog().message("Another Scoplen workspace session is using this data folder. Close it before continuing.").blocking_show();
                std::process::exit(1);
            }
            app.manage(lock);
            if !workspace {app.state::<smoke::SmokeTest>().arm(app.handle().clone());}
            let local = local_data::LocalDataState::start(app.handle());
            if !workspace && let (Some(store), Some(window)) =
                (local.store(), window_state::main_window(app.handle()))
            {
                window_state::restore(&window, &store);
            }
            app.manage(local);
            let forwards = forwards::ForwardManager::default();
            app.manage(ssh::SessionManager::with_forward_manager(forwards.clone()));
            app.manage(forwards);
            app.manage(ForwardShutdown::default());
            app.manage(inventory::InventoryState::default());
            app.manage(std::sync::Arc::new(portable_archives::PortableArchiveState::default()));
            app.manage(std::sync::Arc::new(generated_open_ssh::GeneratedOpenSshState::default()));
            app.manage(scoplen_client_core::personal_server::PersonalServer::default());
            app.manage(scoplen_client_core::personal_server::TeamAccessRequests::default());
            let background = std::sync::Arc::new(scoplen_client_core::personal_server::PersonalSyncRuntime::default());
            background.set_store(app.state::<local_data::LocalDataState>().store());
            let owner = background.clone();
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                owner.run(&handle.state::<scoplen_client_core::personal_server::PersonalServer>()).await;
            });
            app.manage(background);
            app.manage(std::sync::Arc::new(profile_context::NativeProfiles::default()));
            if let Some(setup) = setup {
                setup(app.handle());
            }
            app.manage(std::sync::Arc::new(
                scoplen_client_core::personal_inventory::PersonalInventorySettings::default(),
            ));
            if workspace {
                let handle = app.handle().clone();
                std::thread::spawn(move || cli::workspace::serve(handle));
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            file_drop::on_window_event(window, event);
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let app = window.app_handle();
                app.state::<std::sync::Arc<profile_context::NativeProfiles>>().cancel_operation(None);
                if let (Some(store), Some(main)) = (
                    app.state::<local_data::LocalDataState>().store(),
                    window_state::main_window(app),
                ) && main.label() == window.label()
                {
                    window_state::save(&main, &store);
                }
            }
        })
        .build(context)
        .expect("the application failed to start")
        .run(|app, event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = &event
                && let [url] = urls.as_slice()
                && url.scheme() == "file"
                && let Ok(path) = url.to_file_path()
                && app.state::<personal_entry::RegistrationSetupLaunch>().offer(path)
            {
                use tauri_specta::Event as _;

                let _ = personal_entry::RegistrationSetupOpened.emit(app);
            }
            if let tauri::RunEvent::ExitRequested { api, code: None, .. } = &event
                && let Some(window) = window_state::main_window(app)
            {
                api.prevent_exit();
                // Route an ordinary application quit through the same final-checkpoint close.
                let _ = window.close();
                return;
            }
            if matches!(event, tauri::RunEvent::Exit | tauri::RunEvent::ExitRequested { .. }) {
                app.state::<std::sync::Arc<scoplen_client_core::personal_server::PersonalSyncRuntime>>().shutdown();
            }
            if let tauri::RunEvent::ExitRequested { api, code, .. } = event {
                use std::sync::atomic::Ordering;

                let shutdown = app.state::<ForwardShutdown>();
                if !shutdown.completed.load(Ordering::Acquire) {
                    api.prevent_exit();
                    if !shutdown.requested.swap(true, Ordering::AcqRel) {
                        if app.state::<forwards::ForwardManager>().shutdown().is_err() {
                            eprintln!("Scoplen could not confirm tunnel admission shutdown.");
                        }
                        let handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            if handle.state::<forwards::ForwardManager>().stop_all().await.is_err() {
                                eprintln!("Scoplen could not confirm tunnel cleanup before exit.");
                            }
                            handle.state::<ForwardShutdown>().completed.store(true, Ordering::Release);
                            handle.exit(code.unwrap_or(0));
                        });
                    }
                }
            }
        });
}

#[cfg(test)]
mod tests {
    #[test]
    fn commands_starting_transfer_workers_are_async() {
        use crate::profile_context::ProfileRequest;
        use crate::ssh::SessionManager;

        // Synchronous commands run on the WebView thread, where starting a Tokio worker panics.
        type Manager = tauri::State<'static, SessionManager>;
        fn transfer<T>(
            _: impl AsyncFnOnce(ProfileRequest, Manager, String, String, String, String) -> T,
        ) {
        }
        fn transport<T>(_: impl AsyncFnOnce(ProfileRequest, Manager, String) -> T) {}

        transfer(crate::session_directory_copy::session_enqueue_directory_copy);
        transfer(crate::session_transfers::session_cancel_transfer);
        transfer(crate::session_transfers::session_resume_transfer);
        transport(crate::ssh::session_retry_transport);
        transport(crate::ssh::session_stop_reconnecting);
        transport(crate::ssh::session_fail_transport);
        transport(crate::ssh::session_close_transport);
    }
}
