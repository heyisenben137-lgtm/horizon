//! Horizon's mod files (`docs/modding/src/how-to/content-mods.md`): content mods (`.hmod`: blocks, items, data and
//! assets, no code), modpacks and, with `index`, the mod registry's index. Code mods are
//! native (docs/modding/src/how-to/native-mods.md).
/// Per-mod limits shared by the config file service and modpack defaults.
pub const CONFIG_BYTES_MAX: u64 = 32 << 20;
/// Files and directories combined, including the mod's own directory.
pub const CONFIG_ENTRIES_MAX: usize = 4096;

pub mod content;

pub mod dependencies;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
// pub mod enabled;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod game_identity;
pub mod icon;
#[cfg(feature = "index")]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod index;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod install_lock;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod internals;
#[cfg(all(windows, feature = "junction"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod junction;
pub mod layouts;
#[cfg(all(
    feature = "runtime-process",
    any(target_os = "linux", target_os = "macos", windows)
))]
#[cfg(not(target_arch = "wasm32"))]
pub mod local_control;
#[cfg(feature = "runtime-process")]
#[cfg(not(target_arch = "wasm32"))]
pub mod locks;
pub mod manifest;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod mixins_tool;
pub mod mod_list;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod modpack;
#[cfg(all(feature = "runtime-process", not(target_arch = "wasm32")))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
// pub mod output;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod packages;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
// pub mod runtime;
#[cfg(feature = "runtime-process")]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
// pub mod runtime_leases;
#[cfg(feature = "scan")]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod scan;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod sdk;
// pub mod selection;
pub mod skipped_data;

pub use content::Content;
pub use manifest::{Capability, Manifest, Package, find};

// wasm32 stubs: the real modules are native-only, but the real `mod_list` is
// compiled for the web too, so it needs the small surface it reads.
#[cfg(target_arch = "wasm32")]
pub mod enabled {
    #[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    pub struct EnabledMods;
    impl EnabledMods {
        pub fn is_empty(&self) -> bool { true }
    }
    impl EnabledMods {
        pub fn read(_root: &std::path::Path) -> Result<Self, String> { Ok(Self) }
        pub fn server_ids(&self) -> impl Iterator<Item = &str> { std::iter::empty() }
    }
    pub const MARKER: &str = "";
}
#[cfg(target_arch = "wasm32")]
pub mod selection {
    #[derive(Clone, Debug)]
    pub enum Argument {
        Value(String, String),
    }
    impl Default for Argument {
        fn default() -> Self { Argument::Value(String::new(), String::new()) }
    }
    #[derive(Clone, Debug, Default)]
    pub struct LaunchArguments {
        pub rest: Vec<Argument>,
    }
    impl LaunchArguments {
        pub fn for_command(_cmd: &std::process::Command) -> Result<Self, String> {
            Ok(Self::default())
        }
    }
    #[derive(Clone, Debug)]
    pub struct SelectedPackage {
        pub path: std::path::PathBuf,
        pub package: std::sync::Arc<crate::Package>,
    }
    #[derive(Clone, Debug, Default)]
    pub struct StartupPackages;
    /// The platform data folder, shared with launcher command preparation.
    /// wasm32 has no process environment: an empty path, like the launcher's
    /// fallback.
    pub fn data_dir_with<F>(_env: F) -> std::path::PathBuf
    where
        F: Fn(&str) -> Option<std::ffi::OsString>,
    {
        std::path::PathBuf::new()
    }
}
#[cfg(target_arch = "wasm32")]
pub mod runtime {
    pub struct Runtime;
    impl Runtime {
        pub fn packages(&self) -> &() { &() }
    }
}
#[cfg(target_arch = "wasm32")]
pub mod output {
    pub struct Capture;
}
#[cfg(target_arch = "wasm32")]
pub mod holder {
    pub fn enter() {}
    pub fn acquire(_launch: &crate::selection::LaunchArguments) -> Option<crate::output::Capture> {
        None
    }
}
#[cfg(target_arch = "wasm32")]
pub mod runtime_leases {}
