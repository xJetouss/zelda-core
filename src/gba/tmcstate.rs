//! Savestates von The Minish Cap (PC-Fassung) über DLL-Fassungen hinweg.
//!
//! Ein Savestate ist ein Abbild der Spielvariablen (Abschnitte `.tmcd`/`.tmcb` von `tmc_core.dll`, siehe
//! `tmc_core.c`). Baut man die DLL neu, liegen Variablen und Funktionen woanders, und die DLL lehnt alte Stände ab.
//! Zu jeder DLL gibt es eine Symboltabelle (`tmc_core.syms`, von `tools/tmc_syms.py`); Zelda Core legt sie je
//! DLL-Fassung in `minish/syms/<Kennung>.syms` ab. Mit der Tabelle der alten und der neuen Fassung wird ein alter
//! Stand übersetzt: jede Variable kommt nach ihrem Namen an ihren neuen Platz, Zeiger auf Funktionen, Tabellen und
//! Variablen zeigen nach Name + Versatz auf ihr neues Ziel. Neue Variablen behalten ihren aktuellen Wert.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Kopf eines Savestates (wie `StateHeader` in tmc_core.c)
const HDR: usize = 48;
const MAGIC: u32 = 0x3253_4D5A;

/// Symboltabelle einer DLL-Fassung
pub struct Syms {
    /// Abschnitte: Name, RVA, Größe
    secs: Vec<(String, u64, u64)>,
    /// Symbole nach RVA sortiert
    syms: Vec<(u64, String)>,
    by_key: HashMap<String, u64>,
}

impl Syms {
    pub fn parse(text: &str) -> Option<Syms> {
        let mut secs = Vec::new();
        let mut syms = Vec::new();
        for l in text.lines() {
            let f: Vec<&str> = l.splitn(4, ' ').collect();
            match f.as_slice() {
                ["S", name, rva, size] => secs.push((name.to_string(), u64::from_str_radix(rva, 16).ok()?, u64::from_str_radix(size, 16).ok()?)),
                ["Y", rva, key] => syms.push((u64::from_str_radix(rva, 16).ok()?, key.to_string())),
                ["Y", rva, key, rest] => syms.push((u64::from_str_radix(rva, 16).ok()?, format!("{key} {rest}"))),
                _ => {}
            }
        }
        if syms.is_empty() {
            return None;
        }
        syms.sort();
        let by_key = syms.iter().map(|(r, k)| (k.clone(), *r)).collect();
        Some(Syms { secs, syms, by_key })
    }

    fn sec(&self, name: &str) -> Option<(u64, u64)> {
        self.secs.iter().find(|s| s.0 == name).map(|s| (s.1, s.2))
    }

    /// Abschnitt, in dem eine RVA liegt
    fn sec_of(&self, rva: u64) -> Option<(u64, u64)> {
        self.secs.iter().find(|s| rva >= s.1 && rva < s.1 + s.2.max(1)).map(|s| (s.1, s.2))
    }

    /// Symbol, in dem eine RVA liegt (nächstes darunter im selben Abschnitt): Index und Versatz
    fn find(&self, rva: u64) -> Option<(usize, u64)> {
        let (s0, _) = self.sec_of(rva)?;
        let i = self.syms.partition_point(|s| s.0 <= rva).checked_sub(1)?;
        let r = self.syms[i].0;
        (r >= s0).then_some((i, rva - r))
    }

    /// Variablen eines Abschnitts: (RVA, Größe bis zum nächsten Symbol bzw. Abschnittsende, Schlüssel)
    fn vars(&self, sec: &str) -> Vec<(u64, u64, &str)> {
        let Some((s0, sl)) = self.sec(sec) else { return Vec::new() };
        let mut v: Vec<(u64, &str)> = self.syms.iter().filter(|s| s.0 >= s0 && s.0 < s0 + sl).map(|s| (s.0, s.1.as_str())).collect();
        v.dedup_by_key(|s| s.0);
        (0..v.len()).map(|i| (v[i].0, v.get(i + 1).map_or(s0 + sl, |n| n.0) - v[i].0, v[i].1)).collect()
    }
}

/// Kennung einer DLL-Fassung (wie `BuildId` in tmc_core.c: FNV-1a über die Datei)
pub fn build_id(dll: &Path) -> Option<u32> {
    let b = std::fs::read(dll).ok()?;
    let mut h: u32 = 2_166_136_261;
    for &c in &b {
        h ^= c as u32;
        h = h.wrapping_mul(16_777_619);
    }
    Some(if h == 0 { 1 } else { h })
}

fn cache_dir() -> PathBuf {
    super::picori::data_dir().join("syms")
}

fn cache_file(id: u32) -> PathBuf {
    cache_dir().join(format!("{id:08x}.syms"))
}

