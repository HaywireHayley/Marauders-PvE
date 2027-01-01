//! The raid map and minimap. Written by Zer0ardiance for their Rust version of this mod; this crate is the map alone.
//! `loader/` (main.dll, a UE4SS C++ mod) loads this library, hands it a `PveApi`, and calls `pve_mod_event` on the game
//! thread each time a watched game function runs. Panics must unwind: one is caught here and turns the map off.
// (the fake game the tests run on has helpers only the full Rust mod's tests use)
#![allow(dead_code)]
pub mod abi;
pub mod crewhud;
pub mod floorplan;
pub mod game;
mod mapdata;
pub mod mapfeed;
mod mapfull;
pub mod maplook;
mod mapmarks;
pub mod mapmini;
mod mapmouse;
pub mod mapui;
pub mod minimap;
pub mod places;
pub mod tasks;
pub mod widgets;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use abi::{PveApi, PveObj, PveStr};
use game::{Game, Obj};
use minimap::Minimap;

/// Written once the map has started, removed by the launcher before each start: while it is there minimap.lua draws nothing.
const UP: &str = "new_map_on";

#[derive(Clone, Copy)]
enum Event {
    Tick,
    Death,
    Dropped,
}

const WATCHES: [(&str, &str, Event); 3] = [
    ("MainPlayerController_C", "ReceiveTick", Event::Tick),
    ("RaidCharacter", "Multi_Deathevent", Event::Death),
    ("SIGISInventoryComponent", "Server_DropInHud", Event::Dropped),
];

struct State {
    game: Game,
    watched: Vec<(u32, Event)>,
    map: Minimap,
    up: PathBuf,
    disabled: bool,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Start the map. 0 = running.
///
/// # Safety
/// `api` and `dll_dir` must be what pve_abi.h describes.
#[no_mangle]
pub unsafe extern "C" fn pve_mod_init(api: *const PveApi, dll_dir: PveStr) -> i32 {
    catch_unwind(|| {
        let Some(game) = Game::new(api) else {
            return 1;
        };
        match start(game, Path::new(&dll_dir.text())) {
            Ok(state) => {
                *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(state);
                0
            }
            Err((game, why)) => {
                game.log(&format!("pve-map: not started: {why}"));
                2
            }
        }
    })
    .unwrap_or(3)
}

/// The launcher writes the project folder into `pveproject.txt` beside the DLLs.
fn start(game: Game, dll_dir: &Path) -> Result<State, (Game, String)> {
    let file = dll_dir.join("pveproject.txt");
    let root = match std::fs::read_to_string(&file) {
        Ok(text) => text.lines().next().unwrap_or("").trim().to_string(),
        Err(e) => return Err((game, format!("can't read {}: {e}", file.display()))),
    };
    if root.is_empty() {
        return Err((game, format!("{} is empty", file.display())));
    }
    let root = PathBuf::from(root);
    let bridge = root.join("bridge");
    // offline only, like everything else here
    if !bridge.join("offline_backend").is_file() {
        return Err((game, "the game isn't in offline mode".into()));
    }
    let mut watched = Vec::new();
    for (class, function, event) in WATCHES {
        match game.watch(class, function) {
            Some(id) => watched.push((id, event)),
            None => game.log(&format!("pve-map: can't watch {class}:{function}")),
        }
    }
    if !watched.iter().any(|(_, event)| matches!(event, Event::Tick)) {
        return Err((game, "the raid's tick can't be watched".into()));
    }
    let up = bridge.join(UP);
    if let Err(e) = std::fs::write(&up, "1\n") {
        return Err((game, format!("can't write {}: {e}", up.display())));
    }
    game.log("pve-map: started");
    Ok(State { game, watched, map: Minimap::new(root, bridge), up, disabled: false })
}

/// A watched function ran on `this`.
#[no_mangle]
pub extern "C" fn pve_mod_event(watch_id: u32, this: PveObj) {
    // try_lock: an event raised by one of our own calls must not wait for itself
    let Ok(mut guard) = STATE.try_lock() else { return };
    let Some(state) = guard.as_mut() else { return };
    if state.disabled {
        return;
    }
    let State { game, watched, map, up, disabled } = state;
    let Some((_, event)) = watched.iter().find(|(id, _)| *id == watch_id) else { return };
    let Some(this) = Obj::new(this) else { return };
    let now = Instant::now();
    let ran = catch_unwind(AssertUnwindSafe(|| match event {
        Event::Tick => map.raid(game, this, now),
        Event::Death => map.death(game, this, now),
        Event::Dropped => map.dropped(game, this),
    }));
    if ran.is_err() {
        *disabled = true;
        let _ = std::fs::remove_file(up); // minimap.lua draws its own again
        game.log("pve-map: a bug panicked inside the map, so it is off until the next start");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::fake;

    // the mod is one per process: these take turns
    static ONE: Mutex<()> = Mutex::new(());

    #[test]
    fn it_starts_offline_only_and_says_it_is_up() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        fake::reset();
        let dlls = test_dir::TestDir::new("pve-map-dlls");
        let root = test_dir::TestDir::new("pve-map-root");
        std::fs::create_dir_all(root.join("bridge")).unwrap();
        let init = || unsafe { pve_mod_init(&fake::API, PveStr::new(dlls.to_str().unwrap())) };
        assert_ne!(init(), 0, "no project file");
        std::fs::write(dlls.join("pveproject.txt"), format!("{}/\n", root.display())).unwrap();
        assert_ne!(init(), 0, "not offline");
        assert!(!root.join("bridge").join(UP).exists() && fake::watches().is_empty());
        std::fs::write(root.join("bridge/offline_backend"), "").unwrap();
        assert_eq!(init(), 0);
        assert!(root.join("bridge").join(UP).exists());
        assert_eq!(fake::watches().len(), WATCHES.len());
        pve_mod_event(1, 99);
    }

    #[test]
    fn a_wrong_abi_version_is_refused() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        fake::reset();
        let old = PveApi { version: 1, ..fake::API };
        assert_ne!(unsafe { pve_mod_init(&old, PveStr::new("")) }, 0);
    }
}
