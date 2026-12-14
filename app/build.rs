fn main() {
    let mut attrs = tauri_build::Attributes::new();
    // Release builds embed a requireAdministrator manifest: Windows shows the
    // UAC prompt on every launch, so the app always runs with the rights it
    // needs to manage the zapret service (no "old copy left running" after an
    // elevated relaunch, no privilege errors inside the app). Debug builds
    // stay asInvoker for convenient development.
    if std::env::var("PROFILE").unwrap_or_default() == "release" {
        let mut windows = tauri_build::WindowsAttributes::new();
        windows = windows.app_manifest(include_str!("manifest.admin.xml"));
        attrs = attrs.windows_attributes(windows);
    }
    tauri_build::try_build(attrs).expect("failed to run build script");
}