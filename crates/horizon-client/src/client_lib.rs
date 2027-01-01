//! Horizon native client: resources, world streaming, rendering and the
//! bindings between the validated simulation pieces and the game loop.
#![forbid(unsafe_code)]
extern crate self as horizon_client;
#[cfg(test)]
#[global_allocator]
static TEST_ALLOCATOR: horizon_threads::allocation_probe::Allocator =
    horizon_threads::allocation_probe::Allocator;
pub mod advancements;
pub mod ambience;
pub mod animate_tick;
pub mod arrows;
pub mod bed_geometry;
pub mod block_contact;
pub mod block_sounds;
pub mod item_damage;
pub mod packet_source;
pub mod parallel;
pub mod powder_snow;
pub mod stack_memo;
#[cfg(test)]
mod test_log;
#[cfg(test)]
mod test_resources;
#[cfg(test)]
mod test_cwd_isolation {
    #[test]
    fn test_binary_starts_in_isolated_game_dir() {
        horizon_threads::test_game_dir::ensure_linked();
        let isolated = horizon_threads::test_game_dir::isolated_dir()
            .expect("test binary should start in a per-binary scratch game directory");
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_ne!(
            std::fs::canonicalize(isolated).unwrap_or_else(|_| isolated.to_path_buf()),
            std::fs::canonicalize(manifest).unwrap_or_else(|_| manifest.to_path_buf()),
        );
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use horizon_client_debug::{
    debug_chart, debug_entries, debug_keys, debug_layout, debug_overlay, debug_subscriber,
    debug_widgets,
};
#[cfg(not(target_arch = "wasm32"))]
pub use horizon_client_perf::{client_perf, perf_net, perf_overlay, profiler_chart, server_perf};
pub use horizon_client_render::{
    assets, atlas_sources, audio, auth, autotune, ban_notice, bidi, biome, block_edit,
    block_entities, block_entity_anim, block_entity_render, block_sprites, block_states,
    border_render, breaking, brewing, camera, chat, chunk, chunk_map, cit, cit_armor, cit_assets,
    cit_glint, client_resources, clouds, collisions, command_block, containers, crash, custom_sky,
    datapack, distant_decorations, dynamic_light, dynamic_resolution, effects, environment, extras,
    fast_hash, fluid_models, fluid_render, fog, font, gfx, ghost_blocks, graphics, graphics_style,
    hdr_calibration, hud, hud_kit, hud_layout, hud_overlays, inventory_effects, java_text,
    jigsaw_block, json_folder, level_loading, light, lod, logging, mark_sprite, menu_blur,
    menu_style, mesher, minimap, mipmap, mod_browser, mod_chunk_tickets, mod_list, mod_pipelines,
    model_library, models, monitor, native_emissive, options_file, options_fixes, overlay,
    pack_browser, pack_hooks, pack_palette, pack_screen, packs, pad_cursor, pad_glyph, par,
    particles, poi_sections, polytone_post, post_chain, potent_sulfur, preedit, providers, pvp,
    pvp_hud, random_source, report, resource_source, screen_draw, screen_effects, sculk,
    section_mask, server_terrain, shader_options, shader_pack_list, signs, skins, social,
    sound_engine, sound_events, sound_preview, spans, split_layout, split_map, sprites,
    spyglass_polar_look, streaming, structure_block, tab_list, terrain_model, terrain_tiers,
    test_block, test_instance_block, testgen, title_edition, trims, ui, vault, weather, widgets,
    world, worldborder, zip,
};
pub use horizon_client_services::{
    api_text, chunk_ref_net, chunk_store, desktop, menu_extra_net, viewed_levels_net,
};
pub use horizon_client_ui::{
    controller_ui, graphics_ui, mods_screen, multiline_edit, options_ui, pack_options_ui,
    radial_editor, radial_overlay, settings_shell, shader_ui, split_profiles, split_ui, touch,
};

/// The old `horizon_client::settings` path. `Opt` now lives in the UI crate.
pub mod settings {
    pub use horizon_client_render::settings::*;
    pub use horizon_client_ui::options_ui::Opt;
}
pub mod attack_strength;
pub mod attribute_updates;
pub mod auto_jump;
pub mod banner;
pub mod beehive;
pub mod benchmark;
pub mod block_entity_item;
pub mod block_pattern;
pub mod block_transform;
pub mod boss_overlay;
pub mod breathing;
pub mod build_mismatch;
pub mod cauldron;
pub mod chunk_io;
pub mod clock;
pub mod command_storage;
pub mod confirm_screen;
pub mod container_screen;
pub mod content_identity;
pub mod control;
pub mod crafting;
pub mod creative;
pub mod cushion;
pub mod data_cmd;
pub mod data_maps_net;
pub mod datapack_net;
pub mod debugworld;
pub mod dialog;
pub mod dialog_screen;
pub mod dispense_behavior;
pub mod enchantment_levels;
pub mod end_crystal;
pub mod end_gateway;
pub mod entities;
pub mod entity_nbt;
pub mod entity_rules;
pub mod export;
pub mod extras_hud;
pub mod falling_block;
pub mod file_id;
pub mod fire_render;
pub mod first_person;
pub mod flatgen;
pub mod fluid_tooltip;
pub mod furnace;
pub mod game_mode_switcher;
pub mod game_rules_screen;
pub mod gameplay_knobs;
pub mod gizmos;
pub mod gossip;
pub mod gui_layers;
pub mod health;
pub mod hotbar;
pub mod hunger;
pub mod item_activation;
pub mod item_attributes;
pub mod item_render;
pub mod item_sync;
pub mod item_tooltip;
pub mod join_seq;
pub mod move_gate;
/// Game-owned JSON metadata conversion, shared by recipe and API adapters.
pub use horizon_core::json_nbt;
pub mod lan;
pub mod landing;
pub mod last_server;
pub mod legacy_combat;
pub mod living_attributes;
pub mod locator_bar;
pub mod lod_net;
pub mod map_decoration_types;
pub mod menu;
pub mod merchant;
pub mod mobs;
pub mod mod_content;
pub mod mod_registry;
pub mod modgen;
pub mod motion;
pub mod multiplayer;
pub mod music;
pub mod native_client_hooks;
pub mod native_stack_hooks;
pub mod neoforge_mob_maps;
pub mod net;
pub mod nether_portal;
pub mod no_resources;
pub mod offline_name;
pub mod old_world;
pub mod osk;
pub mod patrol;
pub mod pick_item;
pub mod player_sync;
pub mod portal_sections;
pub mod pose;
pub mod postprocess_ready;
pub mod pregen;
pub mod projectile_reach;
pub mod projectiles;
pub mod raid;
pub mod random_tick_sections;
pub mod raw_payloads;
#[cfg(not(target_arch = "wasm32"))]
pub mod realms;
#[cfg(target_arch = "wasm32")]
pub mod realms {
    //! wasm32: Realms is native-only (the Minecraft Realms service and the
    //! native socket path are absent), so the title never enters a Realms
    //! screen. The types and the `Screen` methods the title still names are
    //! inert placeholders returning their empty/default values.
    //!
    //! Native builds use the real `realms` module instead (the
    //! `#[cfg(not(target_arch = "wasm32"))]` above); this stub is not built there.

    use std::path::PathBuf;
    use std::time::Instant;

    use crate::hud::{HudAtlas, HudBatch};

    /// The player-list column a focus can land on. The real enum has exactly
    /// these two, which is what the title's arrow-key match arms on.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum PlayerColumn {
        Operator,
        Remove,
    }

    /// `RealmsResetWorldScreen`'s Generate New World request: the Realm and slot
    /// the new world is uploaded into. Native-only payload.
    #[derive(Clone, Debug)]
    pub struct CreateWorldRequest;

    /// The world description Create New World built for the Realm upload.
    #[derive(Clone, Debug)]
    pub struct CreatedWorld;

    /// What a Realms screen asks the title to do next.
    #[derive(Clone, Debug)]
    pub enum Outcome {
        None,
        Back,
        Connect(String),
        OpenUri(String),
        Copy(String),
        CreateWorld(CreateWorldRequest),
    }

    /// Inert stand-in for `realms::Screen`: every entry point the title calls
    /// exists and returns its default, so the title compiles on wasm32. No code
    /// builds a `Mode::Realms` there (the entry points are cfg-gated), so
    /// nothing observable goes through these.
    #[derive(Clone, Debug)]
    pub struct Screen;

    impl Screen {
        pub fn with_saves(_saves: Option<PathBuf>) -> Self {
            Self
        }

        pub fn from_title(_saves: Option<PathBuf>) -> Self {
            Self
        }

        pub fn poll(&mut self) -> Outcome {
            Outcome::None
        }

        pub fn escape(&mut self) -> bool {
            false
        }

        pub fn players_tab_ready(&self) -> bool {
            false
        }

        pub fn players_list_focused(&self) -> bool {
            false
        }

        pub fn focused_player_column(&self) -> Option<PlayerColumn> {
            None
        }

        pub fn clear_players_focus(&mut self) {}

        pub fn focus_player_at(
            &mut self,
            _cursor: (f32, f32),
            _size: (f32, f32),
        ) -> Option<[f32; 4]> {
            None
        }

        pub fn focused_player_rect(&self, _size: (f32, f32)) -> Option<[f32; 4]> {
            None
        }

        pub fn move_player_focus(
            &mut self,
            _key: winit::keyboard::KeyCode,
            _size: (f32, f32),
        ) -> bool {
            false
        }

        pub fn activate_player_focus(&mut self) -> Option<Outcome> {
            None
        }

        pub fn enter_player_focus(
            &mut self,
            _from_bottom: bool,
            _column: PlayerColumn,
            _size: (f32, f32),
        ) -> bool {
            false
        }

        pub fn tab_player_focus(&mut self, _reverse: bool, _size: (f32, f32)) -> bool {
            false
        }

        pub fn pdp_arrow(&mut self, _up: bool) -> bool {
            false
        }

        pub fn main_arrow(&mut self, _up: bool) -> bool {
            false
        }

        pub fn list_stop(&self) -> bool {
            false
        }

        pub fn activate_selected(&mut self) -> Outcome {
            Outcome::None
        }

        pub fn take_list_click(&mut self) -> bool {
            false
        }

        pub fn reset_tile_at(
            &self,
            _x: f32,
            _y: f32,
            _size: (f32, f32),
        ) -> Option<usize> {
            None
        }

        pub fn player_control_at(&self, _cursor: (f32, f32), _size: (f32, f32)) -> Option<()> {
            None
        }

        pub fn click(
            &mut self,
            _hit: Option<u8>,
            _x: f32,
            _y: f32,
            _size: (f32, f32),
        ) -> Outcome {
            Outcome::None
        }

        pub fn tab_key(
            &mut self,
            _key: winit::keyboard::KeyCode,
            _ctrl: bool,
            _shift: bool,
        ) -> Option<bool> {
            None
        }

        pub fn drag(&mut self, _cursor: (f32, f32), _size: (f32, f32)) {}

        pub fn release(&mut self) -> bool {
            false
        }

        pub fn wheel(&mut self, _delta: f32, _cursor: (f32, f32), _size: (f32, f32)) {}

        pub fn focused_text(&mut self) -> Option<(crate::clipboard::FieldId, &mut String, usize)> {
            None
        }

        pub fn focused_box(&self, _size: (f32, f32)) -> Option<[f32; 4]> {
            None
        }

        pub fn buttons(
            &self,
            _w: f32,
            _h: f32,
        ) -> Vec<(f32, f32, f32, String, bool, u8, Option<(&'static str, f32)>)> {
            Vec::new()
        }

        pub fn narration(&self) -> Option<String> {
            None
        }

        pub fn draw(
            &self,
            _batch: &mut HudBatch,
            _atlas: &HudAtlas,
            _caret: &mut crate::ui::Caret,
            _focused_at: Instant,
            _cursor: (f32, f32),
            _w: f32,
            _h: f32,
            _list_focused: bool,
            _phases: &mut dyn FnMut(crate::screen_draw::RenderPhase, &mut HudBatch),
        ) {
        }

        pub fn draw_header_badges(&self, _atlas: &HudAtlas, _batch: &mut HudBatch, _w: f32) {}

        pub fn draw_tooltip(
            &self,
            _atlas: &HudAtlas,
            _batch: &mut HudBatch,
            _cursor: (f32, f32),
            _size: (f32, f32),
        ) {
        }

        pub fn cancel_create_world(&mut self, _request: CreateWorldRequest) {}

        pub fn start_create_world_upload(
            &mut self,
            _request: CreateWorldRequest,
            _world: CreatedWorld,
        ) {
        }
    }
}
pub mod recipe_book;
pub mod recipe_book_screen;
pub mod reconnect;
pub mod save;
// The carrier ownership store: an internal storage layer of this
// library, used by the game crate's transfers (game/world/), like
// save.rs below it. Not part of the mods' API surface.
#[cfg(test)]
mod carrier_recover_tests;
pub mod carrier_store;
#[cfg(test)]
mod carrier_store_tests;
pub mod scoreboard_cmd;
pub mod screen_layout;
pub mod screen_narrator;
pub mod skull_models;
pub mod social_screen;
pub mod world_geometry;
pub use horizon_server_files as server;
pub mod controller_notice;
pub mod server_packs;
pub mod shadows;
pub mod spawn_chunk_order;
pub mod spear;
pub mod spectator_menu;
pub mod splashes;
pub mod sprint;
pub mod stand_up;
pub mod stations;
pub mod stopwatches;
pub mod structure_blocks;
pub mod studio;
pub mod telemetry;
#[cfg(test)]
pub(crate) mod test_fixtures;
pub mod text_display;
pub mod tick_chunk_membership;
pub mod ticket_levels;
pub mod title;
pub mod toasts;
pub mod ui_theme;
pub mod vanillagen;
pub mod voxel_occlusion;
// Keep the old path for native callers while giving the implementation a name
// that does not collide with the gameplay adapter in `game/interface/entity_culling/mod.rs`.
pub use voxel_occlusion as entity_culling;
pub mod win_screen;
pub mod world_primitives;
pub mod world_spawn;
pub use horizon_client_core::Result;
pub use horizon_client_core::block_entity_nbt;
pub use horizon_client_core::block_entity_types;
pub use horizon_client_core::bossbar;
pub use horizon_client_core::component;
pub use horizon_client_core::component_codec;
pub use horizon_client_core::fastutil_order;
pub use horizon_client_core::gamerules;
pub use horizon_client_core::lang;
pub use horizon_client_core::nbt_path;
pub use horizon_client_core::scoreboard;
pub use horizon_client_core::snbt;
pub use horizon_client_core::text;
pub use horizon_client_input::actions;
pub use horizon_client_input::clipboard;
pub use horizon_client_input::flickstick;
pub use horizon_client_input::gamepad;
pub use horizon_client_input::gameplay_guide;
pub use horizon_client_input::held;
pub use horizon_client_input::input;
pub use horizon_client_input::input_queue;
pub use horizon_client_input::input_source;
pub use horizon_client_input::interaction_input;
pub use horizon_client_input::key_names;
pub use horizon_client_input::keybinds;
pub use horizon_client_input::keymapping;
pub use horizon_client_input::mouse;
pub use horizon_client_input::window;
pub use horizon_command as command;
pub use horizon_items::blocks;
pub use horizon_items::bundle;
pub use horizon_items::cooldowns;
pub use horizon_items::enchant;
pub use horizon_items::flowers;
pub use horizon_items::item_data;
pub use horizon_items::items;
pub use horizon_items::random_sequences;

#[cfg(test)]
mod brewing_speed_load_tests;
