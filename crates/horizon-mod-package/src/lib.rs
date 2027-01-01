//! Horizon's mod files (`docs/modding/src/how-to/content-mods.md`): content mods (`.hmod`: blocks, items, data and
//! assets, no code), modpacks and, with `index`, the mod registry's index. Code mods are
//! native (docs/modding/src/how-to/native-mods.md).
/// Per-mod limits shared by the config file service and modpack defaults.
pub const CONFIG_BYTES_MAX: u64 = 32 << 20;
/// Files and directories combined, including the mod's own directory.
pub const CONFIG_ENTRIES_MAX: usize = 4096;

#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod content;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod dependencies;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
// pub mod enabled;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
pub mod game_identity;
#[cfg(all(
    feature = "runtime-process",
    any(target_os = "linux", target_os = "macos", windows)
))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
// pub mod holder;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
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
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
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
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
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
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
// pub mod selection;
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_arch = "wasm32"))]
// pub mod skipped_data;

#[cfg(not(target_arch = "wasm32"))]
pub use content::Content;
#[cfg(not(target_arch = "wasm32"))]
pub use manifest::{Capability, Manifest, Package, find};

// wasm32 stubs
#[cfg(target_arch = "wasm32")]
pub mod content {
    pub static DYE_COLORS: &[&str] = &[];
    pub struct FluidLook;
    pub struct FluidModel;
    pub fn namespaced_id(_id: &str) -> bool { false }
}
#[cfg(target_arch = "wasm32")]
pub mod enabled {
    pub struct EnabledMods;
    impl EnabledMods {
        pub fn read(_root: &std::path::Path) -> Result<Self, String> { Ok(Self) }
        pub fn server_ids(&self) -> impl Iterator<Item = &str> { std::iter::empty() }
    }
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
    #[derive(Clone, Debug, Default)]
    pub struct SelectedPackage;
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
// wasm32 stubs: the real modules are native-only, but the real `mod_list` is
// compiled for the web too, so it needs the small surface it reads.
#[cfg(target_arch = "wasm32")]
pub mod manifest {
    /// The linear memory cap in MiB, matching the native manifest constant.
    pub const MAX_WASM_MEMORY_MIB: u32 = 4096;

    /// A mod manifest's descriptive fields, as [`crate::mod_list::ModInfo`] reads them.
    #[derive(Clone, Debug, Default)]
    pub struct Manifest {
        pub id: String,
        pub name: String,
        pub version: String,
        pub authors: Vec<String>,
        pub credits: String,
        pub license: String,
        pub license_url: Option<String>,
        pub homepage: Option<String>,
        pub issues: Option<String>,
        pub default_enabled: bool,
    }
}
#[cfg(target_arch = "wasm32")]
pub use manifest::Manifest;

#[cfg(target_arch = "wasm32")]
pub mod icon {
    /// A package icon: encoded PNG bytes, validated at the native package boundary.
    #[derive(Clone, Debug, Default)]
    pub struct Icon(Vec<u8>);

    impl Icon {
        pub fn parse(bytes: Vec<u8>) -> Result<Self, String> {
            Ok(Self(bytes))
        }
        pub fn bytes(&self) -> &[u8] {
            &self.0
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub mod dependencies {
    //! Structured startup notices, retained for both affected Mods-page rows.

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum NoticeKind {
        Discouraged,
        OverrideDropped,
        OverrideDiscouraged,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Notice {
        pub owner: String,
        pub target: String,
        pub version: Option<String>,
        pub reason: Option<String>,
        pub url: Option<String>,
        pub kind: NoticeKind,
    }

    impl Notice {
        /// A translation key and literal arguments, before the Mods-page note layout.
        pub fn message(&self) -> (String, Vec<String>) {
            let mut args = vec![self.owner.clone(), self.target.clone()];
            let key = match self.kind {
                NoticeKind::Discouraged => {
                    if let Some(version) = &self.version {
                        args.push(version.clone());
                        "horizon.mods.warning.discouraged"
                    } else {
                        "horizon.mods.warning.discouraged_missing"
                    }
                }
                NoticeKind::OverrideDropped => "horizon.mods.warning.override_dropped",
                NoticeKind::OverrideDiscouraged => "horizon.mods.warning.override_discouraged",
            };
            (key.to_owned(), args)
        }
    }
}