//! Horizon's mod files (`docs/modding/src/how-to/content-mods.md`): content mods (`.hmod`: blocks, items, data and
//! assets, no code), modpacks and, with `index`, the mod registry's index. Code mods are
//! native (docs/modding/src/how-to/native-mods.md).
//!
//! On `wasm32` there is no local file system to unpack mod packs into, so the modules that
//! read/modify files (`content`, `dependencies`, `manifest`, `modpack`, `index`, `sdk`,
//! `selection`, `runtime`, `runtime_leases`) are disabled and replaced by minimal stubs
//! below. The types and functions `horizon-client` etc. still call are kept as empty
//! structures or dummy functions so nothing downstream fails to compile.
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
    not(target_arch = "wasm32"),
    any(target_os = "linux", target_os = "macos", windows)
))]
pub mod holder;
pub mod icon;
#[cfg(all(feature = "index", not(target_arch = "wasm32")))]
pub mod index;
pub mod install_lock;
pub mod internals;
#[cfg(all(windows, feature = "junction"))]
pub mod junction;
pub mod layouts;
#[cfg(all(
    feature = "runtime-process",
    not(target_arch = "wasm32"),
    any(target_os = "linux", target_os = "macos", windows)
))]
pub mod local_control;
#[cfg(all(feature = "runtime-process", not(target_arch = "wasm32")))]
pub mod locks;
pub mod mixins_tool;
pub mod mod_list;
#[cfg(not(target_arch = "wasm32"))]
pub mod modpack;
#[cfg(all(feature = "runtime-process", not(target_arch = "wasm32")))]
pub mod output;
pub mod packages;
#[cfg(not(target_arch = "wasm32"))]
pub mod runtime;
#[cfg(all(feature = "runtime-process", not(target_arch = "wasm32")))]
pub mod runtime_leases;
#[cfg(feature = "scan")]
pub mod scan;
#[cfg(not(target_arch = "wasm32"))]
pub mod sdk;
#[cfg(not(target_arch = "wasm32"))]
pub mod selection;
pub mod skipped_data;

pub use content::Content;
#[cfg(not(target_arch = "wasm32"))]
pub use manifest::{Capability, Manifest, Package, find};
#[cfg(target_arch = "wasm32")]
pub use manifest::{Capability, Manifest, Package, find};

// wasm32 stubs: only the items the rest of the game still references on this target.
#[cfg(target_arch = "wasm32")]
pub mod manifest {
    //! Stub of the manifest module: enough types for callers that never actually read a
    //! package off disk on wasm32.

    pub const MANIFEST: &str = "horizon-mod.toml";
    pub const WASM: &str = "mod.wasm";
    pub const MAX_MANIFEST: u64 = 32 << 20;
    pub const MAX_WASM_MEMORY_MIB: u32 = 4096;

