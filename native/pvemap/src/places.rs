//! The places of a raid's map: each station's walkable interior, found from the things that stand in it (contract
//! actors and airlocks), and framed around them.

/// A frame reaches this far around a place's known spots.
const MARGIN: f32 = 5000.0;
/// An airlock with no station in its name joins a place this close, at most.
const LOOSE_AIRLOCK: f32 = 20000.0;

pub type At = (f32, f32, f32);

/// The level in "/Game/Maps/X.X:PersistentLevel.Name".
pub fn level_of(path: &str) -> Option<&str> {
    let before = &path[..path.find(":PersistentLevel")?];
    let start = before.rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(0, |i| i + 1);
    Some(&before[start..]).filter(|level| !level.is_empty())
}

/// A level or a tag cut to its first five letters, which is how one is matched to the other.
pub fn short(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let key: String = lower.strip_prefix("node_").unwrap_or(&lower).chars().filter(char::is_ascii_lowercase).take(5).collect();
    // a contract's tag where its first letters don't match the level's
    if key == "priso" { "penal".into() } else { key }
}

pub fn distance(a: At, b: At) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)).sqrt()
}

pub struct Place {
    pub key: String,
    spots: Vec<At>,
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

impl Place {
    pub fn spots(&self) -> &[At] {
        &self.spots
    }

    /// Its floor plan's width and height in pixels.
    pub fn cells(&self) -> (u32, u32) {
        let cells = |length: f32| (length / crate::floorplan::CELL).ceil() as u32;
        (cells(self.y1 - self.y0), cells(self.x1 - self.x0))
    }

    fn add(&mut self, at: At) {
        self.spots.push(at);
        self.x0 = self.x0.min(at.0 - MARGIN);
        self.x1 = self.x1.max(at.0 + MARGIN);
        self.y0 = self.y0.min(at.1 - MARGIN);
        self.y1 = self.y1.max(at.1 + MARGIN);
    }
}

#[derive(Default)]
pub struct Places {
    all: Vec<Place>,
}

impl Places {
    pub fn all(&self) -> &[Place] {
        &self.all
    }

    pub fn add(&mut self, level: &str, at: At) {
        let i = self.all.iter().position(|p| p.key == level).unwrap_or_else(|| {
            let empty = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            self.all.push(Place { key: level.into(), spots: Vec::new(), x0: empty.0, x1: empty.1, y0: empty.2, y1: empty.3 });
            self.all.len() - 1
        });
        self.all[i].add(at);
    }

    /// An airlock that sits in the space map's own level (`Space_...`), not its station's: it goes to the station its
    /// name points to, else the nearest one.
    pub fn loose(&mut self, name: &str, at: At) -> Option<String> {
        let tag = name.strip_prefix("StationAirlockDockingAreaAbility").unwrap_or(name);
        let tag = short(tag);
        let named = self.all.iter().position(|p| short(&p.key) == tag);
        let nearest = || {
            let near = |p: &Place| p.spots.iter().map(|s| distance(*s, at)).fold(f32::MAX, f32::min);
            let found = self.all.iter().enumerate().map(|(i, p)| (near(p), i)).min_by(|a, b| a.0.total_cmp(&b.0));
            found.filter(|(d, _)| *d < LOOSE_AIRLOCK).map(|(_, i)| i)
        };
        let i = named.or_else(nearest)?;
        self.all[i].add(at);
        Some(self.all[i].key.clone())
    }

    /// The place whose frame holds this spot.
    pub fn at(&self, at: (f32, f32)) -> Option<&Place> {
        self.all.iter().find(|p| at.0 >= p.x0 && at.0 <= p.x1 && at.1 >= p.y0 && at.1 <= p.y1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_is_read_from_an_objects_path() {
        let path = "/Game/Maps/Penal_Colony_01.Penal_Colony_01:PersistentLevel.Contract_Hold_3";
        assert_eq!(level_of(path), Some("Penal_Colony_01"));
        assert_eq!(level_of("/Engine/Transient.Thing"), None);
    }

    #[test]
    fn a_place_is_framed_around_its_spots() {
        let mut places = Places::default();
        places.add("Mini_Mine", (0.0, 0.0, 0.0));
        places.add("Mini_Mine", (1000.0, -2000.0, 300.0));
        let p = &places.all()[0];
        assert_eq!((p.x0, p.x1, p.y0, p.y1), (-5000.0, 6000.0, -7000.0, 5000.0));
        assert_eq!(p.cells(), (120, 110), "width runs along Y, height along X");
        assert_eq!(places.at((500.0, 0.0)).map(|p| p.key.as_str()), Some("Mini_Mine"));
        assert!(places.at((50000.0, 0.0)).is_none());
    }

    #[test]
    fn an_airlock_outside_any_station_joins_the_one_it_names_or_the_nearest() {
        let mut places = Places::default();
        places.add("Penal_Colony_01", (0.0, 0.0, 0.0));
        places.add("Asteriod_Mine_01", (90000.0, 0.0, 0.0));
        // named after the penal colony though nearer the mine; TAG_KEYS: its short name differs
        places.loose("StationAirlockDockingAreaAbility_Prison_2", (80000.0, 0.0, 0.0));
        assert_eq!(places.all()[0].x1, 85000.0);
        places.loose("StationAirlockDockingAreaAbility_Unknown_1", (101000.0, 0.0, 0.0));
        assert_eq!(places.all()[1].x1, 106000.0);
        places.loose("StationAirlockDockingAreaAbility_Unknown_2", (500000.0, 0.0, 0.0));
        assert_eq!(places.all()[1].x1, 106000.0, "too far from anything");
    }
}
