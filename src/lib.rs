//! Sodium Rust for Peak/Horizon.
//!
//! The loadable mod currently implements conservative entity culling through
//! Horizon's public client hook API.  The `sodium-core` crate contains the
//! portable meshing and scheduling algorithms; chunk/GPU engine changes are
//! documented separately because WebAssembly mods cannot install native
//! renderer mixins.
#![deny(unsafe_code)]

mod entity_culling;

use mod_api::{
    ClientHost, Flow, Hooks, Registrar, RegistrationContext, RenderLivingPreEvent, SettingSpec,
};

// Keep the dependency-free algorithms in the native source package without a
// second Cargo dependency. The launcher compiles this module with the mod.
#[path = "core/src/lib.rs"]
pub mod core;

// The standalone core crate uses crate-root imports internally. These hidden
// aliases let the same sources also compile when nested under `core` above.
#[doc(hidden)]
pub use crate::core::{greedy, math, random_tick, vertex};

#[derive(Default)]
pub struct SodiumMod;

fn register_toggle(registrar: &mut dyn Registrar, key: &str, default: bool) {
    let name = format!("sodium_rust.{key}");
    let about = format!("sodium_rust.{key}.about");
    let spec = SettingSpec::toggle(key, name, default).tooltip(about);
    if let Err(error) = registrar.register_setting(spec) {
        panic!("could not register Sodium Rust setting {key}: {error:?}");
    }
}

fn enabled(host: &dyn ClientHost, key: &str, default: bool) -> bool {
    host.setting_bool(key).unwrap_or(default)
}

#[mod_api::horizon_mod]
impl Hooks for SodiumMod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        register_toggle(registrar, "entity_frustum", true);
        register_toggle(registrar, "entity_occlusion", true);
        register_toggle(registrar, "entity_distance", false);
    }

    /// Cancel only when the entity is definitely outside the view or behind
    /// solid geometry.  Missing/stale host data always means "draw".
    fn render_living_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderLivingPreEvent<'_>,
    ) -> Flow {
        if event.cancelled {
            return Flow::Continue;
        }
        let frustum = enabled(host, "entity_frustum", true);
        let occlusion = enabled(host, "entity_occlusion", true);
        let distance = enabled(host, "entity_distance", false);
        if !frustum && !occlusion && !distance {
            return Flow::Continue;
        }
        let Some(entity) = host.entity(event.entity.id) else {
            return Flow::Continue;
        };
        let Some(camera) = host.camera() else {
            return Flow::Continue;
        };
        if entity_culling::should_cull(host, entity, &camera, frustum, occlusion, distance) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}
