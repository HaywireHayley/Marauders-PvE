//! What the maps are made of besides pictures (`assets/minimap/ahtu-full/maps`; FORMAT.txt in ahtu-full/opus-deliver/proper): every place's
//! floors, what lies on each, and the layer switches, which the launcher shares in `config/map_layers.txt`.
use std::path::{Path, PathBuf};

/// Where the floor pictures, item lists and `floors.txt` are.
pub fn dir(root: &Path) -> PathBuf {
    root.join("assets/minimap/ahtu-full/maps")
}

/// A floor's picture and frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    /// The picture's and the item list's name.
    pub name: String,
    /// The height it starts at; a ship's is above its airlock.
    pub start: f32,
    /// Metres across and down the picture.
    pub size: (u32, u32),
    /// The world X at its top and Y at its left; a ship is framed round its airlock instead.
    pub top: f32,
    pub left: f32,
}

impl Floor {
    /// The place's name, without the floor's number.
    pub fn place(&self) -> &str {
        self.name.rsplit_once('_').map_or(self.name.as_str(), |p| p.0)
    }
}

/// `floors.txt`: name, start, width, height, top, left.
pub fn floors(text: &str) -> Vec<Floor> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|line| {
            let mut w = line.split_whitespace();
            Some(Floor {
                name: w.next()?.to_string(),
                start: w.next()?.parse().ok()?,
                size: (w.next()?.parse().ok()?, w.next()?.parse().ok()?),
                top: w.next()?.parse().ok()?,
                left: w.next()?.parse().ok()?,
            })
        })
        .collect()
}

/// A pawn's middle is this far above the floor it stands on.
const PAWN: f32 = 90.0;

/// The floors of `place`, lowest first, and which of them a pawn at `height` is on: the last that starts no higher
/// than its feet.
pub fn on_floor<'a>(all: &'a [Floor], place: &str, height: f32) -> Option<(&'a Floor, usize, usize)> {
    let of: Vec<&Floor> = all.iter().filter(|f| f.place() == place).collect();
    let i = of.iter().rposition(|f| f.start <= height - PAWN).unwrap_or(0);
    of.get(i).map(|f| (*f, i + 1, of.len()))
}

/// The picture set of a player's ship, from its inside's class: the four insides the maps have. None for any other.
pub fn ship_of(class: &str) -> Option<&'static str> {
    let name = class.strip_prefix("FrigateInside_")?.trim_end_matches("_C").trim_end_matches("_Ai");
    Some(match () {
        _ if name.contains("Capital") || name.contains("Dreadnought") => "ship_capital",
        _ if name == "Strike" || name.starts_with("Heavy") => "ship_strike",
        _ if name == "Fast" || name.ends_with("Interceptor") => "ship_fast",
        _ if name == "Starter" || name.ends_with("Scout") => "ship_scout",
        _ => return None,
    })
}

/// A thing on a floor: metres right of and down from the picture's top left.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub kind: String,
    pub right: f32,
    pub down: f32,
    /// The zoom it is first shown at.
    pub from: f32,
    pub layer: String,
    pub source: String,
    pub unsure: bool,
    pub name: String,
}

impl Item {
    /// Where it is in the world, on the floor `f` whose frame has `top` and `left`.
    pub fn at(&self, (top, left): (f32, f32)) -> (f32, f32) {
        (top - self.down * 100.0, left + self.right * 100.0)
    }

    /// Rooms are a name and no icon; the big places come first and larger.
    pub fn is_room(&self) -> bool {
        self.kind == "room"
    }

    pub fn is_place(&self) -> bool {
        matches!(self.kind.as_str(), "dock" | "pod" | "depot" | "vault" | "spot")
    }
}

/// An item list: `kind right down from layer source sureness [name]`.
pub fn items(text: &str) -> Vec<Item> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|line| {
            let mut w = line.split_whitespace();
            Some(Item {
                kind: w.next()?.to_string(),
                right: w.next()?.parse().ok()?,
                down: w.next()?.parse().ok()?,
                from: w.next()?.parse().ok()?,
                layer: w.next()?.to_string(),
                source: w.next()?.to_string(),
                unsure: w.next()? == "unsure",
                name: w.collect::<Vec<_>>().join(" "),
            })
        })
        .collect()
}

/// A switch of the key. `icon` is its picture's kind, empty for the mod's own live marks.
pub struct Layer {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub on: bool,
}

const fn layer(id: &'static str, name: &'static str, icon: &'static str, on: bool) -> Layer {
    Layer { id, name, icon, on }
}

/// In the order they stand (LAYERS in the mock-ups' art.js).
pub const LAYERS: [Layer; 15] = [
    layer("rooms", "Rooms", "rooms", true),
    layer("exits", "Ways out", "dock", true),
    layer("vaults", "Vaults, depots", "vault", true),
    layer("tasks", "Task spots", "spot", true),
    layer("doors", "Doors", "locked_door", true),
    layer("valuables", "Valuables", "rare_loot", true),
    layer("containers", "Containers", "metal_trunk", true),
    layer("bodies", "Bodies", "body", true),
    layer("gear", "Machines", "forklift", true),
    layer("spawns", "Breach spawns", "spawn", false),
    layer("unsure", "Unsure spots", "unsure", true),
    layer("grid", "Grid", "grid", true),
    layer("way", "Way to task", "", true),
    layer("crew", "Crew", "", true),
    layer("kills", "Kills, drops", "", true),
];

