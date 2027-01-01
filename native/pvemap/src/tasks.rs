//! What there is to do in a raid: your contracts, the campaign step and leaving through a space gate, where each one
//! is, and the next thing to do about the one you follow. The words are the Lua map's.
use crate::places::{distance, short, At};

/// The most dots a route is drawn with.
pub const DOTS: usize = 44;
/// A contract's type (the game's own).
const DELIVER: i64 = 1;

/// Levels whose file name doesn't read well.
const NAMES: [(&str, &str); 4] = [
    ("Asteriod_Mine_01", "Asteroid Mine"),
    ("Capital_Frigate_01_Ai_Interior", "Capital Ship"),
    ("Strike_Frigate_01_Ai_Interior", "Strike Frigate"),
    ("Fast_Frigate_01_Ai_Interior", "Fast Frigate"),
];

/// "Penal_Colony_01" as "Penal Colony".
pub fn place_name(level: &str) -> String {
    if let Some((_, name)) = NAMES.iter().find(|(l, _)| *l == level) {
        return name.to_string();
    }
    let number = level.trim_end_matches(|c: char| c.is_ascii_digit());
    let bare = if number.len() < level.len() { number.strip_suffix('_').unwrap_or(level) } else { level };
    let mut name = String::new();
    for c in bare.replace("Whitebox", "").chars() {
        if c.is_uppercase() && name.ends_with(char::is_lowercase) {
            name.push(' ');
        }
        name.push(if c == '_' { ' ' } else { c });
    }
    name
}

#[derive(Clone)]
pub struct Task {
    /// Its row name; "exit" for leaving through a gate.
    pub row: String,
    pub title: String,
    pub summary: String,
    pub kind: i64,
    pub need: i64,
    pub progress: i64,
    tags: Vec<String>,
    raid_tag: String,
}

/// A contract actor: one of its tags, where it stands and in which station.
pub struct Target {
    pub tag: String,
    pub at: At,
    pub level: String,
}

/// Where a task is done: a station, and the spot in it if it has one.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub level: String,
    pub at: Option<At>,
}

impl Task {
    /// The fields asked of a mission row: name, title, summary, type, amount needed, actor tags, raid tag.
    pub const FIELDS: [&'static str; 7] = [
        "RowName",
        "ContractTitle",
        "InMatchSummary",
        "ContractType",
        "ContractMaxAmountNeeded",
        "ContractRequiredActorTags",
        "RaidTag",
    ];

    pub fn from_row(row: &[String]) -> Option<Task> {
        let [name, title, summary, kind, need, tags, raid_tag] = row else { return None };
        Some(Task {
            row: name.clone(),
            title: title.clone(),
            summary: summary.clone(),
            kind: kind.parse().ok()?,
            need: need.parse().ok()?,
            progress: 0,
            tags: tags.split(',').filter(|t| !t.is_empty()).map(str::to_string).collect(),
            raid_tag: raid_tag.clone(),
        })
    }

    pub fn gate() -> Task {
        Task {
            row: "exit".into(),
            title: "Leave through a space gate".into(),
            summary: "Fly into a gate to take your loot home".into(),
            kind: 0,
            need: 1,
            progress: 0,
            tags: Vec::new(),
            raid_tag: "None".into(),
        }
    }

    /// For the log.
    pub fn describe(&self) -> String {
        let Task { row, kind, need, tags, raid_tag, .. } = self;
        format!("{row} type {kind} need {need} tags [{}] at {raid_tag}", tags.join(","))
    }

    /// Done by handing things in from the menu, not in a raid.
    pub fn from_menu(&self) -> bool {
        self.kind == DELIVER
    }

    pub fn open(&self) -> bool {
        self.progress < self.need
    }

    /// The nearest actor with one of its tags, else the station its raid tag names. None: not in this sector.
    pub fn spot(&self, targets: &[Target], places: &[&str], me: At) -> Option<Spot> {
        let far = |at: At| (at.0 - me.0).powi(2) + (at.1 - me.1).powi(2) + (at.2 - me.2).powi(2);
        let actor = targets.iter().filter(|t| self.tags.contains(&t.tag)).min_by(|a, b| far(a.at).total_cmp(&far(b.at)));
        if let Some(t) = actor {
            return Some(Spot { level: t.level.clone(), at: Some(t.at) });
        }
        if self.raid_tag.is_empty() || self.raid_tag == "None" {
            return None;
        }
        let tag = short(&self.raid_tag);
        let level = places.iter().find(|level| short(level) == tag)?;
        Some(Spot { level: level.to_string(), at: None })
    }
}

