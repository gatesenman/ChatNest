fn main() {
    let attributes = tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "get_state",
            "sync_tiles",
            "add_tile",
            "remove_tile",
            "set_toast_icon",
            "reorder_tiles",
            "focus_tile",
            "update_tile",
            "swap_slots",
            "set_theme",
            "update_settings",
            "set_pause",
            "activate_license",
            "deactivate_license",
            "end_trial",
            "restore_trial",
            "set_overlay",
            "reload_tile",
            "restart_tile",
            "open_external",
            "report_tile",
            "cache_site_icon",
            "set_tile_proxy",
            "test_proxy",
            "set_language",
            "pop_out_tile",
            "dock_tile",
        ]),
    );
    tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
