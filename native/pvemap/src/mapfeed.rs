//! What the map is told or reads from disk: the marks and key presses the Lua mod passes on (its crew bots, your
//! kills, what you dropped), whether you hid the map, the lines about places and Ahtu's illustrated floors.
use std::path::{Path, PathBuf};

use crate::places::short;

/// The map's keys, or the same written to `minimap_cmd` by hand.
#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Command {
    Toggle,
    Expand,
    Next,
    ZoomIn,
    ZoomOut,
    Turn,
}

/// The command waiting, which is then gone.
pub fn command(bridge: &Path) -> Option<Command> {
    let file = bridge.join("minimap_cmd");
    let text = std::fs::read_to_string(&file).ok()?;
    let _ = std::fs::remove_file(file);
    match text.lines().next()?.trim() {
        "toggle" => Some(Command::Toggle),
        "expand" => Some(Command::Expand),
        "next" => Some(Command::Next),
        "zoomin" => Some(Command::ZoomIn),
        "zoomout" => Some(Command::ZoomOut),
        "turn" => Some(Command::Turn),
        _ => None,
    }
}

/// How far the map zooms out and in, and how much a press changes it.
pub const ZOOM: (f32, f32) = (0.4, 4.0);
pub const ZOOM_STEP: f32 = 1.25;

pub fn zoomed(zoom: f32, closer: bool) -> f32 {
    (if closer { zoom * ZOOM_STEP } else { zoom / ZOOM_STEP }).clamp(ZOOM.0, ZOOM.1)
}

/// The small map's size and how solid the map is, in percent: what the launcher offers.
pub const MAP_SIZE: (f32, f32) = (60.0, 160.0);
pub const MAP_SOLID: (f32, f32) = (30.0, 100.0);

/// The art piece that lights the hull plate's followed job: the launcher's choice.
pub fn hull_light(root: &Path) -> &'static str {
    let text = std::fs::read_to_string(root.join("config/map_light.txt")).unwrap_or_default();
    ["cathode", "bulkhead", "beacon"].into_iter().find(|light| *light == text.trim()).unwrap_or("tube")
}

/// Which floors the player wants: the new maps (ahtu-full/maps), Ahtu's drawings, or the game's own scans.
#[derive(PartialEq, Debug, Clone, Copy, Default)]
pub enum Source {
    #[default]
    Maps,
    Ahtu,
    Scan,
}

pub fn source(root: &Path) -> Source {
    match std::fs::read_to_string(root.join("config/map_source.txt")).unwrap_or_default().trim() {
        "ahtu" => Source::Ahtu,
        "scan" => Source::Scan,
        _ => Source::Maps,
    }
}

/// `config/<name>`'s percent as a part of one; the whole when there is none.
/// Whether the player set a switch kept in a file of its own.
pub fn flag(root: &Path, name: &str) -> bool {
    std::fs::read_to_string(root.join("config").join(name)).is_ok_and(|t| t.trim() == "1")
}

pub fn percent(root: &Path, name: &str, within: (f32, f32)) -> f32 {
    let text = std::fs::read_to_string(root.join("config").join(name)).unwrap_or_default();
    text.trim().parse().map_or(100.0, |n: f32| n.clamp(within.0, within.1)) / 100.0
}

/// What is remembered from one raid and session to the next: whether you hid the map, and the zoom of the small and
/// the full view.
#[derive(PartialEq, Debug, Clone, Copy)]
pub struct Saved {
    pub hidden: bool,
    pub zoom: [f32; 2],
    /// The quarter turns of the full view.
    pub turn: u8,
    /// And how far it was turned by hand, in degrees.
    pub spin: f32,
}

impl Default for Saved {
    fn default() -> Saved {
        Saved { hidden: false, zoom: [1.0; 2], turn: 0, spin: 0.0 }
    }
}

fn file(root: &Path) -> PathBuf {
    root.join("config/minimap.txt")
}

pub fn saved(root: &Path) -> Saved {
    let text = std::fs::read_to_string(file(root)).unwrap_or_default();
    let mut found = Saved { hidden: text.lines().next().is_some_and(|l| l.trim() == "hidden"), ..Saved::default() };
    if let Some(zooms) = text.lines().find_map(|l| l.strip_prefix("zoom ")) {
        for (zoom, word) in found.zoom.iter_mut().zip(zooms.split_whitespace()) {
            *zoom = word.parse().map_or(1.0, |z: f32| z.clamp(ZOOM.0, ZOOM.1));
        }
    }
    found.turn = text.lines().find_map(|l| l.strip_prefix("turn ")).and_then(|t| t.trim().parse::<u8>().ok()).unwrap_or(0) % 4;
    let spin = text.lines().find_map(|l| l.strip_prefix("spin ")).and_then(|t| t.trim().parse::<f32>().ok());
    found.spin = spin.filter(|s| s.is_finite()).map_or(0.0, |s| s.rem_euclid(360.0));
    found
}