/// Symboltabelle der laufenden DLL (`tmc_core.syms` daneben) unter ihrer Kennung ablegen – damit spätere Fassungen
/// Savestates dieser Fassung übersetzen können
pub fn remember(dll: &Path, id: u32) {
    let f = cache_file(id);
    if f.is_file() {
        return;
    }
    if let Ok(t) = std::fs::read(dll.with_file_name("tmc_core.syms")) {
        let _ = std::fs::create_dir_all(cache_dir());
        let _ = std::fs::write(&f, t);
    }
}

fn load_syms(id: u32) -> Option<Syms> {
    Syms::parse(&std::fs::read_to_string(cache_file(id)).ok()?)
}

fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn rd64(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}

/// Kennung der DLL, die einen Savestate geschrieben hat
pub fn state_build(st: &[u8]) -> Option<u32> {
    (st.len() >= HDR && rd32(st, 0) == MAGIC).then(|| rd32(st, 12))
}

/// Alten Savestate `old` in die Anordnung der laufenden DLL übersetzen. `cur`: ein frischer Stand der laufenden DLL
/// (Kopf mit ihren Werten; Variablen, die es früher nicht gab, behalten diesen Wert). `None`: nicht möglich.
pub fn translate(old: &[u8], cur: &[u8], old_syms: &Syms, new_syms: &Syms) -> Option<Vec<u8>> {
    if old.len() < HDR || cur.len() < HDR || rd32(old, 0) != MAGIC || rd32(cur, 0) != MAGIC {
        return None;
    }
    let (od, ob) = (rd32(old, 4) as usize, rd32(old, 8) as usize);
    let (nd, nb) = (rd32(cur, 4) as usize, rd32(cur, 8) as usize);
    if old.len() != HDR + od + ob || cur.len() != HDR + nd + nb || rd64(old, 40) != rd64(cur, 40) {
        return None;
    }
    let (omod, osize) = (rd64(old, 16), rd64(old, 24));
    let nmod = rd64(cur, 16);
    let mut out = cur.to_vec();
    // übernommene Bereiche (Versatz in `out`), nur dort Zeiger übersetzen
    let mut copied: Vec<(usize, usize)> = Vec::new();
    for (sec, o_off, n_off, o_len, n_len) in [(".tmcd", HDR, HDR, od, nd), (".tmcb", HDR + od, HDR + nd, ob, nb)] {
        let (Some((os0, _)), Some((ns0, _))) = (old_syms.sec(sec), new_syms.sec(sec)) else { return None };
        let old_vars: HashMap<&str, (u64, u64)> = old_syms.vars(sec).into_iter().map(|(r, s, k)| (k, (r, s))).collect();
        for (nr, ns, key) in new_syms.vars(sec) {
            let Some(&(or, os)) = old_vars.get(key) else { continue };
            let (a, b) = ((or - os0) as usize, (nr - ns0) as usize);
            let n = (ns.min(os) as usize).min(o_len.saturating_sub(a)).min(n_len.saturating_sub(b));
            if n == 0 {
                continue;
            }
            out[n_off + b..n_off + b + n].copy_from_slice(&old[o_off + a..o_off + a + n]);
            copied.push((n_off + b, n_off + b + n));
        }
    }
    // Zeiger in die alte DLL: nach Symbol + Versatz auf das neue Ziel
    for &(s, e) in &copied {
        let mut i = s.next_multiple_of(8);
        while i + 8 <= e {
            let v = rd64(&out, i);
            if v >= omod && v < omod + osize {
                let rva = v - omod;
                let nv = old_syms.find(rva).and_then(|(k, off)| new_syms.by_key.get(&old_syms.syms[k].1).map(|r| nmod + r + off));
                // ohne Symbol: gleicher Abstand zum Anfang des gleichnamigen Abschnitts
                let nv = nv.or_else(|| {
                    let (os0, _) = old_syms.sec_of(rva)?;
                    let name = &old_syms.secs.iter().find(|x| x.1 == os0)?.0;
                    new_syms.sec(name).map(|(ns0, _)| nmod + ns0 + (rva - os0))
                });
                if let Some(nv) = nv {
                    out[i..i + 8].copy_from_slice(&nv.to_le_bytes());
                }
            }
            i += 8;
        }
    }
    // Kopf: Werte der laufenden DLL, ROM wie im alten Stand (die DLL verschiebt ROM-Zeiger selbst)
    out[32..40].copy_from_slice(&old[32..40]);
    Some(out)
}

/// Alten Stand übersetzen, wenn beide Symboltabellen da sind
pub fn translate_for(old: &[u8], cur: &[u8]) -> Option<Vec<u8>> {
    let (oid, nid) = (state_build(old)?, state_build(cur)?);
    if oid == nid {
        return None;
    }
    let (os, ns) = (load_syms(oid)?, load_syms(nid)?);
    translate(old, cur, &os, &ns)
}
