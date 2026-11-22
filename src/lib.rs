//! No Resource Pack Warnings for Horizon: exact 1:1 Rust port.
//!
//! Upstream: https://github.com/SpaceWalkerRS/no-resource-pack-warnings
//! (v1.5.0, MIT). Upstream MIT license and credit carried; see LICENSE.
//!
//! The upstream mod is two mixin classes redirecting every
//! `PackCompatibility.isCompatible()` call the pack UI consults back to
//! `true`, so outdated resource/data packs load and select with no
//! warning screen, red border or confirm dialog:
//!
//! - `PackEntryMixin`: `extractContent`, `handlePackSelection`
//! - `OptionsMixin`: `updateResourcePacks`, `loadSelectedResourcePacks`
//!   (ordinal 0)
//!
//! Horizon's pinned source (f00125f) computes each pack's compatibility
//! once, in `horizon_client_render::packs::pack_for`: the `compatible`
//! bool and the `compat` enum stored on `Pack` are exactly what the four
//! upstream call sites' consumers read (the pack-screen click confirm,
//! the entry rendering and description, selectability, and the apply and
//! load paths). The port therefore redirects those two computations, the
//! engine's spelling of `isCompatible()`, so every one of the four
//! upstream behaviors is preserved: `compatible(&meta)` is forced to
//! `true` and `compatibility_for(&meta, format)` to `Compat::Compatible`.
//! The data-pack screen path (`datapack.rs` calling `compatibility_for`
//! directly) is left untouched, as upstream leaves it.
//!
//! The redirects are declared as `[[native.mixin]]` rows in
//! `horizon-mod.toml` (kind `MODIFY_EXPRESSION_VALUE`), compiled into the
//! target by the pinned generator; the helpers are `src/mixin/`.

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Mod {
    /// The original has no config; nothing to register.
    fn register(&self, _registrar: &mut dyn mod_api::Registrar, _context: &mod_api::RegistrationContext) {}
}

#[cfg(test)]
mod tests;