/// The task to show: the one followed while it is open, else the first that can be done in this raid.
pub fn follow<'t>(tasks: &'t [Task], followed: Option<&str>, targets: &[Target], places: &[&str]) -> Option<&'t Task> {
    let kept = tasks.iter().find(|t| t.open() && Some(t.row.as_str()) == followed);
    kept.or_else(|| {
        tasks.iter().find(|t| {
            t.open() && (t.row == "exit" || (t.kind != DELIVER && t.spot(targets, places, (0.0, 0.0, 0.0)).is_some()))
        })
    })
}

/// Where you are, as far as the next step depends on it.
pub enum You {
    /// Aboard your ship, docked at a station or not.
    Ship { docked: Option<String>, lock: At, helm: Option<At> },
    /// In a station, with the way back out if one is known.
    Station { level: String, out: Option<At> },
    /// At the helm: where the followed task's station is, and the nearest space gate.
    Flying { at: At, yaw: f32, station: Option<At>, gate: Option<At> },
    Elsewhere,
}

pub struct Stage {
    pub text: String,
    /// Where to walk.
    pub at: Option<At>,
}

/// Closer than this to a station's dock, you are flying into it.
const DOCKING: f32 = 3000.0;

/// A distance in the game's units, as words.
pub fn km(far: f32) -> String {
    if far >= 100_000.0 { format!("{:.1} km", far / 100_000.0) } else { format!("{:.0} m", far / 100.0) }
}

/// Where a spot is from a ship's nose.
pub fn bearing(me: At, yaw: f32, at: At) -> String {
    let (dx, dy) = (at.0 - me.0, at.1 - me.1);
    let side = (dy.atan2(dx).to_degrees() - yaw + 180.0).rem_euclid(360.0) - 180.0;
    let mut turn = if side.abs() < 12.0 {
        "dead ahead".to_string()
    } else if side.abs() > 160.0 {
        "behind you".to_string()
    } else {
        format!("{:.0} deg {}", side.abs(), if side > 0.0 { "right" } else { "left" })
    };
    let up = at.2 - me.2;
    if up.abs() > (dx.hypot(dy) * 0.15).max(1500.0) {
        turn.push_str(if up > 0.0 { ", above you" } else { ", below you" });
    }
    turn
}

/// Evenly spaced dots along a route, `spacing` apart, further if that is what it takes to reach the end.
pub fn dots(points: &[At], spacing: f32) -> Vec<At> {
    let total: f32 = points.windows(2).map(|w| distance(w[0], w[1])).sum();
    let step = spacing.max(total / DOTS as f32);
    let (mut found, mut at) = (Vec::new(), step);
    for leg in points.windows(2) {
        let (a, b, length) = (leg[0], leg[1], distance(leg[0], leg[1]));
        while at < length && found.len() < DOTS {
            let f = at / length;
            found.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f, a.2));
            at += step;
        }
        at -= length;
    }
    found
}

fn howto(task: &Task) -> String {
    let left = (task.need - task.progress).max(1);
    match task.kind {
        5 => format!("Look at it and hold F for {left} s"),
        6 => format!("Stay in the area for {left} s"),
        2 | 7 => format!("{left} kills to go"),
        3 => format!("{left} to destroy"),
        _ => task.summary.clone(),
    }
}

/// `gate` is the seconds until the space gate comes.
pub fn stage(task: &Task, spot: Option<&Spot>, you: &You, gate: i64) -> Stage {
    let say = |text: String, at: Option<At>| Stage { text, at };
    let fly = |name: &str, from: At, yaw: f32, to: At| {
        say(format!("Fly to {name}: {}, {}", km(distance(from, to)), bearing(from, yaw, to)), Some(to))
    };
    if task.row == "exit" {
        if let You::Flying { at, yaw, gate: Some(gate), .. } = you {
            return fly("the space gate", *at, *yaw, *gate);
        }
        let text = if gate > 0 {
            format!("Gate arrives in {}:{:02}", gate / 60, gate % 60)
        } else {
            task.summary.clone()
        };
        return say(text, None);
    }
    let Some(spot) = spot else { return say(task.summary.clone(), None) };
    let name = place_name(&spot.level);
    match you {
        You::Flying { at, yaw, station: Some(station), .. } => {
            if distance(*at, *station) < DOCKING {
                return say(format!("Fly into the docking arm at {name}"), Some(*station));
            }
            fly(&name, *at, *yaw, *station)
        }
        You::Flying { .. } => say(task.summary.clone(), None),
        You::Ship { docked, lock, helm } => {
            if docked.as_deref() == Some(spot.level.as_str()) {
                return say(format!("Go through the airlock into {name}"), Some(*lock));
            }
            let press = if docked.is_some() { "undock" } else { "fly" };
            say(format!("Go to the helm and press F to {press}"), *helm)
        }
        You::Station { level, .. } if *level == spot.level => match spot.at {
            Some(at) => say(howto(task), Some(at)),
            None => say(format!("{} in {name}", howto(task)), None),
        },
        You::Station { out: Some(out), .. } => say("Back to your ship through the airlock".into(), Some(*out)),
        _ => say("Get back to your ship".into(), None),
    }
}

