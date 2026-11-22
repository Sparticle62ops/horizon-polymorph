/*
 * Copyright (C) 2020-2022 Illusive Soulworks
 *
 * Polymorph is free software: you can redistribute it and/or modify it
 * under the terms of the GNU Lesser General Public License as published
 * by the Free Software Foundation, either version 3 of the License, or
 * any later version.
 *
 * Polymorph is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR PARTICULAR PURPOSE.  See the
 * GNU Lesser General Public License for more details.
 *
 * You should have received a copy of the GNU Lesser General Public
 * License along with Polymorph.  If not, see <https://www.gnu.org/licenses/>.
 *
 * Rust translation 2026 sparticle, exact 1:1 of the upstream Java.
 */

//! Exact 1:1 translation of Polymorph (upstream Java, LGPL-3.0-or-later).
//! Where Minecraft/Fabric APIs do not exist on Horizon, the counterpart is a
//! documented host seam with the same shape and semantics, and the surfaces
//! the mod API does not expose yet are listed as gaps in `horizon-mod.toml`.

pub mod recipe_pair;
pub mod recipe_cache;
pub mod block_entity_recipe_data;
pub mod player_recipe_data;
pub mod recipe_data;
pub mod recipe_manager;
pub mod block_entity_ticker;
pub mod network;
pub mod wrappers;
pub mod client_widget;

/// The mod.
#[derive(Default)]
pub struct Polymorph;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Polymorph {
    /// Upstream Polymorph ships no config file (its settings live on the
    /// per-player recipe selection the server holds), so there is nothing to
    /// register as settings. The runtime surfaces a real integration needs -
    /// the container-screen interaction for the selection button and widget,
    /// the custom channel the recipe packets ride, and the server-side
    /// block-entity ticker registration - are mod API gaps; see the gap
    /// sections in `horizon-mod.toml` and the linked horizon issues.
    fn register(&self, _registrar: &mut dyn mod_api::Registrar, _cx: &mod_api::RegistrationContext) {
    }
}
