//! Schrittzähler: Wie weit Link gelaufen ist (in Kacheln), seit die Mod an ist; im HUD-Editor verschieb- und skalierbar.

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

static ST: Mutex<(Option<(i32, i32)>, f64)> = Mutex::new((None, 0.0));

extern "C" fn post(api: *const Api) {
    let g = game(api);
    let here = if g.is_minish() {
        g.mc_in_game().then(|| (g.read16(minish::INFO_LINK_X) as i16 as i32, g.read16(minish::INFO_LINK_Y) as i16 as i32))
    } else {
        g.in_game().then(|| (g.read16(0x7E0022) as i32, g.read16(0x7E0020) as i32))
    };
    let mut st = ST.lock().unwrap();
    if let (Some(a), Some(b)) = (st.0, here) {
        let d = (((b.0 - a.0) as f64).powi(2) + ((b.1 - a.1) as f64).powi(2)).sqrt();
        // Sprünge (Raumwechsel, Teleport) zählen nicht
        if d < 8.0 {
            st.1 += d;
        }
    }
    if here.is_some() {
        st.0 = here;
    }
    let tiles = (st.1 / 16.0) as u64;
    if here.is_some() || g.hud_edit() {
        hud_lines(&g, "pos", "scale", hud_default(&g, 7), &[("SCHRITTE".into(), HUD_GOLD, 1.0), (tiles.to_string(), HUD_WHITE, 1.5)]);
    }
}

crate::export_mod!(c"Schrittzähler", c"Wie weit Link gelaufen ist (in Kacheln), seit die Mod an ist; im HUD-Editor verschieb- und skalierbar.", pre: None, post: Some(post), games: api::GAMES_ALTTP | api::GAMES_MINISH, icon: Some(include_bytes!("../icon.png")), settings: &[
    crate::hud_settings!(),
    crate::hud_settings!(scale),
    crate::hud_settings!(style),
    crate::hud_settings!(look),
]);