pub fn save(root: &Path, kept: &Saved) {
    let state = if kept.hidden { "hidden" } else { "shown" };
    let turn = if kept.turn == 0 { String::new() } else { format!("turn {}\n", kept.turn) };
    let spin = if kept.spin == 0.0 { String::new() } else { format!("spin {}\n", kept.spin) };
    let _ = std::fs::write(file(root), format!("{state}\nzoom {} {}\n{turn}{spin}", kept.zoom[0], kept.zoom[1]));
}

/// The lines about a place, of `places.txt`: a place's name, a tab, a line.
pub fn lore(source: &str, place: &str) -> Vec<String> {
    let wanted = tag(place);
    let lines = source.lines().filter_map(|l| l.split_once('\t'));
    lines.filter(|(name, _)| tag(name) == wanted).map(|(_, line)| line.to_string()).collect()
}

/// The map's keys, as Windows names them; 0 is none. The player's own are in config/map_keys.txt, "name key" lines
/// which the overlay menu writes. "Follow me" is not Home, which opens that menu.
#[derive(PartialEq, Debug, Clone, Copy)]
pub struct Keys {
    pub hide: i32,
    pub size: i32,
    pub next: i32,
    pub turn: i32,
    pub follow: i32,
    pub up: i32,
    pub down: i32,
}

impl Default for Keys {
    fn default() -> Keys {
        // N, M, B, O, P, Page Up, Page Down (M, not L as in the full Rust mod: it is the key of the map this one replaces)
        Keys { hide: 0x4E, size: 0x4D, next: 0x42, turn: 0x4F, follow: 0x50, up: 0x21, down: 0x22 }
    }
}

impl Keys {
    pub fn load(root: &Path) -> Keys {
        let mut keys = Keys::default();
        for line in std::fs::read_to_string(root.join("config/map_keys.txt")).unwrap_or_default().lines() {
            let Some((name, key)) = line.split_once(' ') else { continue };
            let Ok(key) = key.trim().parse() else { continue };
            match name {
                "hide" => keys.hide = key,
                "size" => keys.size = key,
                "next" => keys.next = key,
                "turn" => keys.turn = key,
                "follow" => keys.follow = key,
                "up" => keys.up = key,
                "down" => keys.down = key,
                _ => {}
            }
        }
        keys
    }

    /// What the keys ask of the map. Zoom stays on + and -, beside Backspace or on the number pad, and the wheel.
    pub fn commands(&self) -> [(i32, Command); 8] {
        [
            (self.hide, Command::Toggle),
            (self.size, Command::Expand),
            (self.next, Command::Next),
            (self.turn, Command::Turn),
            (0xBB, Command::ZoomIn),
            (0x6B, Command::ZoomIn),
            (0xBD, Command::ZoomOut),
            (0x6D, Command::ZoomOut),
        ]
    }

    /// The two lines under the big map, saying the keys as they are.
    pub fn hints(&self, floors: bool) -> [String; 2] {
        let said = |parts: &[(String, &str)]| {
            let parts = parts.iter().filter(|p| !p.0.is_empty());
            parts.map(|(key, does)| format!("{key}  {does}")).collect::<Vec<_>>().join("   ")
        };
        let first = said(&[
            (name(self.size), "Mini Map"),
            (name(self.hide), "hide"),
            (name(self.next), "next task"),
            ("Wheel, + -".into(), "zoom"),
        ]);
        let turn = match name(self.turn) {
            key if key.is_empty() => "Right-drag".to_string(),
            key => format!("Right-drag, {key}"),
        };
        let mut second = vec![(turn, "turn")];
        if floors {
            let level = [name(self.up), name(self.down)].into_iter().filter(|k| !k.is_empty());
            second.push((level.collect::<Vec<_>>().join(" "), "level"));
            second.push((name(self.follow), "follow me"));
        }
        [first, said(&second)]
    }
}

/// A key as it is printed on the keyboard; nothing for none.
fn name(key: i32) -> String {
    match key {
        0x30..=0x39 | 0x41..=0x5A => (key as u8 as char).to_string(),
        0x70..=0x87 => format!("F{}", key - 0x6F),
        0x60..=0x69 => format!("Num {}", key - 0x60),
        0x21 => "PgUp".into(),
        0x22 => "PgDn".into(),
        0x23 => "End".into(),
        0x24 => "Home".into(),
        0x2D => "Insert".into(),
        0x2E => "Delete".into(),
        0x20 => "Space".into(),
        0x25 => "Left".into(),
        0x26 => "Up".into(),
        0x27 => "Right".into(),
        0x28 => "Down".into(),
        k if k <= 0 || k >= 0xFF => String::new(),
        k => format!("key {k}"),
    }
}

fn tag(name: &str) -> String {
    short(&name.replace(' ', "_"))
}

