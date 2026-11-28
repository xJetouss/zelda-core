//! Rubine pro Minute: Wie viele Rubine du in den letzten Minuten pro Minute gesammelt hast; im HUD-Editor verschieb- und skalierbar.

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

/// gesammelte Rubine je Sekunde der letzten Minuten (Ringspeicher), Bildzähler, letzter Stand
static ST: Mutex<(Vec<u32>, u32, Option<u16>, u32)> = Mutex::new((Vec::new(), 0, None, 0));

extern "C" fn post(api: *const Api) {
    let g = game(api);
    let mins = g.setting_int("minutes", 3).clamp(1, 30) as usize;
    let mut st = ST.lock().unwrap();
    if st.0.len() != mins * 60 {
        st.0 = vec![0; mins * 60];
    }
    let now = rupees(&g);
    if playing_any(&g) {
        if let Some(prev) = st.2 {
            if now > prev && now - prev <= 300 {
                st.3 += (now - prev) as u32;
            }
        }
        st.2 = Some(now);
        st.1 += 1;
        if st.1 >= 60 {
            st.1 = 0;
            let v = st.3;
            st.3 = 0;
            st.0.rotate_left(1);
            let n = st.0.len();
            st.0[n - 1] = v;
        }
    } else {
        st.2 = None;
    }
    let total: u32 = st.0.iter().sum::<u32>() + st.3;
    let rate = total as f32 / mins as f32;
    if playing_any(&g) || g.hud_edit() {
        hud_lines(&g, "pos", "scale", hud_default(&g, 9), &[("RUBINE/MIN".into(), HUD_GOLD, 1.0), (format!("{rate:.1}"), HUD_GREEN, 1.5)]);
    }
}

crate::export_mod!(c"Rubine pro Minute", c"Wie viele Rubine du in den letzten Minuten pro Minute gesammelt hast; im HUD-Editor verschieb- und skalierbar.", pre: None, post: Some(post), games: api::GAMES_ALTTP | api::GAMES_MINISH, icon: Some(include_bytes!("../icon.png")), settings: &[
    crate::hud_settings!(),
    crate::hud_settings!(scale),
    crate::hud_settings!(style),
    crate::hud_settings!(look),
    crate::setting!(c"minutes", c"Zeitraum (Minuten)|Period (minutes)", setting::INT, 3, 1, 30),
]);