    /// Where the mod's files live in the platform data folder (native only; unused on wasm32).
    pub mod uses {}

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Internal {
        pub path: String,
        pub kind: Option<String>,
        pub hash: Option<String>,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub enum Side {
        Both,
        BothOptional,
        Client,
        Server,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Capability {
        Registries,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Property {
        pub name: String,
        pub value: String,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Manifest {
        pub id: String,
        pub name: String,
        pub version: String,
        pub description: String,
        pub side: Side,
        pub capabilities: Vec<Capability>,
        pub namespaces: Vec<String>,
        pub jar: Vec<JarRef>,
        pub native: Option<Native>,
        pub wasm: Option<Wasm>,
        pub default_enabled: bool,
        pub properties: std::collections::BTreeMap<String, Property>,
        pub builtin: bool,
    }

    impl Manifest {
        /// Namespaces declared by this mod besides its own id.
        pub fn owned_namespaces(&self) -> Vec<String> {
            self.namespaces.clone()
        }
        /// Parse a manifest from text (stub: always succeeds on wasm32).
        pub fn parse(_text: &str) -> Result<Self, String> {
            Ok(Self::default())
        }
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct JarRef {
        pub id: String,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum JarInputsError {}

    impl std::fmt::Display for JarInputsError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match *self {}
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub struct MissingJar {
        pub id: String,
    }

    /// How strictly a package's rules are applied (stub).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum Rules {
        Current,
        Built,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Native {
        pub id: String,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Wasm {}

    /// A validated package (stub: never actually read off disk on wasm32).
    #[derive(Clone, Debug)]
    pub struct Package {
        pub manifest: Manifest,
        pub icon: Option<crate::icon::Icon>,
        pub layouts: crate::layouts::Layouts,
    }

    impl Package {
        /// Write a package from a manifest and source files (stub: unavailable on wasm32).
        pub fn write_files(_manifest: &str, _files: &[(&str, &[u8])]) -> Result<Self, String> {
            Err("package I/O is unavailable on wasm32".into())
        }
        pub fn read(_path: &std::path::Path) -> Result<Self, String> {
            Err("package I/O is unavailable on wasm32".into())
        }
        pub fn is_native(&self) -> bool {
            self.manifest.native.is_some()
        }
    }

    /// Scan a directory for package candidates (stub: none on wasm32).
    pub fn find(_path: &std::path::Path) -> Vec<std::path::PathBuf> {
        Vec::new()
    }

    /// Run a closure over every item (stub: no items on wasm32).
    pub fn run_together<T: Sync, R: Send + Default>(_items: &[T], _run: impl Fn(&T) -> R + Sync) -> Vec<R> {
        Vec::new()
    }

    /// Whether `id` looks like a valid mod id (stub: accept everything).
    pub fn valid_mod_id(_id: &str) -> bool {
        true
    }
}


#[cfg(target_arch = "wasm32")]
pub mod content {
    //! Stub of the content module: the types the world renderer and the gameplay library
    //! reference as type aliases, never actually instantiated off disk on wasm32.

    use std::collections::BTreeMap;

    /// A declared block (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Block {
        pub id: String,
        pub template: String,
        pub properties: BlockProperties,
    }

    /// What a declared block changes from its template (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct BlockProperties {
        pub hardness: Option<f32>,
        pub explosion_resistance: Option<f32>,
        pub light: Option<u8>,
        pub dynamic_light: Option<bool>,
        pub requires_tool: Option<bool>,
        pub friction: Option<f32>,
        pub map_color: Option<u8>,
        pub sounds: Option<String>,
        pub random_ticks: Option<RandomTicks>,
        pub render_shape: Option<RenderShape>,
        pub push_reaction: Option<PushReaction>,
        pub occludes: Option<bool>,
        pub destroy_overlay: Option<bool>,
        pub instrument: Option<NoteInstrument>,
        pub ignited_by_lava: Option<bool>,
        pub replaceable: Option<bool>,
        pub skip_same_block_faces: Option<bool>,
        pub redstone_conductor: Option<bool>,
    }

    /// Vanilla's piston push reaction (stub).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum PushReaction {
        PushPull,
        Push,
        Popped,
        Immoveable,
        IgnoreEntity,
    }

    /// How the block is drawn (stub).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum RenderShape {
        Model,
        EntityblockAnimated,
        Invisible,
    }

    /// Vanilla's `NoteBlockInstrument` (stub).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum NoteInstrument {
        Harp,
        Basedrum,
        Snare,
        Hat,
        Bass,
        Flute,
        Bell,
        Guitar,
        Chime,
        Xylophone,
        IronXylophone,
        CowBell,
        Didgeridoo,
        Bit,
        Banjo,
        Pling,
        Trumpet,
        TrumpetExposed,
        TrumpetOxidized,
        TrumpetWeathered,
        Zombie,
        Skeleton,
        Creeper,
        Dragon,
        WitherSkeleton,
        Piglin,
        CustomHead,
    }

    /// Which states tick randomly (stub).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum RandomTicks {
        All(bool),
        States { property: String, values: Vec<String> },
    }

    /// A block-local state property (stub).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum StateProperty {
        Boolean,
        Enum { values: Vec<String> },
    }