/// Ahtu's floors for a place, from `<key>.ahtu`: an image and the floor's height on each line.
pub fn floors(text: &str) -> Vec<(String, f32)> {
    text.lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((words.next()?.to_string(), words.next()?.parse().ok()?))
        })
        .collect()
}

/// The floor nearest your height; the first one when you aren't there.
pub fn floor(floors: &[(String, f32)], height: Option<f32>) -> Option<&str> {
    let near = height.and_then(|z| floors.iter().min_by(|a, b| (a.1 - z).abs().total_cmp(&(b.1 - z).abs())));
    near.or_else(|| floors.first()).map(|f| f.0.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_is_taken_once() {
        let dir = test_dir::TestDir::new("pve-mod-mapfeed");
        std::fs::create_dir_all(dir.join("config")).unwrap();
        std::fs::write(dir.join("minimap_cmd"), "expand\n").unwrap();
        assert_eq!(command(&dir), Some(Command::Expand));
        assert_eq!(command(&dir), None);
        assert!(!saved(&dir).hidden);
    }

    #[test]
    fn each_view_keeps_its_own_zoom_between_sessions() {
        let dir = test_dir::TestDir::new("pve-mod-mapzoom");
        std::fs::create_dir_all(dir.join("config")).unwrap();
        std::fs::write(dir.join("minimap_cmd"), "zoomin\n").unwrap();
        assert_eq!(command(&dir), Some(Command::ZoomIn));
        assert_eq!(saved(&dir), Saved::default());
        let kept = Saved { hidden: true, zoom: [1.5625, 0.8], turn: 3, spin: 0.0 };
        save(&dir, &kept);
        assert_eq!(saved(&dir), kept);
        // the Lua mod reads the first line, and so did the map before there was a zoom
        std::fs::write(dir.join("config/minimap.txt"), "hidden\n").unwrap();
        assert_eq!(saved(&dir), Saved { hidden: true, ..Saved::default() });
        assert_eq!(zoomed(1.0, true), ZOOM_STEP);
        assert_eq!(zoomed(ZOOM.1, true), ZOOM.1);
        assert_eq!(zoomed(ZOOM.0, false), ZOOM.0);
    }

    #[test]
    fn the_turn_of_the_full_view_is_asked_for_and_kept() {
        let dir = test_dir::TestDir::new("pve-mod-mapturn");
        std::fs::create_dir_all(dir.join("config")).unwrap();
        std::fs::write(dir.join("minimap_cmd"), "turn\n").unwrap();
        assert_eq!(command(&dir), Some(Command::Turn));
        save(&dir, &Saved { turn: 2, ..Saved::default() });
        assert_eq!(saved(&dir).turn, 2);
        std::fs::write(dir.join("config/minimap.txt"), "shown\nturn 9\n").unwrap();
        assert_eq!(saved(&dir).turn, 1);
    }

    #[test]
    fn the_lines_about_a_place_are_found_by_its_level() {
        let source = "Mini Mine\tOne, \"two\".\nMini Mine\tThree.\nFortress\tNo.\n";
        assert_eq!(lore(source, "Mini_Mine_01"), ["One, \"two\".", "Three."]);
        assert!(lore(source, "Spaceport_01").is_empty());
    }

    #[test]
    fn the_floor_shown_is_the_one_you_are_on() {
        let floors = floors("a.png 1130 Main floor\nb.png 290 Lower floor\n");
        assert_eq!(floor(&floors, Some(300.0)), Some("b.png"));
        assert_eq!(floor(&floors, None), Some("a.png"));
    }
}

#[cfg(test)]
mod sizes {
    use super::*;

    #[test]
    fn the_hull_plates_light_is_the_neon_tube_unless_another_is_chosen() {
        let dir = test_dir::TestDir::new("pve-mod-light");
        std::fs::create_dir_all(dir.join("config")).unwrap();
        assert_eq!(hull_light(&dir), "tube");
        for light in ["cathode", "bulkhead", "beacon", "tube"] {
            std::fs::write(dir.join("config/map_light.txt"), format!("{light}\n")).unwrap();
            assert_eq!(hull_light(&dir), light);
        }
        std::fs::write(dir.join("config/map_light.txt"), "candle").unwrap();
        assert_eq!(hull_light(&dir), "tube");
    }

    #[test]
    fn a_percent_from_the_launcher_is_kept_within_bounds_and_is_whole_without_one() {
        let dir = test_dir::TestDir::new("pve-mod-percent");
        std::fs::create_dir_all(dir.join("config")).unwrap();
        assert_eq!(percent(&dir, "map_size.txt", MAP_SIZE), 1.0);
        std::fs::write(dir.join("config/map_size.txt"), "150\n").unwrap();
        assert_eq!(percent(&dir, "map_size.txt", MAP_SIZE), 1.5);
        std::fs::write(dir.join("config/map_size.txt"), "9000").unwrap();
        assert_eq!(percent(&dir, "map_size.txt", MAP_SIZE), 1.6);
    }
}
