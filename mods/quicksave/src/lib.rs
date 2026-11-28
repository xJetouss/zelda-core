//! Schnellspeichern: F5 speichert den Spielstand auf einen Platz, F9 lädt ihn wieder (Platz einstellbar).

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

static PREV: Mutex<(bool, bool)> = Mutex::new((false, false));

extern "C" fn post(api: *const Api) {
    let g = game(api);
    let slot = g.setting_int("slot", 10).clamp(1, 10) as i64;
    let (s, l) = (g.key_down("F5"), g.key_down("F9"));
    let mut p = PREV.lock().unwrap();
    if s && !p.0 {
        g.app_do(app::SAVE_STATE, slot);
        g.log(&format!("Schnell gespeichert (Platz {slot})"));
    }
    if l && !p.1 {
        g.app_do(app::LOAD_STATE, slot);
    }
    *p = (s, l);
}

crate::export_mod!(c"Schnellspeichern", c"F5 speichert den Spielstand auf einen Platz, F9 lädt ihn wieder (Platz einstellbar).", pre: None, post: Some(post), games: api::GAMES_ALTTP | api::GAMES_MINISH, icon: Some(include_bytes!("../icon.png")), settings: &[
    crate::setting!(c"slot", c"Spielstand-Platz|Save slot", setting::INT, 10, 1, 10),
]);