    /// Values selected by one state property (stub).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct StateValues<T> {
        pub property: String,
        pub properties: Vec<String>,
        pub values: BTreeMap<String, T>,
        pub default: Option<T>,
    }

    /// Block-local boxes selected by one state property (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct BlockShapes(pub StateValues<Vec<[f64; 6]>>);

    /// Light emitted by a state (stub).
    pub type StateLight = StateValues<u8>;

    /// Vanilla state shapes (stub).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum VanillaShape {
        FullCube,
    }

    /// How a world fluid exists in the world (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct WorldFluid {
        pub tick_delay: i32,
        pub drop_off: i32,
        pub slope_find_distance: i32,
        pub source_conversion: bool,
        pub bucket: bool,
        pub flowing: Option<String>,
    }

    /// How a fluid looks on the client (stub).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct FluidLook {
        pub id: String,
        pub sprite: Option<String>,
        pub tint: Option<u32>,
        pub bucket_item: Option<String>,
        pub light_level: u8,
        pub world: Option<WorldFluid>,
    }

    /// What a world fluid draws with beyond its look (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct FluidModel {
        pub fluid: String,
        pub still: Option<String>,
        pub flowing: Option<String>,
        pub overlay: Option<String>,
        pub tint: Option<u32>,
    }

    /// Whether `id` looks like a namespaced identifier (stub: accept everything).
    pub fn namespaced_id(_id: &str) -> bool {
        true
    }

    /// The most items a menu can hold (stub).
    pub const MAX_MENU_SLOTS: usize = 0;

    /// Validated mod content (stub: never read off disk on wasm32).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Content;

    impl Content {
        /// Declares content for a mod id (stub).
        pub fn declared(_id: &str) -> Self {
            Self
        }
        /// Reads content from `path` (stub: unavailable on wasm32).
        pub fn read(_path: &std::path::Path, _manifest: &crate::Manifest) -> Result<Self, String> {
            Err("content I/O is unavailable on wasm32".into())
        }
        /// Reads content while declaring it (stub).
        pub fn read_declaring(
            _path: &std::path::Path,
            _manifest: &crate::Manifest,
            _declared: &str,
        ) -> Result<Self, String> {
            Err("content I/O is unavailable on wasm32".into())
        }
    }

    /// A block entity type (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct BlockEntityType;
    /// A menu type (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct MenuType;
    /// A creative inventory tab (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct CreativeTab;
    /// One item on a creative tab (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct CreativeTabItem;
    /// An item (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Item;
    /// An item rarity (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Rarity;
    /// A mob effect (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct MobEffect;
    /// An effect category (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct EffectCategory;
    /// Fluid contact behaviour (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct FluidContact;
    /// An arm pose (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct ArmPose;
    /// A mob effect (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct DamageContainer;
    /// Damage values (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct DamageValues;
    /// An exploration map (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct ExplorationMap;
    /// A loot context (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct LootContext;
    /// A loot entity (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct LootEntity;
    /// A loot stack (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct LootStack;
    /// A suspicious stew effect (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct SuspiciousStewEffect;
    /// A render style (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Style;
    /// A light reduction (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Reduction;
    /// A reduction change (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct ReductionChange;
    /// A shape entity kind (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct ShapeEntityKind;
    /// Display text (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Text;
}

#[cfg(target_arch = "wasm32")]
pub mod selection {
    //! Stub of the selection module: launch arguments the command line parses into.
    //! Nothing is read off disk on wasm32, so every candidate list is empty.

    use std::ffi::OsStr;
    use std::path::PathBuf;
    use std::process::Command;

