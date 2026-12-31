//! Horizon's mod files (`docs/modding/src/how-to/content-mods.md`): content mods (`.hmod`: blocks, items, data and
//! assets, no code), modpacks and, with `index`, the mod registry's index. Code mods are
//! native (docs/modding/src/how-to/native-mods.md).
/// Per-mod limits shared by the config file service and modpack defaults.
pub const CONFIG_BYTES_MAX: u64 = 32 << 20;
/// Files and directories combined, including the mod's own directory.
pub const CONFIG_ENTRIES_MAX: usize = 4096;

#[cfg(not(target_arch = "wasm32"))]
pub mod content;
#[cfg(not(target_arch = "wasm32"))]
pub mod dependencies;
pub mod enabled;
pub mod game_identity;
#[cfg(all(
    feature = "runtime-process",
    any(target_os = "linux", target_os = "macos", windows)
))]
pub mod holder;
pub mod icon;
#[cfg(feature = "index")]
pub mod index;
pub mod install_lock;
pub mod internals;
#[cfg(all(windows, feature = "junction"))]
pub mod junction;
pub mod layouts;
#[cfg(all(
    feature = "runtime-process",
    any(target_os = "linux", target_os = "macos", windows)
))]
pub mod local_control;
#[cfg(feature = "runtime-process")]
pub mod locks;
#[cfg(not(target_arch = "wasm32"))]
pub mod manifest;
pub mod mixins_tool;
pub mod mod_list;
#[cfg(not(target_arch = "wasm32"))]
pub mod modpack;
#[cfg(all(feature = "runtime-process", not(target_arch = "wasm32")))]
pub mod output;
pub mod packages;
pub mod runtime;
#[cfg(feature = "runtime-process")]
pub mod runtime_leases;
#[cfg(feature = "scan")]
pub mod scan;
pub mod sdk;
pub mod selection;
pub mod skipped_data;

#[cfg(not(target_arch = "wasm32"))]
pub use content::Content;
#[cfg(not(target_arch = "wasm32"))]
pub use manifest::{Capability, Manifest, Package, find};

// wasm32 stubs
#[cfg(target_arch = "wasm32")]
pub mod enabled {
    pub const MARKER: &str = "";
}
#[cfg(target_arch = "wasm32")]
pub mod skipped_data {
    pub fn report(_owner: &str, _path: &std::path::Path, _reason: &str) {}
}
#[cfg(target_arch = "wasm32")]
pub mod selection {
    #[derive(Clone, Debug)]
    pub enum Argument {
        Value(String, String),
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
    #[derive(Clone, Debug, Default)]
    pub struct SelectedPackage;
    #[derive(Clone, Debug, Default)]
    pub struct StartupPackages;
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
EOF