/// The game mode's rules, which only the hosting game has.
#[derive(Clone, Copy)]
pub struct Rules {
    pub warmup: i64,
    pub spawn: i64,
    pub round: i64,
}

/// The raid's clock, as the game state has it.
#[derive(Clone, Copy)]
pub struct Clock {
    pub spawned: bool,
    pub left: i64,
    pub host: Option<Rules>,
}

impl Clock {
    /// Seconds until the space gate comes.
    pub fn gate_in(&self) -> i64 {
        let left = match (self.spawned, self.host) {
            (true, _) => 0,
            (false, Some(r)) if self.left <= r.warmup + 1 => r.spawn,
            (false, Some(r)) => r.spawn - (r.round - self.left),
            // the stock gate, in a stock 25 minute raid
            (false, None) => self.left - 1200,
        };
        left.max(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, kind: &str, need: &str, tags: &str, raid_tag: &str) -> Vec<String> {
        [name, "Title", "Summary", kind, need, tags, raid_tag].iter().map(|s| s.to_string()).collect()
    }

    fn actors() -> Vec<Target> {
        vec![
            Target { tag: "Intel".into(), at: (9000.0, 0.0, 0.0), level: "Mini_Mine_01".into() },
            Target { tag: "Intel".into(), at: (100.0, 0.0, 0.0), level: "Mini_Mine_01".into() },
        ]
    }

    #[test]
    fn a_task_is_at_its_nearest_actor_or_at_the_place_its_raid_tag_names() {
        let t = Task::from_row(&row("a", "5", "3", "Intel,Other", "")).unwrap();
        let places = ["Mini_Mine_01", "Penal_Colony_01"];
        let spot = t.spot(&actors(), &places, (0.0, 0.0, 0.0));
        assert_eq!(spot, Some(Spot { level: "Mini_Mine_01".into(), at: Some((100.0, 0.0, 0.0)) }));
        let kills = Task::from_row(&row("b", "2", "3", "", "Prison")).unwrap();
        assert_eq!(kills.spot(&actors(), &places, (0.0, 0.0, 0.0)), Some(Spot { level: "Penal_Colony_01".into(), at: None }));
        let elsewhere = Task::from_row(&row("c", "2", "3", "", "Navy")).unwrap();
        assert_eq!(elsewhere.spot(&actors(), &places, (0.0, 0.0, 0.0)), None);
    }

    #[test]
    fn the_task_you_follow_is_kept_while_it_is_open() {
        let mut done = Task::from_row(&row("a", "2", "3", "", "MiniMine")).unwrap();
        let open = Task::from_row(&row("b", "2", "3", "", "MiniMine")).unwrap();
        let menu = Task::from_row(&row("c", "1", "1", "", "MiniMine")).unwrap();
        let places = ["Mini_Mine_01"];
        let tasks = [menu.clone(), done.clone(), open.clone(), Task::gate()];
        assert_eq!(follow(&tasks, None, &[], &places).map(|t| t.row.as_str()), Some("a"), "not a menu task");
        done.progress = 3;
        let tasks = [menu, done, open, Task::gate()];
        assert_eq!(follow(&tasks, Some("a"), &[], &places).map(|t| t.row.as_str()), Some("b"));
        assert_eq!(follow(&tasks, Some("exit"), &[], &places).map(|t| t.row.as_str()), Some("exit"));
    }

    #[test]
    fn the_next_step_depends_on_where_you_are() {
        let t = Task::from_row(&row("a", "5", "3", "Intel", "")).unwrap();
        let spot = Some(Spot { level: "Mini_Mine_01".into(), at: Some((100.0, 0.0, 0.0)) });
        let there = stage(&t, spot.as_ref(), &You::Station { level: "Mini_Mine_01".into(), out: None }, 0);
        assert_eq!((there.text.as_str(), there.at), ("Look at it and hold F for 3 s", Some((100.0, 0.0, 0.0))));
        let aboard = |docked: Option<&str>| You::Ship {
            docked: docked.map(str::to_string),
            lock: (1.0, 0.0, 0.0),
            helm: Some((2.0, 0.0, 0.0)),
        };
        let docked = stage(&t, spot.as_ref(), &aboard(Some("Mini_Mine_01")), 0);
        assert_eq!((docked.text.as_str(), docked.at), ("Go through the airlock into Mini Mine", Some((1.0, 0.0, 0.0))));
        let flying = stage(&t, spot.as_ref(), &aboard(None), 0);
        assert_eq!((flying.text.as_str(), flying.at), ("Go to the helm and press F to fly", Some((2.0, 0.0, 0.0))));
        let back = stage(&t, spot.as_ref(), &You::Station { level: "Fortress_01".into(), out: Some((3.0, 0.0, 0.0)) }, 0);
        assert_eq!((back.text.as_str(), back.at), ("Back to your ship through the airlock", Some((3.0, 0.0, 0.0))));
        let gate = stage(&Task::gate(), None, &aboard(None), 95);
        assert_eq!(gate.text, "Gate arrives in 1:35");
    }

    #[test]
    fn flying_the_next_step_is_said_from_the_nose() {
        let t = Task::from_row(&row("a", "5", "3", "Intel", "")).unwrap();
        let spot = Some(Spot { level: "Mini_Mine_01".into(), at: Some((100.0, 0.0, 0.0)) });
        let flying = |station: Option<At>, gate: Option<At>| You::Flying { at: (0.0, 0.0, 0.0), yaw: 0.0, station, gate };
        let far = stage(&t, spot.as_ref(), &flying(Some((0.0, 250_000.0, 0.0)), None), 0);
        assert_eq!((far.text.as_str(), far.at), ("Fly to Mini Mine: 2.5 km, 90 deg right", Some((0.0, 250_000.0, 0.0))));
        let near = stage(&t, spot.as_ref(), &flying(Some((2000.0, 0.0, 0.0)), None), 0);
        assert_eq!(near.text, "Fly into the docking arm at Mini Mine");
        let behind = stage(&Task::gate(), None, &flying(None, Some((-9000.0, 0.0, 9000.0))), 0);
        assert_eq!(behind.text, "Fly to the space gate: 127 m, behind you, above you");
        let waiting = stage(&Task::gate(), None, &flying(None, None), 61);
        assert_eq!(waiting.text, "Gate arrives in 1:01");
        assert_eq!(bearing((0.0, 0.0, 0.0), 0.0, (1000.0, 10.0, 0.0)), "dead ahead");
    }

    #[test]
    fn route_dots_are_spread_evenly_and_reach_the_end_of_a_long_one() {
        let short = dots(&[(0.0, 0.0, 0.0), (100.0, 0.0, 0.0)], 30.0);
        assert_eq!(short.iter().map(|d| d.0.round()).collect::<Vec<_>>(), [30.0, 60.0, 90.0]);
        let long = dots(&[(0.0, 0.0, 0.0), (0.0, 44_000.0, 0.0), (0.0, 88_000.0, 0.0)], 30.0);
        assert!(long.len() <= DOTS && long.last().unwrap().1 > 85_000.0);
    }

    #[test]
    fn places_read_as_words() {
        assert_eq!(place_name("Penal_Colony_01"), "Penal Colony");
        assert_eq!(place_name("MerchantShip_01"), "Merchant Ship");
        assert_eq!(place_name("Asteriod_Mine_01"), "Asteroid Mine");
    }

    #[test]
    fn the_gate_counts_down_from_what_the_raid_was_set_to() {
        let clock = |spawned, left, host| Clock { spawned, left, host };
        assert_eq!(clock(true, 100, None).gate_in(), 0);
        assert_eq!(clock(false, 1500, None).gate_in(), 300, "a joiner keeps the stock rule");
        let host = Some(Rules { warmup: 15, spawn: 240, round: 1500 });
        assert_eq!(clock(false, 10, host).gate_in(), 240, "warming up");
        assert_eq!(clock(false, 1400, host).gate_in(), 140);
    }
}
