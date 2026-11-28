//! Gegner besiegt: The Minish Cap: wie viele Gegner im Spielstand besiegt wurden (zählt das Spiel selbst); im HUD-Editor verschieb- und skalierbar.

#[path = "../../../assets/mod_template/src/api.rs"]
mod api;
#[path = "../../shared.rs"]
mod shared;

#[allow(unused_imports)]
use api::*;
#[allow(unused_imports)]
use shared::*;
#[allow(unused_imports)]
use std::sync::Mutex;

extern "C" fn post(api: *const Api) {
    let g = game(api);
    if !g.is_minish() || (!playing_any(&g) && !g.hud_edit()) {
        return;
    }
    let n = g.read32(minish::ENEMIES_KILLED);
    hud_lines(&g, "pos", "scale", hud_default(&g, 8), &[("BESIEGT".into(), HUD_GOLD, 1.0), (n.to_string(), HUD_RED, 1.5)]);
}

crate::export_mod!(c"Gegner besiegt", c"The Minish Cap: wie viele Gegner im Spielstand besiegt wurden (zählt das Spiel selbst); im HUD-Editor verschieb- und skalierbar.", pre: None, post: Some(post), games: api::GAMES_MINISH, icon: Some(include_bytes!("../icon.png")), settings: &[
    crate::hud_settings!(),
    crate::hud_settings!(scale),
    crate::hud_settings!(style),
    crate::hud_settings!(look),
]);