/// Which switches are on, a bit a layer in `LAYERS` order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Switches(u16);

impl Default for Switches {
    fn default() -> Switches {
        Switches(LAYERS.iter().enumerate().filter(|l| l.1.on).fold(0, |bits, (i, _)| bits | 1 << i))
    }
}

impl Switches {
    pub fn all() -> Switches {
        Switches((1 << LAYERS.len()) - 1)
    }

    pub fn on(self, id: &str) -> bool {
        LAYERS.iter().position(|l| l.id == id).is_none_or(|i| self.0 & 1 << i != 0)
    }

    pub fn flip(&mut self, i: usize) {
        self.0 ^= 1 << i;
    }

    /// An unsure spot, or one only a web page gives, needs "Unsure spots" as well as its own layer.
    pub fn shows(self, item: &Item) -> bool {
        self.on(&item.layer) && (!item.unsure && item.source != "web" || self.on("unsure"))
    }

    /// `config/map_layers.txt`, a line a layer: `containers 0`. What it does not say is as usual.
    pub fn read(text: &str) -> Switches {
        let mut found = Switches::default();
        for line in text.lines() {
            let mut w = line.split_whitespace();
            let (Some(id), Some(value)) = (w.next(), w.next()) else { continue };
            if let Some(i) = LAYERS.iter().position(|l| l.id == id) {
                found.0 = found.0 & !(1 << i) | u16::from(value != "0") << i;
            }
        }
        found
    }

    pub fn text(self) -> String {
        LAYERS.iter().map(|l| format!("{} {}\n", l.id, u8::from(self.on(l.id)))).collect()
    }

    pub fn load(root: &Path) -> Switches {
        Switches::read(&std::fs::read_to_string(root.join("config/map_layers.txt")).unwrap_or_default())
    }

    pub fn save(self, root: &Path) {
        let _ = std::fs::write(root.join("config/map_layers.txt"), self.text());
    }
}

/// What a kind is called in the key.
pub fn kind_name(kind: &str) -> &'static str {
    match kind {
        "ammo" => "Ammo Case",
        "briefcase" => "Briefcase",
        "body" => "Dead body",
        "hidden_stash" => "Hidden Stash",
        "industrial" => "Industrial Container",
        "locked_door" => "Locked Door",
        "medical_bag" => "Medical Bag",
        "metal_detector" => "Metal Detector",
        "metal_trunk" => "Metal Trunk",
        "pistol" => "Pistol Loot Table",
        "pressure_suit" => "Pressure Suit",
        "tool_box" => "Tool Box",
        "rare_loot" => "Rare Loot Table",
        "dock" => "Airlock",
        "pod" => "Escape pod",
        "depot" => "Depot",
        "switch" => "Warden Switch",
        "forklift" => "Forklift",
        "safe" => "Locked Safe",
        "locker" => "Locker",
        "motor_oil" => "Motor Oil",
        "vending" => "Vending Machine",
        "slots" => "Slot Machine",
        "security_key" => "P. Security Key",
        "gate_control" => "Gate Control",
        "depot_crate" => "Depot Crate",
        "depot_terminal" => "Depot Terminal",
        "spawn" => "Breach Spawn",
        "spot" => "Task location",
        "engine" => "Engine",
        "extinguisher" => "Fire Extinguisher",
        "periscope" => "Periscope",
        "pilot" => "Pilot Control",
        "salvage_lever" => "Salvage Bay Lever",
        "turret" => "Turret Control",
        "vault" => "Vault",
        "canister" => "Red Canister",
        _ => "Other",
    }
}

/// The kinds shown, rooms left out, in the key's order: places, then loot, doors, bodies, each by name.
pub fn kinds_shown<'a>(items: impl Iterator<Item = &'a Item>) -> Vec<&'a str> {
    let rank = |k: &str| {
        let place = matches!(k, "dock" | "pod" | "depot" | "vault" | "spot");
        let cat = match k {
            "locked_door" | "switch" | "gate_control" | "metal_detector" => 2,
            "body" | "spawn" => 3,
            _ => 1,
        };
        (u8::from(!place), cat)
    };
    let mut kinds: Vec<&str> = items.filter(|i| !i.is_room()).map(|i| i.kind.as_str()).collect();
    kinds.sort_by_key(|k| (rank(k), *k));
    kinds.dedup();
    kinds
}

/// Room for names and icons on the map: each claims a box round a middle, and a box that overlaps another is refused.
#[derive(Default)]
pub struct Room(Vec<(f32, f32, f32, f32)>);

impl Room {
    pub fn take(&mut self, (x, y): (f32, f32), (w, h): (f32, f32)) {
        self.0.push((x, y, w, h));
    }