    /// Arguments the game owns after the selection options have been consumed (stub).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Argument {
        Switch(String),
        Value(String, String),
        Dedicated(Vec<String>),
        Convert(Vec<String>),
    }

    /// The game's platform data policy (stub: the temp dir).
    #[derive(Clone, Debug, Default)]
    pub struct ModSelectionContext {
        pub game_dir: PathBuf,
        pub home: PathBuf,
        pub dev_mods: Vec<PathBuf>,
    }

    /// Arguments the game owns after the selection options have been consumed (stub).
    #[derive(Clone, Debug, Default)]
    pub struct LaunchArguments {
        pub context: ModSelectionContext,
        pub rest: Vec<Argument>,
    }

    impl LaunchArguments {
        /// Snapshot a managed game command (stub: nothing to parse on wasm32).
        pub fn for_command(_cmd: &Command) -> std::io::Result<Self> {
            Ok(Self::default())
        }
    }

    /// A selected package, read and validated once (stub: empty).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct SelectedPackage;

    /// The full package checks made for one launch (stub: empty).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct StartupPackages;

    /// The platform data folder (stub: the temp dir).
    pub fn data_dir_with(_env: impl Fn(&str) -> Option<OsStr>) -> PathBuf {
        std::env::temp_dir()
    }
}

#[cfg(target_arch = "wasm32")]
pub mod runtime {
    //! Stub of the runtime module: native mods compiled into the game.
    //! On wasm32 there are none.

    /// Code-runtime services supplied by the platform at startup (stub).
    #[derive(Debug, Default)]
    pub struct Runtime;

    impl Runtime {
        /// The packages mods see in `mods()` (stub: empty).
        pub fn packages(&self) -> &[crate::packages::AdjacentManifest] {
            &[]
        }
        /// The packages refused at load (stub: empty).
        pub fn refused(&self) -> &[crate::packages::AdjacentManifest] {
            &[]
        }
        /// The native mods compiled into the game (stub: empty).
        pub fn built(&self) -> &[mod_vocab::__private::native::BuiltMod] {
            &[]
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub mod output {
    //! Stub of the output module: captured child-process output.
    //! No child processes are spawned on wasm32.

    /// Captured output (stub).
    #[derive(Debug, Default)]
    pub struct Capture;
}

#[cfg(target_arch = "wasm32")]
pub mod holder {
    //! Stub of the holder module: the single-instance guard.
    //! No guard is needed on wasm32.

    pub fn enter() {}
    pub fn acquire(_launch: &crate::selection::LaunchArguments) -> Option<crate::output::Capture> {
        None
    }
}

#[cfg(target_arch = "wasm32")]
pub mod index {
    //! Stub of the registry index module: never read off disk on wasm32.

    /// The registry's index (stub: empty).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Index;
}

#[cfg(target_arch = "wasm32")]
pub mod dependencies {
    //! Stub of the dependency-resolution module: nothing is resolved off disk on wasm32.

    use std::path::Path;

    pub use semver::Version;

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Notice {
        pub id: String,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Overrides;

    impl Overrides {
        pub fn read(_mods_dir: &Path) -> Result<Self, String> {
            Ok(Self)
        }
    }

    /// Parse an installed mod version (stub: always a parseable dummy).
    pub fn parse_version(_version: &str) -> Result<Version, semver::Error> {
        Ok(Version::new(0, 0, 0))
    }

    /// Resolve manifests (stub: nothing to resolve on wasm32).
    pub fn resolve_manifests(
        _manifests: &[crate::Manifest],
        _side: crate::manifest::Side,
        _overrides: &Overrides,
    ) -> Result<Resolution, Error> {
        Ok(Resolution {
            order: Vec::new(),
            warnings: Vec::new(),
        })
    }

    /// The result of dependency resolution (stub).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Resolution {
        pub order: Vec<usize>,
        pub warnings: Vec<Notice>,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum Error {}

    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match *self {}
        }
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct NoticeKind;
}

#[cfg(target_arch = "wasm32")]
pub mod sdk {
    //! Stub of the SDK module: the SDK is not unpacked on wasm32.
}
