//! Horizon's mod files (`docs/modding/src/how-to/content-mods.md`): content mods (`.hmod`: blocks, items, data and
//! assets, no code), modpacks and, with `index`, the mod registry's index. Code mods are
//! native (docs/modding/src/how-to/native-mods.md).
/// Per-mod limits shared by the config file service and modpack defaults.
pub const CONFIG_BYTES_MAX: u64 = 32 << 20;
/// Files and directories combined, including the mod's own directory.
pub const CONFIG_ENTRIES_MAX: usize = 4096;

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

pub use content::Content;
#[cfg(not(target_arch = "wasm32"))]
pub use manifest::{Capability, Manifest, Package, find};

// wasm32 stubs: the real modules are native-only, but the real `mod_list` is
// compiled for the web too, so it needs the small surface it reads.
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
    use std::io::Read;

    /// The linear memory cap in MiB, matching the native manifest constant.
    pub const MAX_WASM_MEMORY_MIB: u32 = 4096;
    /// The manifest's file name in a `.hmod` or a mod folder.
    pub const MANIFEST: &str = "horizon-mod.toml";

    /// Which installations must carry a package, not the executing host's side.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum Side {
        /// Local content, not compared with the server's mods when joining.
        #[default]
        Client,
        /// Both installations; the server tells clients which version it expects.
        Both,
        /// As a package's side: only the server needs it.
        Server,
        /// Both installations run it, but neither needs the other half.
        BothOptional,
    }

    /// The manifest fields the wasm32-compiled content code reads; the
    /// package/native/wasm payloads stay behind the native-only manifest module.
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
        pub namespaces: Vec<String>,
        pub side: Side,
        pub jar: Vec<()>,
        pub native: Option<()>,
        pub wasm: Option<()>,
        pub wasm_memory_mib: Option<u32>,
    }

    impl Manifest {
        /// The mod's id and the namespaces it adds to.
        pub fn owned_namespaces(&self) -> impl Iterator<Item = &str> {
            std::iter::once(self.id.as_str()).chain(self.namespaces.iter().map(String::as_str))
        }
    }

    /// Why `name` is no plain relative path every platform writes as the file it names.
    pub(crate) fn path_problem(name: &str) -> Option<&'static str> {
        if !name.is_ascii() {
            return Some("entry names must be ASCII");
        }
        if name.starts_with('/') || name.contains(['\\', ':']) {
            return Some("entry names are relative and separated by `/`");
        }
        name.split('/').find_map(|part| {
            if part.is_empty() || part == "." || part == ".." {
                Some("entry names have no empty, `.` or `..` parts")
            } else {
                part_problem(part)
            }
        })
    }

    /// Why a path part names another file, or none, on some platform: a trailing dot
    /// or space (Windows drops them), a `~` (NTFS short names), a Windows device
    /// name whatever its case or extension, or more than 255 bytes.
    pub(crate) fn part_problem(part: &str) -> Option<&'static str> {
        let stem = part.split('.').next().unwrap_or(part).trim_end_matches(' ');
        let stem = stem.to_ascii_lowercase();
        let superscript = ["com", "lpt"].iter().any(|device| {
            stem.strip_prefix(device)
                .is_some_and(|n| ["¹", "²", "³"].contains(&n))
        });
        if part.ends_with(['.', ' ']) {
            Some("no part of an entry name may end in a dot or space, which Windows drops")
        } else if part.contains('~') {
            Some("entry names may not hold `~`, which Windows short names use")
        } else if reserved_mod_id(&stem) || superscript {
            Some("no part of an entry name may be a Windows device name")
        } else if part.len() > 255 {
            Some("no part of an entry name may be longer than 255 bytes")
        } else {
            None
        }
    }

    fn reserved_mod_id(id: &str) -> bool {
        matches!(id, "con" | "prn" | "aux" | "nul")
            || (id.len() == 4
                && (id.starts_with("com") || id.starts_with("lpt"))
                && matches!(id.as_bytes()[3], b'1'..=b'9'))
    }

    /// The shared content-file boundary on wasm32: refuse a type/mode and an
    /// executable header before a caller reads the bytes.
    pub(crate) fn check_file<R: Read>(
        name: &str,
        mode: u32,
        open: impl FnOnce() -> std::io::Result<R>,
    ) -> Result<(), String> {
        if !matches!(mode & 0o170000, 0 | 0o100000) {
            return Err(format!("{name}: unsupported file type"));
        }
        let extension = name
            .rsplit(['/', '\\'])
            .next()
            .and_then(|n| n.rsplit_once('.'));
        let executable = extension.is_some_and(|(_, ext)| {
            [
                "wasm", "exe", "dll", "so", "dylib", "class", "jar", "com", "bat", "cmd", "ps1",
            ]
            .iter()
            .any(|kind| ext.eq_ignore_ascii_case(kind))
        });
        if executable || mode & 0o111 != 0 {
            return Err(format!("{name}: executable content files are not allowed"));
        }
        let mut file = open().map_err(|e| format!("{name}: {e}"))?;
        let mut header = [0u8; 4];
        let mut read = 0;
        while read < header.len() {
            let size = file.read(&mut header[read..]).map_err(|e| format!("{name}: {e}"))?;
            if size == 0 {
                break;
            }
            read += size;
        }
        let executable = matches!(
            &header,
            b"\0asm"
                | b"\x7fELF"
                | b"\xfe\xed\xfa\xce"
                | b"\xce\xfa\xed\xfe"
                | b"\xfe\xed\xfa\xcf"
                | b"\xcf\xfa\xed\xfe"
                | b"\xca\xfe\xba\xbe"
                | b"\xbe\xba\xfe\xca"
        ) || header.starts_with(b"MZ")
            || (header.starts_with(b"#!") && header[2] != b'[');
        if executable {
            return Err(format!("{name}: executable content files are not allowed"));
        }
        Ok(())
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