    pub fn free(&mut self, at: (f32, f32), size: (f32, f32)) -> bool {
        let clear = self.0.iter().all(|q| (q.0 - at.0).abs() >= (q.2 + size.0) / 2.0 || (q.1 - at.1).abs() >= (q.3 + size.1) / 2.0);
        if clear {
            self.take(at, size);
        }
        clear
    }
}

/// Where the dashes of a route lie along `points`, `gap` apart: the middle of each and the way it runs, degrees.
pub fn dashes(points: &[(f32, f32)], gap: f32) -> Vec<((f32, f32), f32)> {
    let mut found = Vec::new();
    let mut ahead = gap / 2.0;
    for pair in points.windows(2) {
        let (dx, dy) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
        let long = dx.hypot(dy);
        if long < 0.01 {
            continue;
        }
        let angle = dy.atan2(dx).to_degrees();
        while ahead <= long {
            found.push(((pair[0].0 + dx * ahead / long, pair[0].1 + dy * ahead / long), angle));
            ahead += gap;
        }
        ahead -= long;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOORS: &str = "# picture start width height top left\nA_1 -1000000 100 200 5000 -700\nA_2 260 100 200 5000 -700\nship_scout_2 427 150 150 1 2\n";

    #[test]
    fn the_floor_is_the_last_that_starts_no_higher_than_your_feet() {
        let all = floors(FLOORS);
        assert_eq!(all.len(), 3);
        assert_eq!(all[2].place(), "ship_scout");
        let at = |z| on_floor(&all, "A", z).map(|f| (f.0.name.clone(), f.1, f.2));
        assert_eq!(at(300.0), Some(("A_1".into(), 1, 2)));
        assert_eq!(at(360.0), Some(("A_2".into(), 2, 2)));
        assert_eq!(at(-9999.0).unwrap().1, 1);
        assert_eq!(on_floor(&all, "B", 0.0), None);
    }

    #[test]
    fn every_ship_inside_has_its_pictures() {
        for (class, ship) in [
            ("FrigateInside_Starter_C", "ship_scout"),
            ("FrigateInside_AssaultScout_C", "ship_scout"),
            ("FrigateInside_Strike_Ai_C", "ship_strike"),
            ("FrigateInside_HeavyRaider_C", "ship_strike"),
            ("FrigateInside_Fast_C", "ship_fast"),
            ("FrigateInside_StarInterceptor_C", "ship_fast"),
            ("FrigateInside_Capital_C", "ship_capital"),
            ("FrigateInside_RaiderDreadnought_C", "ship_capital"),
        ] {
            assert_eq!(ship_of(class), Some(ship), "{class}");
        }
        assert_eq!(ship_of("FrigateInside_VIP_C"), None);
    }

    #[test]
    fn an_item_line_is_read_and_placed_in_the_world() {
        let found = items("# kind\nroom 70.9 95.6 1 rooms ahtu sure Gate control\nspawn 1 2 1 spawns ahtu unsure\nbad line\n");
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].name.as_str(), found[0].is_room(), found[1].unsure), ("Gate control", true, true));
        assert_eq!(found[1].at((1000.0, -500.0)), (800.0, -400.0));
    }

    #[test]
    fn the_switches_are_kept_and_an_unsure_spot_needs_both() {
        let mut on = Switches::default();
        assert!(on.on("rooms") && !on.on("spawns"));
        assert_eq!(Switches::read(&on.text()), on);
        assert_eq!(Switches::read("containers 0\nbogus 1\n").on("containers"), false);
        let spawn = items("spawn 1 2 1 spawns ahtu unsure").remove(0);
        assert!(!on.shows(&spawn));
        on.flip(9);
        assert!(on.shows(&spawn));
        on.flip(10);
        assert!(!on.shows(&spawn));
        assert!(Switches::all().shows(&spawn));
    }

    #[test]
    fn the_key_lists_each_kind_once_places_first() {
        let found = items("ammo 0 0 1 containers ahtu sure\nroom 0 0 1 rooms ahtu sure X\ndock 0 0 1 exits ahtu sure\nbody 0 0 1 bodies ahtu sure\nammo 1 1 1 containers ahtu sure\n");
        assert_eq!(kinds_shown(found.iter()), ["dock", "ammo", "body"]);
    }

    #[test]
    fn names_that_would_lie_on_each_other_are_refused() {
        let mut room = Room::default();
        assert!(room.free((0.0, 0.0), (40.0, 20.0)));
        assert!(!room.free((30.0, 0.0), (40.0, 20.0)));
        assert!(room.free((0.0, 24.0), (40.0, 20.0)));
    }

    #[test]
    fn dashes_follow_the_route_round_its_corners() {
        let found = dashes(&[(0.0, 0.0), (30.0, 0.0), (30.0, 30.0)], 20.0);
        assert_eq!(found, [((10.0, 0.0), 0.0), ((30.0, 0.0), 0.0), ((30.0, 20.0), 90.0)]);
    }
}
