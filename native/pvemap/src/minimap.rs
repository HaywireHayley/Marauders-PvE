//! The minimap (docs/PLAN-map-rust.md): the floor plan of your ship or of the station you are in, or space round
//! your ship; your task, its next step and the way there; marks. A plan not cached yet is scanned by the hosting
//! game. N hides it, L opens the full view, O turns it, + and - zoom, B follows the next task.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::crewhud;
use crate::floorplan::{Scan, CELL, FINE};
use crate::game::{Game, Handle, Obj, Value};
use crate::mapdata::{self, Floor, Item, Switches};
use crate::mapfeed::{self, Command, Saved, Source};
use crate::mapfull::{Control, FloorFacts, Lie, Placed, Sheet};
use crate::maplook::{self, Look};
use crate::mapmarks::Marks;
use crate::mapmouse::Mouse;
use crate::mapui::{put_all, Job, Said, Ui, MINI};
use crate::places::{distance, level_of, short, At, Place, Places};
use crate::tasks::{follow, km, place_name, stage, Clock, Rules, Spot, Stage, Target, Task, You};
use crate::widgets;

/// The full view of space keeps at least this much round what it shows.
const SPACE_PAD: f32 = 20000.0;
/// How long the line about a place stays over the step.
const ARRIVAL: Duration = Duration::from_secs(9);
/// Between looks at what the Lua mod passes on and at the keys.
const FEED: Duration = Duration::from_millis(200);
/// The settings' and the maps' files are read this often.
const RIGHT_BUTTON: i32 = 0x02;
/// Degrees the map turns to a unit of the pointer's way.
const SPIN: f32 = 0.35;
/// The settings' and the maps' files are read this often.
const SETTINGS: Duration = Duration::from_secs(1);
/// Between looks for locked doors: a look goes through every object.
const DOORS: Duration = Duration::from_secs(30);
/// World units from the middle of the map to its edge.
const RANGE: f32 = 3200.0;
/// A ship's frame reaches this far around its airlock. Its interior moves between raids, so it is framed from there.
const RADIUS: f32 = 7500.0;
/// This close to the ship's airlock you are aboard.
const ABOARD: f32 = 16000.0;
/// Between looks for what is not there yet: a look goes through every object in the game.
const LOOK: Duration = Duration::from_secs(5);
/// Between surveys once some places are known: only a station streaming in changes anything.
const RESURVEY: Duration = Duration::from_secs(20);
/// The navmesh is asked for this long in a frame.
const BUDGET: Duration = Duration::from_millis(2);
/// The navmesh may still be building: how often a scan that found nothing is tried again, and how far apart.
const TRIES: u32 = 6;
const RETRY: Duration = Duration::from_secs(8);
/// Between looks at the tasks.
const THINK: Duration = Duration::from_secs(1);
/// The view from the helm reaches at least this far, and keeps where you are heading this much inside its edge.
const SPACE_RANGE: f32 = 9000.0;
const SPACE_FIT: f32 = 1.2;
/// Pixels between the dashes of a route.
const SPACING: f32 = 21.0;
/// A route ending this close to the spot gets you there.
const NEAR: f32 = 500.0;
/// Between looks for space gates, once they can be there.
const GATES: Duration = Duration::from_secs(20);
/// The scope's round window keeps pinned pictures this far from the map's edge.
const WINDOW: f32 = 20.0;

/// Before the campaign step's row name, to tell it from a contract's.
const CHAPTER: &str = "campaign:";

/// A plan's edges in the world: the top of the picture is +X, its right +Y.
#[derive(Clone, Copy)]
struct Frame {
    x1: f32,
    y0: f32,
    cells: (u32, u32),
}

/// What the full view calls where you are, from the plan's key.
fn place_label(key: &str) -> String {
    match key {
        "" => "Space".to_string(),
        key if key.starts_with("ship_") => "Your ship".to_string(),
        key if key.starts_with("Capital_Frigate") => "Capital ship".to_string(),
        key => place_name(key),
    }
}

/// Where the plan picture goes inside the map for a player at `me` facing `yaw`.
struct Drawn {
    position: (f32, f32),
    size: (f32, f32),
    pivot: (f32, f32),
    angle: f32,
}

fn draw(frame: &Frame, view: &View) -> Drawn {
    let size = (frame.cells.0 as f32 * CELL * view.scale, frame.cells.1 as f32 * CELL * view.scale);
    let spot = ((view.focus.1 - frame.y0) * view.scale, (frame.x1 - view.focus.0) * view.scale);
    Drawn {
        position: (view.side / 2.0 - spot.0, view.side / 2.0 - spot.1),
        size,
        pivot: (spot.0 / size.0, spot.1 / size.1),
        angle: view.angle,
    }
}

/// The sizes, longest side, of a plan drawn from a full sheet: the game makes no smaller copies of a texture, and a
/// big one shown small drops its thin lines.
pub const LEVELS: [u32; 3] = [1024, 2048, 4096];

/// The floor of the drawing `file`, drawn from Ahtu's full sheet where this machine has it (`sheets.rs`): the smallest
/// size no smaller than the `shown` pixels it fills.
fn sharp(dir: &Path, file: &str, look: Look, shown: f32) -> Option<(PathBuf, u32)> {
    let name = file.strip_prefix("ahtu/")?.strip_suffix(".png")?;
    let plans = dir.join("ahtu-full/plans").join(look.name());
    let at = |level: u32| plans.join(format!("{name}-{level}.png"));
    let level = LEVELS.into_iter().find(|l| *l as f32 >= shown).unwrap_or(LEVELS[2]);
    at(LEVELS[0]).exists().then(|| (at(level), level))
}

/// What the map costs, said in the log now and then while it runs.
#[derive(Default)]
struct Cost {
    since: Option<Instant>,
    frames: u32,
    spent: Duration,
    worst: Duration,
}

impl Cost {
    const EVERY: Duration = Duration::from_secs(10);

    fn add(&mut self, took: Duration, now: Instant) -> Option<String> {
        let since = *self.since.get_or_insert(now);
        self.frames += 1;
        self.spent += took;
        self.worst = self.worst.max(took);
        let over = now.saturating_duration_since(since);
        if over < Self::EVERY {
            return None;
        }
        let us = |d: Duration| d.as_secs_f64() * 1e6;
        let said = format!(
            "pve-map: perf: map {:.0} us a frame, {:.0} at worst, {:.0} frames a second",
            us(self.spent) / f64::from(self.frames),
            us(self.worst),
            f64::from(self.frames) / over.as_secs_f64(),
        );
        *self = Cost { since: Some(now), ..Cost::default() };
        Some(said)
    }
}

/// Whether a text box has the keyboard: a letter typed there is not a key of the map's.
fn typing(game: &Game) -> bool {
    let boxes = game.all_of("EditableTextBox").into_iter();
    boxes.chain(game.all_of("EditableText")).any(|b| game.call(b, "HasKeyboardFocus", &[]) == Ok(Value::Bool(true)))
}

/// `pan` after the mouse carried the picture `by` map units: never more than `reach` world units, the whole of what
/// the full view shows before it is zoomed, so that all of it can be reached and none of it lost.
fn dragged(pan: (f32, f32), view: &View, by: (f32, f32), reach: f32) -> (f32, f32) {
    let (sin, cos) = view.angle.to_radians().sin_cos();
    let (x, y) = (by.0 * cos + by.1 * sin, by.1 * cos - by.0 * sin);
    ((pan.0 + y / view.scale).clamp(-reach, reach), (pan.1 - x / view.scale).clamp(-reach, reach))
}

/// How far your arrow is turned: with a map that does not turn with you, by where you face and however the map lies.
fn arrow_turn(view: Option<View>, yaw: f32) -> f32 {
    view.map_or(0.0, |v| (yaw + v.angle).rem_euclid(360.0))
}

/// `<name>.txt` beside a cached plan: its width and height.
fn plan_size(dir: &Path, name: &str) -> Option<(u32, u32)> {
    let text = std::fs::read_to_string(dir.join(format!("{name}.txt"))).ok()?;
    let mut n = text.split_whitespace().map(|n| n.parse().ok().filter(|n| *n > 0));
    Some((n.next()??, n.next()??))
}

/// What the map shows: the world spot in its middle, pixels to a world unit, how far the world is turned and the
/// side of the map.
#[derive(Clone, Copy)]
struct View {
    focus: (f32, f32),
    scale: f32,
    angle: f32,
    side: f32,
    round: bool,
}

impl View {
    /// The small map: you in the middle, facing up.
    fn near(me: At, yaw: f32, range: f32) -> View {
        View { focus: (me.0, me.1), scale: MINI / 2.0 / range, angle: -yaw, side: MINI, round: false }
    }

    /// The full view of a plan: all of it, north up.
    fn whole(frame: &Frame, side: f32) -> View {
        let (w, h) = (frame.cells.0 as f32 * CELL, frame.cells.1 as f32 * CELL);
        View { focus: (frame.x1 - h / 2.0, frame.y0 + w / 2.0), scale: side / w.max(h), angle: 0.0, side, round: false }
    }

    /// The full view of space: everything given, north up.
    fn around(me: At, spots: &[At], side: f32) -> View {
        let (mut x0, mut x1, mut y0, mut y1) = (me.0, me.0, me.1, me.1);
        for at in spots {
            (x0, x1, y0, y1) = (x0.min(at.0), x1.max(at.0), y0.min(at.1), y1.max(at.1));
        }
        let pad = (x1 - x0).max(y1 - y0).max(SPACE_PAD) * 0.12;
        let span = (x1 - x0).max(y1 - y0) + 2.0 * pad;
        View { focus: ((x0 + x1) / 2.0, (y0 + y1) / 2.0), scale: side / span.max(1.0), angle: 0.0, side, round: false }
    }

    /// Closer or further. The full view closes in on you, or you could zoom only into its middle.
    fn zoom(self, by: f32, you: Option<At>) -> View {
        let focus = you.filter(|_| by > 1.0).map_or(self.focus, |at| (at.0, at.1));
        View { focus, scale: self.scale * by, ..self }
    }

    /// The full view turned by quarters, clockwise.
    fn turned(self, quarters: u8) -> View {
        View { angle: f32::from(quarters % 4) * 90.0, ..self }
    }

    /// Turned on by `degrees` more.
    fn spun(self, degrees: f32) -> View {
        View { angle: (self.angle + degrees).rem_euclid(360.0), ..self }
    }

    /// Carried off its middle by `pan`, in world units.
    fn panned(self, pan: (f32, f32)) -> View {
        View { focus: (self.focus.0 + pan.0, self.focus.1 + pan.1), ..self }
    }

    /// Where a world spot is on the map, which may be off it.
    fn project(&self, at: At) -> (f32, f32) {
        let (dx, dy) = ((at.1 - self.focus.1) * self.scale, (self.focus.0 - at.0) * self.scale);
        let (sin, cos) = self.angle.to_radians().sin_cos();
        (self.side / 2.0 + dx * cos - dy * sin, self.side / 2.0 + dx * sin + dy * cos)
    }

    /// Pulled in to the edge when it is off the map.
    fn pinned(&self, at: At) -> (f32, f32) {
        let (x, y) = self.project(at);
        if self.round {
            let middle = self.side / 2.0;
            let far = (x - middle).hypot(y - middle);
            let pull = ((middle - WINDOW) / far.max(1.0)).min(1.0);
            return (middle + (x - middle) * pull, middle + (y - middle) * pull);
        }
        (x.clamp(12.0, self.side - 12.0), y.clamp(12.0, self.side - 12.0))
    }

    fn inside(&self, (x, y): (f32, f32)) -> bool {
        if self.round {
            let middle = self.side / 2.0;
            return (x - middle).hypot(y - middle) < middle - WINDOW + 4.0;
        }
        x > 0.0 && y > 0.0 && x < self.side && y < self.side
    }
}

/// The spot to walk or fly to, if this view is of the same place it was worked out in: indoors, or space when you
/// are at the helm.
fn on_this_view(spot: Option<At>, space: bool, piloting: bool) -> Option<At> {
    spot.filter(|_| space == piloting)
}

/// How far to walk, whether it is up or down from you, and whether the way there is known.
fn to_go(me: At, at: At, route: Option<&Route>) -> (String, String) {
    let straight = distance(me, at);
    // from a spot off the navmesh (an airlock chamber) the path has no length: the straight line then
    let far = route.map(|r| r.length).filter(|l| *l > 1.0 || straight < NEAR).unwrap_or(straight);
    let level = match at.2 - me.2 {
        up if up > 300.0 => ", up a level",
        up if up < -300.0 => ", down a level",
        _ => "",
    };
    let short = route.is_some_and(|r| r.points.last().is_some_and(|end| distance(*end, at) > NEAR));
    let partial = if short { "\nRoute not fully known: follow it as far as it goes" } else { "" };
    (km(far), format!("{level}{partial}").trim_start_matches([',', '\n']).trim_start().to_string())
}

/// A walk along the navmesh.
struct Route {
    points: Vec<At>,
    length: f32,
}

/// The raid's clock; the rules of it only where the game is hosted.
fn clock(game: &Game, mine: Obj<'_>) -> Option<Clock> {
    let statics = game.find("/Script/Engine.Default__GameplayStatics")?;
    let state = widgets::ask(game, statics, "GetGameState", &[Value::Obj(mine)])?;
    let int = |of: Obj<'_>, name: &str| match game.get(of, name) {
        Ok(Value::Int(i)) => Some(i),
        Ok(Value::Float(x)) => Some(x as i64),
        _ => None,
    };
    let host = widgets::ask(game, statics, "GetGameMode", &[Value::Obj(mine)]).and_then(|mode| {
        Some(Rules {
            warmup: int(mode, "WarmupTime").unwrap_or(15),
            spawn: int(mode, "TimeTillEvacSpawn")?,
            round: int(mode, "RoundTime")?,
        })
    });
    Some(Clock { spawned: game.get(state, "EvacSpawned") == Ok(Value::Bool(true)), left: int(state, "RemainingTime")?, host })
}

struct Ship {
    inside: Handle,
    airlock: Handle,
    helms: Vec<At>,
    key: String,
}

/// The plan you are standing on: its file name, its frame and where a scan of it can start.
struct Here {
    key: String,
    frame: Frame,
    seeds: Vec<At>,
    /// Your ship's airlock, aboard.
    lock: Option<At>,
}

#[derive(Default)]
pub struct Minimap {
    root: PathBuf,
    bridge: PathBuf,
    /// Hidden or not, and the zooms, as last read.
    saved: Saved,
    big: bool,
    mouse: Mouse,
    cost: Cost,
    /// The task list last written down.
    noted: String,
    /// How far the full view has been dragged, in world units.
    pan: (f32, f32),
    /// The layer switches, the new maps' floors, their item lists, and the floor on the map.
    switches: Switches,
    map_keys: mapfeed::Keys,
    source: Source,
    maps: Option<Vec<Floor>>,
    listed: HashMap<String, Vec<Item>>,
    on_floor: Option<(Floor, usize, usize)>,
    /// The floor you are on, and the other one the full view was asked to show.
    yours: usize,
    browsing: Option<usize>,
    /// The button was down last frame, and it went down on the map and not on a control.
    was_down: bool,
    dragging: bool,
    fed: Option<Instant>,
    marks: Marks,
    crew_hud: crewhud::CrewHud,
    /// The small map is the minimal one.
    minimal: bool,
    /// Where the small map last ended, and the crew's meters under it.
    under: f32,
    crew_end: Option<f32>,
    /// Where the pointer was while the right button turns the map.
    turning: Option<f32>,
    /// The tasks as the full view lists them, made when they are thought about.
    jobs: Vec<Job>,
    /// The plan's size in squares, and whether this place needs no scan: the files are asked once a second.
    on_disk: HashMap<String, (Option<(u32, u32)>, bool)>,
    read: Option<Instant>,
    /// The player's own controller, for what happens between frames.
    mine: Option<Handle>,
    /// The marks switched off in the F10 settings.
    no_kills: bool,
    no_drops: bool,
    no_crew: bool,
    no_lore: bool,
    no_map: bool,
    no_tasks: bool,
    doors: Vec<(Handle, At)>,
    /// When the doors were last looked for, where, and whether that was the second look: what streams in late.
    no_doors: bool,
    doors_looked: Option<(Instant, String, bool)>,
    /// The zoom on the screen, on its way to the one chosen, and when it last moved.
    zoom_now: Option<([f32; 2], Instant)>,
    /// The launcher's size and solidity for the map.
    sized: (f32, f32),
    /// Ahtu's floors for the places looked up so far: none for most.
    floors: HashMap<String, Vec<(String, f32)>>,
    /// Places reached this raid, and the line about the last one.
    arrived: Vec<String>,
    arrival: Option<(String, Instant)>,
    bottom: String,
    searched: Option<Instant>,
    ship: Option<Ship>,
    places: Places,
    surveyed: Option<Instant>,
    scan: Option<(String, Scan)>,
    /// Scans that found no floor: how many, and when the last one gave up.
    failed: HashMap<String, (u32, Instant)>,
    ui: Option<Ui>,
    /// What stands where, from the last survey: the contract actors and the stations' airlocks.
    targets: Vec<Target>,
    locks: Vec<(String, At)>,
    /// Your contracts and the campaign step.
    tasks: Vec<Task>,
    thought: Option<Instant>,
    followed: Option<String>,
    title: String,
    /// The followed task's progress and need.
    count: (i64, i64),
    /// Seconds to the space gate, as last read.
    gate_in: Option<i64>,
    /// The plan you are on, for its name over the full view.
    place: String,
    /// The screen pixels the plan's longest side fills at the zoom chosen, as last drawn.
    plan_px: f32,
    look: Look,
    stage: Option<Stage>,
    /// Where you came into a station from your ship.
    entry: Option<(String, At)>,
    aboard: bool,
    /// The stations seen from space: their docking points, and the hulls of those that fly.
    docks: Vec<(String, At)>,
    hulls: Vec<(String, Handle)>,
    gates: Vec<At>,
    gates_looked: Option<Instant>,
    route: Option<Route>,
}

fn location<'e>(game: &'e Game, of: Obj<'e>, function: &str) -> Option<At> {
    match game.call(of, function, &[]) {
        Ok(Value::Vec3(x, y, z)) => Some((x, y, z)),
        _ => None,
    }
}

/// Only the hosting game has a game mode, and with it a navmesh.
fn hosting(game: &Game, context: Obj<'_>) -> bool {
    game.find("/Script/Engine.Default__GameplayStatics")
        .is_some_and(|statics| widgets::ask(game, statics, "GetGameMode", &[Value::Obj(context)]).is_some())
}

impl Minimap {
    pub fn new(root: PathBuf, bridge: PathBuf) -> Minimap {
        Minimap { root, bridge, ..Minimap::default() }
    }

    fn plans(&self) -> PathBuf {
        self.root.join("assets/minimap")
    }

    /// Where this machine's own scans go: finer than the plans shipped, and shown in their place.
    fn scans(&self) -> PathBuf {
        self.bridge.join("map_scan")
    }

    /// Every frame of a raid, for each player controller that ticks here. A host's game has one for every friend
    /// too, and only your own draws your map.
    pub fn raid(&mut self, game: &Game, mine: Obj<'_>, now: Instant) {
        if game.call(mine, "IsLocalPlayerController", &[]) != Ok(Value::Bool(true)) {
            return;
        }
        let began = Instant::now();
        self.frame(game, mine, now);
        self.crew(game, mine, now);
        if let Some(said) = self.cost.add(began.elapsed(), now) {
            game.log(&said);
        }
    }

    fn frame(&mut self, game: &Game, mine: Obj<'_>, now: Instant) {
        // a ship from the raid before is gone, and so are its places and widget
        if self.ship.as_ref().is_some_and(|s| game.resolve(s.inside).is_none() || game.resolve(s.airlock).is_none()) {
            self.ship = None;
            self.forget();
        }
        if self.ui.as_ref().is_some_and(|u| game.resolve(u.host).is_none()) {
            self.ui = None;
            self.forget();
        }
        self.mine = game.keep(mine);
        if !self.fed.is_some_and(|at| now < at + FEED) {
            self.fed = Some(now);
            self.listen(game, now);
        }
        self.keys(game);
        if self.saved.hidden || self.no_map {
            self.show(game, false);
            self.tell_bottom();
            return;
        }
        let Some(pawn) = widgets::object(game, mine, "Pawn") else {
            self.show(game, false);
            return;
        };
        // flying: the view from space is not here yet, and there is no floor under a ship
        let piloting = widgets::class_of(game, pawn).is_some_and(|class| game.name(class).starts_with("Ship_"));
        let Some(me) = location(game, pawn, "K2_GetActorLocation") else { return };
        // looked for again until it is there: a joiner's game has the host's ship a while after the pawn
        if self.ship.is_none() && !self.searched.is_some_and(|at| now < at + LOOK) {
            self.searched = Some(now);
            self.ship = Self::find(game, me);
        }
        self.step_scan(game, mine, now);
        let mut here = if piloting { None } else { self.here(game, me) };
        // somewhere not known yet: a station that has streamed in since the last look
        let wait = if self.places.all().is_empty() { LOOK } else { RESURVEY };
        let missing = if piloting { self.docks.is_empty() } else { here.is_none() || self.places.all().is_empty() };
        if missing && !self.surveyed.is_some_and(|at| now < at + wait) {
            self.surveyed = Some(now);
            self.survey(game);
            here = if piloting { None } else { self.here(game, me) };
        }
        // a ship faces where its nose does, you face where you look
        let yaw = if piloting {
            location(game, pawn, "K2_GetActorRotation").map(|r| r.1)
        } else {
            match game.get(mine, "ControlRotation.Yaw") {
                Ok(Value::Float(yaw)) => Some(yaw as f32),
                _ => None,
            }
        };
        let Some(yaw) = yaw else { return };
        if let Some(key) = here.as_ref().map(|h| h.key.clone()).filter(|k| !k.starts_with("ship_") && !self.no_lore) {
            self.arrive(game, &key, now);
        }
        if !self.thought.is_some_and(|at| now < at + THINK) {
            self.thought = Some(now);
            self.think(game, mine, me, here.as_ref(), piloting.then_some(yaw), now);
            self.jobs = self.list();
        }
        let mut plan = None;
        self.on_floor = None;
        if let Some(here) = here {
            let key = here.key.clone();
            self.on_floor = self.floor_for(&here, me.2);
            self.yours = self.on_floor.as_ref().map_or(0, |f| f.1);
            // a floor shown is one of this place; your own is following
            self.browsing = self.browsing.filter(|_| self.big).filter(|l| *l != self.yours && self.on_floor.as_ref().is_some_and(|f| *l <= f.2));
            if let (Some(level), Some(floors)) = (self.browsing, self.maps.as_ref()) {
                if let Some((floor, ..)) = self.on_floor.as_mut() {
                    let place = floor.place().to_string();
                    if let Some(other) = floors.iter().filter(|f| f.place() == place).nth(level - 1) {
                        // a ship's decks share the frame round its airlock, not the one in the file
                        let framed = (floor.top, floor.left);
                        *floor = other.clone();
                        if here.lock.is_some() {
                            (floor.top, floor.left) = framed;
                        }
                    }
                }
                if let Some(f) = self.on_floor.as_mut() {
                    f.1 = level;
                }
            }
            let drawn = self.on_floor.is_some();
            if !self.on_disk.contains_key(&key) {
                let cells = plan_size(&self.plans(), &key).or_else(|| plan_size(&self.scans(), &key));
                // a host scans what it has no fine picture of; a place Ahtu drew needs none
                let ahtu = self.source == Source::Ahtu && self.plans().join(format!("ahtu/{key}.ahtu")).exists();
                let has = ahtu || self.scans().join(format!("{key}.png")).exists();
                self.on_disk.insert(key.clone(), (cells, has));
            }
            let (cells, has) = self.on_disk[&key];
            if let Some(cells) = cells {
                plan = Some((key.clone(), Frame { cells, ..here.frame }));
            }
            let has = has || drawn;
            if !has {
                self.start_scan(game, mine, me, here, now);
            }
        }
        // a floor of the new maps is the plan, in its own frame
        if let Some((floor, ..)) = &self.on_floor {
            let frame = Frame { x1: floor.top, y0: floor.left, cells: floor.size };
            plan = Some((floor.name.clone(), frame));
        }
        if plan.is_none() && !piloting && self.title.is_empty() {
            self.show(game, false);
            return;
        }
        if self.ui.is_none() {
            self.ui = Ui::build(game, mine, &self.root, &self.bridge, self.look, mapfeed::hull_light(&self.root), self.minimal);
        }
        self.show(game, true);
        if let Some(ui) = self.ui.as_mut() {
            (ui.size, ui.solid) = self.sized;
        }
        self.lay_out(game);
        match self.ui.as_ref().filter(|_| self.big) {
            Some(ui) => self.mouse.take(game, mine, ui),
            None => self.give_mouse_back(game),
        }
        // at the helm, or nowhere there is a plan of: the view is of space
        let space = piloting || (self.big && plan.is_none());
        let (from, yaw) = match self.hull(game).filter(|_| space && !piloting) {
            Some(hull) => hull,
            None => (me, yaw),
        };
        let place = self.on_floor.as_ref().map(|f| f.0.place().to_string()).filter(|p| !p.starts_with("ship_"));
        self.place = plan.as_ref().filter(|_| !space).map(|(key, _)| place.unwrap_or_else(|| key.clone())).unwrap_or_default();
        let drawn = match plan {
            Some((key, frame)) if !space && self.put_on_map(game, mine, &key, me.2) => Some(frame),
            _ => None,
        };
        if drawn.is_none() {
            self.on_floor = None;
        }
        self.marks.tick(game, mine, self.switches.on("crew"), now);
        self.ease_zoom(now);
        self.draw_map(game, drawn, from, yaw, (space, piloting));
        self.draw_text(game, me, piloting, now);
        if let Some(ui) = self.ui.as_mut() {
            ui.animate(game, now);
        }
        self.tell_bottom();
    }

    /// The crew's nametags and meters: there whether the map is or not.
    fn crew(&mut self, game: &Game, mine: Obj<'_>, now: Instant) {
        if widgets::object(game, mine, "Pawn").is_none() {
            self.crew_hud.forget(game);
            self.crew_end = None;
            return;
        }
        let small = self.ui.as_ref().filter(|u| u.shown && !u.big).map(|u| u.bottom());
        self.under = small.unwrap_or(self.under);
        // with the map hidden, the rows of the minimal crew move up to the top
        let bottom = if (self.saved.hidden || self.no_map) && self.crew_hud.minimal() { 26.0 } else { self.under };
        let under = crewhud::Under { bottom, big: self.big };
        self.crew_end = self.crew_hud.frame(game, mine, &self.root, &self.bridge, self.look, under, now);
    }

    /// A step of the way to the zoom chosen: a press glides there.
    fn ease_zoom(&mut self, now: Instant) {
        let chosen = self.saved.zoom;
        let (mut shown, at) = self.zoom_now.unwrap_or((chosen, now));
        let part = 1.0 - (-now.saturating_duration_since(at).as_secs_f32() * 14.0).exp();
        for (shown, chosen) in shown.iter_mut().zip(chosen) {
            *shown += (chosen - *shown) * part;
            if (*shown - chosen).abs() < 0.005 {
                *shown = chosen;
            }
        }
        self.zoom_now = Some((shown, now));
    }

    /// The keys, and what the Lua mod passes on.
    fn listen(&mut self, game: &Game, now: Instant) {
        let command = mapfeed::command(&self.bridge);
        self.obey(command);
        if let Some(command) = command {
            self.heard(game, command);
        }
        if self.read.is_some_and(|at| now < at + SETTINGS) {
            return;
        }
        self.read = Some(now);
        self.on_disk.clear();
        // read again and again: they are the player's files to edit too
        if self.turning.is_none() {
            self.saved = mapfeed::saved(&self.root);
        }
        self.switches = Switches::load(&self.root);
        self.map_keys = mapfeed::Keys::load(&self.root);
        self.source = mapfeed::source(&self.root);
        // the launcher's choice: the map is made again in it
        self.look = Look::read(&std::fs::read_to_string(self.root.join("config/map_look.txt")).unwrap_or_default());
        let light = mapfeed::hull_light(&self.root);
        if let Some(ui) = self.ui.as_ref().filter(|u| u.look != self.look || u.light != light || u.mini.is_some() != self.minimal) {
            if let Some(host) = game.resolve(ui.host) {
                let _ = game.call(host, "RemoveFromParent", &[]);
            }
            game.log(&format!("pve-map: look {}, {light}", self.look.name()));
            self.give_mouse_back(game);
            self.ui = None;
        }
        self.minimal = mapfeed::flag(&self.root, "map_minimal.txt");
        self.sized = (
            mapfeed::percent(&self.root, "map_size.txt", mapfeed::MAP_SIZE),
            mapfeed::percent(&self.root, "map_solid.txt", mapfeed::MAP_SOLID),
        );
        let settings = std::fs::read_to_string(self.root.join("config/ai_tuning.txt")).unwrap_or_default();
        let off = |name: &str| settings.lines().any(|l| l.trim() == format!("Features:{name}=0"));
        self.no_lore = off("LORE_ARRIVAL");
        (self.no_map, self.no_tasks) = (off("MINIMAP"), off("MAP_TASKS"));
        (self.no_kills, self.no_drops) = (off("MAP_KILLS"), off("MAP_DROPS"));
        self.no_crew = off("MAP_CREW");
        if off("MAP_DOORS") {
            self.doors.clear();
            self.doors_looked = None;
        }
        self.no_doors = off("MAP_DOORS");
        if self.no_lore {
            self.arrival = None;
        }
    }

    /// The map's keys. They say nothing while you are typing.
    fn keys(&mut self, game: &Game) {
        for (key, command) in self.map_keys.commands() {
            if game.key(key) && !typing(game) {
                self.obey(Some(command));
                self.heard(game, command);
            }
        }
    }

    fn heard(&mut self, game: &Game, command: Command) {
        let state = if self.saved.hidden { "hidden" } else if self.big { "full view" } else { "small" };
        game.log(&format!("pve-map: {command:?}, now {state}"));
        // think again at once: a key was pressed
        if let Some(ui) = self.ui.as_mut() {
            ui.press();
        }
        self.thought = None;
    }

    /// Someone fell (`Multi_Deathevent`).
    pub fn death(&mut self, game: &Game, who: Obj<'_>, now: Instant) {
        if let Some(at) = location(game, who, "K2_GetActorLocation") {
            self.marks.death(at, now);
        }
    }

    /// Something was dropped from an inventory (`Server_DropInHud`): marked where you stand, if it was yours.
    pub fn dropped(&mut self, game: &Game, inventory: Obj<'_>) {
        let Some(mine) = self.mine.and_then(|m| game.resolve(m)) else { return };
        let Some(pawn) = widgets::object(game, mine, "Pawn") else { return };
        let owner = widgets::ask(game, inventory, "GetOwner", &[]);
        if owner != Some(mine) && owner != Some(pawn) {
            return;
        }
        if let Some(at) = location(game, pawn, "K2_GetActorLocation") {
            self.marks.dropped(at);
        }
    }

    /// A key or a button of the map.
    fn obey(&mut self, command: Option<Command>) {
        let mut saved = self.saved;
        match command {
            Some(Command::Toggle) => saved.hidden = !saved.hidden,
            // the full view's key with the map hidden brings it back, at the other size
            Some(Command::Expand) => (saved.hidden, self.big) = (false, !self.big),
            Some(Command::Turn) => saved.turn = (saved.turn + 1) % 4,
            Some(Command::Next) => self.follow_next(),
            Some(press @ (Command::ZoomIn | Command::ZoomOut)) => {
                let zoom = &mut saved.zoom[usize::from(self.big)];
                *zoom = mapfeed::zoomed(*zoom, press == Command::ZoomIn);
            }
            None => {}
        }
        if saved != self.saved {
            self.saved = saved;
            mapfeed::save(&self.root, &saved);
        }
    }

    /// The new maps' floor for where you are, if you chose them and there is one.
    fn floor_for(&mut self, here: &Here, height: f32) -> Option<(Floor, usize, usize)> {
        if self.source != Source::Maps {
            return None;
        }
        let root = &self.root;
        let floors = self.maps.get_or_insert_with(|| {
            mapdata::floors(&std::fs::read_to_string(mapdata::dir(root).join("floors.txt")).unwrap_or_default())
        });
        let (place, height) = match here.lock {
            Some(lock) => (mapdata::ship_of(here.key.strip_prefix("ship_")?)?, height - lock.2),
            None => (here.key.as_str(), height),
        };
        let (floor, level, levels) = mapdata::on_floor(floors, place, height)?;
        let mut floor = floor.clone();
        // your ship is not always in the same spot: framed round its airlock
        if let Some(lock) = here.lock {
            (floor.top, floor.left) = (lock.0 + floor.size.0 as f32 * CELL / 2.0, lock.1 - floor.size.1 as f32 * CELL / 2.0);
        }
        Some((floor, level, levels))
    }

    /// Which floor of the place shown the height `height` is on.
    fn level_at(&self, height: f32) -> Option<usize> {
        let (floor, ..) = self.on_floor.as_ref()?;
        mapdata::on_floor(self.maps.as_ref()?, floor.place(), height).map(|f| f.1)
    }

    /// The task after the one followed, of those that can be done in this raid.
    fn follow_next(&mut self) {
        let places: Vec<&str> = self.places.all().iter().map(|p| p.key.as_str()).collect();
        let gate = Task::gate();
        let can: Vec<&Task> = self
            .tasks
            .iter()
            .chain(std::iter::once(&gate))
            .filter(|t| follow(std::slice::from_ref(*t), None, &self.targets, &places).is_some())
            .collect();
        let now = can.iter().position(|t| Some(&t.row) == self.followed.as_ref());
        // with nothing chosen yet the first is the one shown
        let next = can.get((now.unwrap_or(0) + 1) % can.len().max(1));
        self.followed = next.map(|t| t.row.clone());
    }

    /// Shows another floor of this place on the full view; your own floor is following again.
    fn browse(&mut self, level: usize) {
        if let Some((_, _, levels)) = self.on_floor {
            self.browsing = Some(level.clamp(1, levels)).filter(|l| *l != self.yours);
        }
    }

    /// Back to your floor, over you.
    fn follow_me(&mut self) {
        self.browsing = None;
        self.pan = (0.0, 0.0);
    }

    /// The job card clicked, followed if it can be done in this raid.
    fn follow_card(&mut self, card: usize) {
        if let Some(row) = self.followable(card) {
            self.followed = Some(row);
            self.thought = None;
        }
    }

    fn can_follow(&self, card: usize) -> bool {
        self.followable(card).is_some()
    }

    /// The job on this card, if it can be done in this raid.
    fn followable(&self, card: usize) -> Option<String> {
        let places: Vec<&str> = self.places.all().iter().map(|p| p.key.as_str()).collect();
        let gate = Task::gate();
        let task = self.tasks.iter().chain(std::iter::once(&gate)).nth(card)?;
        follow(std::slice::from_ref(task), None, &self.targets, &places).map(|_| task.row.clone())
    }

    /// The first time you reach a place in a raid, a line about it sits over the step for a while.
    fn arrive(&mut self, game: &Game, key: &str, now: Instant) {
        if self.arrived.iter().any(|a| a == key) {
            return;
        }
        self.arrived.push(key.to_string());
        let lines = mapfeed::lore(include_str!("places.txt"), key);
        // any one of them: which is of no consequence
        let pick = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_micros());
        let Some(line) = lines.get(pick as usize % lines.len().max(1)) else { return };
        game.log(&format!("pve-map: reached {key}"));
        self.arrival = Some((format!("{}: {line}", place_name(key)), now + ARRIVAL));
    }

    /// Where your ship is as seen from space, and where its nose points.
    fn hull(&self, game: &Game) -> Option<(At, f32)> {
        let inside = game.resolve(self.ship.as_ref()?.inside)?;
        let hull = widgets::object(game, inside, "SpaceshipToPairTo")?;
        let at = location(game, hull, "K2_GetActorLocation")?;
        Some((at, location(game, hull, "K2_GetActorRotation")?.1))
    }

    /// Where the small panel ends, for what the Lua mod draws under it; empty while there is none.
    fn tell_bottom(&mut self) {
        let small = self.ui.as_ref().filter(|u| u.shown && !u.big);
        let end = self.crew_end.into_iter().chain(small.map(|u| u.bottom())).reduce(f32::max);
        let bottom = end.map(|y| format!("{}", y.ceil())).unwrap_or_default();
        if bottom != self.bottom {
            let _ = std::fs::write(self.bridge.join("map_bottom"), &bottom);
            self.bottom = bottom;
        }
    }

    fn lay_out(&mut self, game: &Game) {
        let big = self.big;
        if let Some(ui) = self.ui.as_mut().filter(|u| u.big != big) {
            ui.arrange(game, big);
        }
    }

    fn forget(&mut self) {
        self.places = Places::default();
        self.scan = None;
        self.failed.clear();
        self.targets.clear();
        self.locks.clear();
        self.tasks.clear();
        self.followed = None;
        self.title.clear();
        self.count = (0, 0);
        self.gate_in = None;
        self.place.clear();
        self.stage = None;
        self.entry = None;
        self.surveyed = None;
        self.searched = None;
        self.docks.clear();
        self.hulls.clear();
        self.gates.clear();
        self.gates_looked = None;
        self.route = None;
        self.marks = Marks::default();
        self.under = 0.0;
        self.crew_end = None;
        self.on_floor = None;
        self.browsing = None;
        self.doors.clear();
        self.doors_looked = None;
        self.arrived.clear();
        self.arrival = None;
        self.big = false;
    }

    fn draw_map(&mut self, game: &Game, frame: Option<Frame>, me: At, yaw: f32, (space, piloting): (bool, bool)) {
        let jobs = if self.big { self.jobs.len() } else { 0 };
        let target = on_this_view(self.stage.as_ref().and_then(|s| s.at), space, piloting);
        // another floor than yours: nothing of yours is drawn on it, and the task only if it is there
        let stray = self.browsing.is_some() && !space;
        let target = target.filter(|at| !stray || self.level_at(at.2) == self.on_floor.as_ref().map(|f| f.1));
        let stations: Vec<(String, At)> = if space {
            let at = |p: &Place| Some((place_name(&p.key), self.station(game, &p.key, me)?));
            self.places.all().iter().filter_map(at).collect()
        } else {
            Vec::new()
        };
        let gates: Vec<At> = if space { self.gates.clone() } else { Vec::new() };
        let side = self.ui.as_ref().map_or(MINI, |u| u.side);
        let view = if space && self.big {
            let spots: Vec<At> = stations.iter().map(|s| s.1).chain(gates.iter().copied()).collect();
            Some(View::around(me, &spots, side))
        } else if space {
            let range = target.map_or(SPACE_RANGE, |at| (distance(me, at) * SPACE_FIT).max(SPACE_RANGE));
            Some(View::near(me, yaw, range))
        } else {
            frame.map(|f| if self.big { View::whole(&f, side) } else { View::near(me, yaw, RANGE) })
        };
        let round = self.look == Look::Scope && !self.big;
        // the full view lies as you turned it; the small one turns with you
        let view = view.map(|v| if self.big { v.turned(self.saved.turn).spun(self.saved.spin) } else { v });
        let minimal = self.ui.as_ref().is_some_and(|u| u.mini.is_some()) && !self.big;
        let view = view.map(|v| if minimal { View { side: crate::mapmini::SIDE, ..v } } else { v });
        // the zoom chosen, not the one on the way to it: the plan's size changes once a press
        if let Some((view, frame)) = view.zip(frame) {
            let longest = frame.cells.0.max(frame.cells.1) as f32 * CELL;
            let ui = self.ui.as_ref().map_or(1.0, |u| u.dpi * if self.big { 1.0 } else { u.size });
            self.plan_px = longest * view.scale * self.saved.zoom[usize::from(self.big)] * ui;
        }
        let view = view.map(|v| View { round, ..v.zoom(self.zoom_now.map_or(self.saved.zoom, |z| z.0)[usize::from(self.big)], self.big.then_some(me)) });
        let (pointer, held) = match view.filter(|_| self.big) {
            Some(view) => self.point(game, &view),
            None => (None, false),
        };
        let view = view.map(|v| if self.big { v.panned(self.pan) } else { v });
        let switches = self.switches;
        let way: Vec<At> = match target {
            Some(at) if space => vec![me, at],
            Some(_) => self.route.as_ref().map(|r| r.points.clone()).unwrap_or_default(),
            None => Vec::new(),
        };
        let way: Vec<(f32, f32)> = view.filter(|_| switches.on("way") && !stray).map(|v| way.iter().map(|a| v.project(*a)).collect()).unwrap_or_default();
        let dashes: Vec<((f32, f32), f32)> = mapdata::dashes(&way, SPACING).into_iter().filter(|d| view.is_some_and(|v| v.inside(d.0))).collect();
        // your own marks and your crew: on foot only, and only those that fall on the map
        let onfoot = view.filter(|_| !space && !stray);
        let marked = |at: &[At]| -> Vec<(f32, f32)> {
            at.iter().filter_map(|a| onfoot.map(|v| (v, v.project(*a))).filter(|(v, p)| v.inside(*p))).map(|m| m.1).collect()
        };
        let doors: Vec<At> = self.doors.iter().filter(|_| !minimal).map(|d| d.1).collect();
        let only = |id: &str, marks: Vec<(f32, f32)>| if switches.on(id) { marks } else { Vec::new() };
        let (kills, drops, crew, doors) = (
            only("kills", marked(if self.no_kills || minimal { &[] } else { &self.marks.kills })),
            only("kills", marked(if self.no_drops || minimal { &[] } else { &self.marks.drops })),
            only("crew", marked(&if self.no_crew { Vec::new() } else { self.marks.crew(game) })),
            only("doors", marked(&doors)),
        );
        // what the followed task asks, under its marker, when the task is in this place: elsewhere the marker is only the
        // way out. The place's name is the view's title already.
        let title = place_label(&self.place);
        let asks = self.jobs.iter().find(|j| j.followed).map(|j| j.detail.as_str());
        let asks = asks.and_then(|d| d.strip_prefix(title.as_str()).map(|rest| rest.trim_start_matches(['.', ':', ' ']).to_string()));
        let Some(ui) = self.ui.as_mut() else { return };
        let drawn = frame.zip(view).map(|(frame, view)| draw(&frame, &view));
        ui.put_plan(game, drawn.map(|d| (d.position, d.size, d.pivot, d.angle)));
        put_all(game, &mut ui.rings, stations.iter().filter_map(|s| view.map(|v| v.pinned(s.1))));
        put_all(game, &mut ui.gates, gates.iter().filter_map(|g| view.map(|v| v.pinned(*g))));
        put_all(game, &mut ui.kills, kills.into_iter());
        put_all(game, &mut ui.drops, drops.into_iter());
        put_all(game, &mut ui.crew, crew.into_iter());
        put_all(game, &mut ui.doors, doors.into_iter());
        ui.target.put(game, view.zip(target).map(|(v, at)| v.pinned(at)));
        ui.put_ping(game, view.filter(|_| !minimal).zip(target).map(|(v, at)| v.pinned(at)));
        ui.arrow.put(game, view.filter(|_| !stray).map(|v| v.pinned(me)));
        ui.cone.put(game, view.filter(|_| !stray && !minimal).map(|v| v.pinned(me)));
        // where up is north the arrow and what you see turn; where up is where you face they never do
        let turn = arrow_turn(view, yaw);
        for part in [ui.arrow.image, ui.cone.image] {
            if let Some(part) = game.resolve(part) {
                game.change(part, "SetRenderTransformAngle", &[Value::Float(f64::from(turn))]);
            }
        }
        // the stations are named on the full view of space
        let names: Vec<(String, (f32, f32))> = match view.filter(|_| space && self.big) {
            Some(v) => stations.iter().filter(|s| v.inside(v.project(s.1))).map(|s| (s.0.clone(), v.project(s.1))).collect(),
            None => Vec::new(),
        };
        for (i, (label, slot)) in ui.labels.iter().enumerate() {
            let text = names.get(i).map(|n| n.0.as_str()).unwrap_or_default();
            let (Some(label), Some(slot)) = (game.resolve(*label), game.resolve(*slot)) else { continue };
            if ui.labelled[i] != text {
                ui.labelled[i] = text.to_string();
                game.change(label, "SetText", &[Value::Str(text.to_string())]);
                let visibility = if text.is_empty() { widgets::COLLAPSED } else { widgets::SELF_HIT_TEST_INVISIBLE };
                widgets::shown(game, label, visibility);
            }
            if let Some((_, (x, y))) = names.get(i) {
                game.change(slot, "SetPosition", &[Value::Vec2(x + 13.0, y - 8.0)]);
            }
        }
        // the floor's own things: their spots, on the map and in the frame it is drawn in
        let zoom = self.zoom_now.map_or(self.saved.zoom, |z| z.0)[usize::from(self.big)];
        // the small map is always close enough for what comes with a closer look
        let near = if self.big { zoom } else { zoom * 2.0 };
        let floor = self.on_floor.as_ref().filter(|_| frame.is_some() && !space);
        let list: &[Item] = match floor {
            Some((floor, ..)) => {
                let root = &self.root;
                self.listed.entry(floor.name.clone()).or_insert_with(|| {
                    let file = mapdata::dir(root).join(format!("items/{}.items", floor.name));
                    mapdata::items(&std::fs::read_to_string(file).unwrap_or_default())
                })
            }
            None => &[],
        };
        let corner = floor.map(|f| (f.0.top, f.0.left));
        let shown: Vec<Placed<'_>> = list
            .iter()
            .filter(|i| !minimal && i.from <= near && switches.shows(i))
            .filter_map(|i| {
                let (view, corner) = view.zip(corner)?;
                let (x, y) = i.at(corner);
                let at = view.project((x, y, 0.0));
                view.inside(at).then_some((i, at))
            })
            .collect();
        if self.big {
            let lie = view.zip(corner).map(|(v, (top, left))| {
                let origin = v.project((top, left, 0.0));
                let step = |to: (f32, f32)| (to.0 - origin.0, to.1 - origin.1);
                Lie { origin, right: step(v.project((top, left + CELL, 0.0))), down: step(v.project((top - CELL, left, 0.0))) }
            });
            let facts = floor.map(|(f, level, levels)| FloorFacts { size: (f.size.0 as f32, f.size.1 as f32), level: *level, levels: *levels, yours: self.yours });
            let goal = asks.as_deref().zip(view.zip(target).filter(|_| floor.is_some()).map(|(v, at)| v.pinned(at)));
            let sheet = Sheet {
                keys: self.map_keys,
                place: &title,
                floor: facts.as_ref(),
                lie,
                zoom,
                turn: view.map_or(0.0, |v| v.angle),
                jobs: jobs.min(crate::mapui::CARDS),
                switches,
                items: list,
                shown: &shown,
                goal,
                pointer,
                held,
            };
            let at = ui.place();
            ui.full.draw(game, at, &sheet, &dashes);
        } else {
            ui.full.small(game, &shown, near, ui.side, &dashes);
        }
    }

    /// Where a station is, seen from space: the hull of one that flies, else its nearest docking point.
    fn station(&self, game: &Game, level: &str, from: At) -> Option<At> {
        let hull = self.hulls.iter().find(|(l, _)| l == level).and_then(|(_, h)| game.resolve(*h));
        if let Some(at) = hull.and_then(|h| location(game, h, "K2_GetActorLocation")) {
            return Some(at);
        }
        let docks = self.docks.iter().filter(|(l, _)| l == level).map(|(_, at)| *at);
        docks.min_by(|a, b| distance(*a, from).total_cmp(&distance(*b, from)))
    }

    fn draw_text(&mut self, game: &Game, me: At, piloting: bool, now: Instant) {
        let arrival = self.arrival.as_ref().filter(|a| now < a.1).map(|a| a.0.clone());
        let mut far = String::new();
        let step = self.stage.as_ref().map(|stage| match stage.at {
            // flying, the step itself says how far
            Some(at) if !piloting => {
                let (distance, note) = to_go(me, at, self.route.as_ref());
                far = distance;
                if note.is_empty() { stage.text.clone() } else { format!("{}\n{note}", stage.text) }
            }
            _ => stage.text.clone(),
        });
        let mut step = step.unwrap_or_default();
        if let Some(arrival) = arrival {
            step = format!("{arrival}\n\n{step}");
        }
        let gate = match self.gate_in {
            Some(0) => "Gate open".to_string(),
            Some(left) => format!("Gate in {}:{:02}", left / 60, left % 60),
            None => String::new(),
        };
        let place = place_label(&self.place);
        let minimal = self.ui.as_ref().is_some_and(|u| u.mini.is_some()) && !self.big;
        let jobs = if self.big || minimal { self.jobs.clone() } else { Vec::new() };
        let now_step = self.stage.as_ref().map(|s| s.text.clone()).unwrap_or_default();
        let said = Said { title: self.title.clone(), far, step, now: now_step, gate, place, jobs, count: self.count };
        if let Some(ui) = self.ui.as_mut() {
            ui.say(game, &said);
        }
    }

    /// Every task of the raid for the full view, the followed one marked.
    fn list(&self) -> Vec<Job> {
        let places: Vec<&str> = self.places.all().iter().map(|p| p.key.as_str()).collect();
        let gate = Task::gate();
        let jobs = self.tasks.iter().chain(std::iter::once(&gate)).map(|t| {
            let exit = t.row == "exit";
            let count = match () {
                _ if !t.open() => "done".into(),
                _ if !exit && t.need > 1 => format!("{}/{}", t.progress, t.need),
                _ => String::new(),
            };
            let spot: Option<Spot> = t.spot(&self.targets, &places, (0.0, 0.0, 0.0));
            let spot_in_sector = spot.is_some();
            let place = match spot {
                _ if exit || !t.open() => String::new(),
                _ if t.from_menu() => "From the menu. ".into(),
                Some(spot) => format!("{}. ", place_name(&spot.level)),
                None => "Not in this sector. ".into(),
            };
            let followed = Some(&t.row) == self.followed.as_ref();
            let near = t.open() && !exit && !t.from_menu() && spot_in_sector;
            Job { title: t.title.clone(), count, detail: format!("{place}{}", t.summary), followed, summary: t.summary.clone(), near }
        });
        jobs.collect()
    }

    /// The tasks as they stand, for the launcher to show between raids: title, count, followed and detail to a line.
    fn note_tasks(&mut self) {
        if self.tasks.is_empty() {
            return;
        }
        let line = |j: Job| format!("{}\t{}\t{}\t{}\n", j.title, j.count, u8::from(j.followed), j.detail);
        // the way out, which the list ends with, is not one of them
        let noted: String = self.list().into_iter().take(self.tasks.len()).map(line).collect();
        if noted != self.noted {
            let _ = std::fs::write(self.root.join("config/last_tasks.txt"), &noted);
            self.noted = noted;
        }
    }

    /// Once a second: the tasks, how far along they are, and the next step of the one you follow.
    fn think(&mut self, game: &Game, mine: Obj<'_>, me: At, here: Option<&Here>, helm: Option<f32>, now: Instant) {
        self.route = None;
        let Some(statics) = game.find("/Script/Engine.Default__GameplayStatics") else { return };
        let ctx = Value::Obj(mine);
        let Some(instance) = widgets::ask(game, statics, "GetGameInstance", &[ctx]) else { return };
        // every time: the contracts arrive after the campaign step does
        let tasks = if self.no_tasks { Vec::new() } else { Self::read_tasks(game, mine, instance) };
        if tasks.len() != self.tasks.len() {
            let read: Vec<String> = tasks.iter().map(Task::describe).collect();
            game.log(&format!("pve-map: tasks: {}", read.join("; ")));
        }
        self.tasks = tasks;
        self.note_tasks();
        if self.tasks.is_empty() {
            self.title.clear();
            self.count = (0, 0);
            self.stage = None;
            return;
        }
        if let Ok(rows) = game.list(instance, "ActiveMissions", &[], &["MissionRow", "Progress"]) {
            for row in rows {
                let [name, progress] = row.as_slice() else { continue };
                if let (Some(task), Ok(progress)) = (self.tasks.iter_mut().find(|t| &t.row == name), progress.parse()) {
                    task.progress = progress;
                }
            }
        }
        if let Ok(Value::Int(progress)) = game.get(instance, "PrologueChapter.Progress") {
            if let Some(chapter) = self.tasks.iter_mut().find(|t| t.row.starts_with(CHAPTER)) {
                chapter.progress = progress;
            }
        }
        let places: Vec<&str> = self.places.all().iter().map(|p| p.key.as_str()).collect();
        let mut tasks = self.tasks.clone();
        tasks.push(Task::gate());
        let Some(task) = follow(&tasks, self.followed.as_deref(), &self.targets, &places) else {
            self.title.clear();
            self.count = (0, 0);
            self.stage = None;
            return;
        };
        let spot = task.spot(&self.targets, &places, me);
        let station = here.filter(|h| !h.key.starts_with("ship_")).map(|h| h.key.clone());
        let ship = self.ship.as_ref().filter(|_| here.is_some_and(|h| h.key.starts_with("ship_")));
        let far = |at: &At| distance(me, *at);
        self.gate_in = clock(game, mine).map(|c| c.gate_in());
        let gate = self.gate_in.unwrap_or(0);
        let place = here.map(|h| h.key.as_str()).unwrap_or_default();
        let again = match &self.doors_looked {
            Some((at, looked, again)) if looked == place => (!again && now >= *at + DOORS).then_some(true),
            _ => Some(false),
        };
        if let Some(again) = again.filter(|_| !self.no_doors) {
            self.doors_looked = Some((now, place.to_string(), again));
            let at = |d: Obj<'_>| Some((game.keep(d)?, location(game, d, "K2_GetActorLocation")?));
            self.doors = game.all_of("RaidLockedDoor").into_iter().filter_map(at).collect();
        }
        let shut = |d: Obj<'_>| ["bIsUnlocked", "bIsOpen"].iter().all(|p| game.get(d, p) != Ok(Value::Bool(true)));
        self.doors.retain(|(door, _)| game.resolve(*door).is_some_and(shut));
        // they appear when the timer runs out, and a look goes through every object
        if gate == 0 && self.gates.is_empty() && !self.gates_looked.is_some_and(|at| now < at + GATES) {
            self.gates_looked = Some(now);
            let found = game.all_of("EscapeZoneSpaceGate_C").into_iter();
            self.gates = found.filter_map(|g| location(game, g, "K2_GetActorLocation")).collect();
        }
        let you = if let Some(yaw) = helm {
            let station = spot.as_ref().and_then(|s| self.station(game, &s.level, me));
            let gate = self.gates.iter().copied().min_by(|a, b| far(a).total_cmp(&far(b)));
            You::Flying { at: me, yaw, station, gate }
        } else if let Some(ship) = ship {
            self.aboard = true;
            let lock = game.resolve(ship.airlock).and_then(|a| location(game, a, "K2_GetComponentLocation"));
            let Some(lock) = lock else { return };
            let helm = ship.helms.iter().copied().min_by(|a, b| far(a).total_cmp(&far(b)));
            You::Ship { docked: self.docked(game, ship), lock, helm }
        } else if let Some(level) = station {
            if std::mem::take(&mut self.aboard) {
                self.entry = Some((level.clone(), me));
            }
            let locks = self.locks.iter().filter(|(l, _)| *l == level).map(|(_, at)| *at);
            // back the way you came in: not every station has airlocks
            let came = self.entry.as_ref().filter(|(l, _)| *l == level).map(|(_, at)| *at);
            let near = |to: At| locks.clone().min_by(move |a, b| distance(*a, to).total_cmp(&distance(*b, to)));
            let out = match came {
                Some(came) => near(came).or(Some(came)),
                None => near(me),
            };
            You::Station { level, out }
        } else {
            You::Elsewhere
        };
        // the gate shown for want of anything else is not a choice: a contract that turns up takes over
        if task.row != "exit" {
            self.followed = Some(task.row.clone());
        }
        self.count = if task.row == "exit" { (0, 0) } else { (task.progress, task.need) };
        self.title = if task.need > 1 && task.row != "exit" {
            format!("{}  {}/{}", task.title, task.progress, task.need)
        } else {
            task.title.clone()
        };
        let next = stage(task, spot.as_ref(), &you, gate);
        if let (None, Some(to)) = (helm, next.at) {
            self.route = Self::walk(game, mine, me, to);
        }
        self.stage = Some(next);
    }

    /// The way there along the navmesh, which only the hosting game has.
    fn walk(game: &Game, mine: Obj<'_>, from: At, to: At) -> Option<Route> {
        let nav = game.find("/Script/NavigationSystem.Default__NavigationSystemV1")?;
        let spot = |at: At| Value::Vec3(at.0, at.1, at.2);
        let args = [Value::Obj(mine), spot(from), spot(to), Value::None, Value::None];
        let path = widgets::ask(game, nav, "FindPathToLocationSynchronously", &args)?;
        let points: Vec<At> = game
            .list(path, "PathPoints", &[], &[""])
            .ok()?
            .iter()
            .filter_map(|row| {
                let mut n = row.first()?.split(' ').map(|n| n.parse::<f32>().ok());
                Some((n.next()??, n.next()??, n.next()??))
            })
            .collect();
        let Ok(Value::Float(length)) = game.call(path, "GetPathLength", &[]) else { return None };
        (points.len() > 1).then_some(Route { points, length: length as f32 })
    }

    /// The station your ship is docked at, if any: the docking volume it is holding.
    fn docked(&self, game: &Game, ship: &Ship) -> Option<String> {
        let inside = game.resolve(ship.inside)?;
        let volume = widgets::object(game, inside, "CurrentDockingVolume")?;
        let owner = widgets::ask(game, volume, "GetOwner", &[])?;
        let station = short(&game.name(widgets::class_of(game, owner)?));
        self.places.all().iter().find(|p| short(&p.key) == station).map(|p| p.key.clone())
    }

    /// The raid's contracts and the campaign step. Empty until the game has them.
    fn read_tasks(game: &Game, mine: Obj<'_>, instance: Obj<'_>) -> Vec<Task> {
        let rows = game.list(mine, "GetAllMissionsForRaid", &[], &Task::FIELDS);
        let mut tasks: Vec<Task> = rows.unwrap_or_default().iter().filter_map(|r| Task::from_row(r)).collect();
        let step = game.get(instance, "PrologueChapter.ChapterStage");
        let chapter = game.get(instance, "PrologueChapter.Chapter");
        if let (Ok(Value::Int(step)), Ok(Value::Str(chapter))) = (step, chapter) {
            let rows = game.list(mine, "GetAllMissionsForChapters", &[Value::Str(chapter)], &Task::FIELDS);
            let row = rows.ok().and_then(|rows| rows.get(step as usize).and_then(|r| Task::from_row(r)));
            if let Some(mut task) = row {
                task.row = format!("{CHAPTER}{}", task.row);
                tasks.push(task);
            }
        }
        tasks
    }

    fn here(&self, game: &Game, me: At) -> Option<Here> {
        let aboard = self.ship.as_ref().and_then(|ship| {
            let lock = location(game, game.resolve(ship.airlock)?, "K2_GetComponentLocation")?;
            (distance(me, lock) < ABOARD).then_some((ship, lock))
        });
        if let Some((ship, lock)) = aboard {
            let cells = (2.0 * RADIUS / CELL) as u32;
            let frame = Frame { x1: lock.0.floor() + RADIUS, y0: lock.1.floor() - RADIUS, cells: (cells, cells) };
            let seeds = std::iter::once(lock).chain(ship.helms.iter().copied()).collect();
            return Some(Here { key: ship.key.clone(), frame, seeds, lock: Some(lock) });
        }
        let place = self.places.at((me.0, me.1))?;
        let frame = Frame { x1: place.x1, y0: place.y0, cells: place.cells() };
        Some(Here { key: place.key.clone(), frame, seeds: place.spots().to_vec(), lock: None })
    }

    /// The nearest ship interior that is not an AI's, with its airlock and helm.
    fn find(game: &Game, me: At) -> Option<Ship> {
        let inside = game
            .all_of("RaidSpaceshipInside")
            .into_iter()
            .filter(|i| game.get(*i, "IsAnAIShip") == Ok(Value::Bool(false)))
            .filter_map(|i| Some((distance(me, location(game, i, "K2_GetActorLocation")?), i)))
            .min_by(|a, b| a.0.total_cmp(&b.0))?
            .1;
        let its_own = |c: &Obj<'_>| widgets::ask(game, *c, "GetOwner", &[]) == Some(inside);
        let airlock = game
            .all_of("RaidUseableAirLockComponent")
            .into_iter()
            .find(|c| game.get(*c, "StationAirLock") == Ok(Value::Bool(false)) && its_own(c))?;
        let helms = game
            .all_of("RaidUseableFrigateHelmComponent")
            .into_iter()
            .filter(its_own)
            .filter_map(|c| location(game, c, "K2_GetComponentLocation"))
            .collect();
        let class = game.name(widgets::class_of(game, inside)?);
        Some(Ship { inside: game.keep(inside)?, airlock: game.keep(airlock)?, helms, key: format!("ship_{class}") })
    }

    /// The stations' interiors loaded now, from what stands in them.
    fn survey(&mut self, game: &Game) {
        let mut places = Places::default();
        let level = |of: Obj<'_>| match game.get(of, "@path") {
            Ok(Value::Str(path)) => level_of(&path).map(str::to_string),
            _ => None,
        };
        let (mut targets, mut locks) = (Vec::new(), Vec::new());
        for actor in game.all_of("SIGISContractActor") {
            if let (Some(level), Some(at)) = (level(actor), location(game, actor, "K2_GetActorLocation")) {
                places.add(&level, at);
                for tag in game.list(actor, "Tags", &[], &[""]).unwrap_or_default().into_iter().flatten() {
                    targets.push(Target { tag, at, level: level.clone() });
                }
            }
        }
        let mut loose = Vec::new();
        for lock in game.all_of("RaidUseableAirLockComponent") {
            if game.get(lock, "StationAirLock") != Ok(Value::Bool(true)) {
                continue;
            }
            let Some(owner) = widgets::ask(game, lock, "GetOwner", &[]) else { continue };
            let (Some(level), Some(at)) = (level(owner), location(game, lock, "K2_GetComponentLocation")) else { continue };
            // the newer maps' airlocks sit in the space map's own level, which is no station
            if level.starts_with("Space_") {
                loose.push((game.name(owner), at));
            } else {
                places.add(&level, at);
                locks.push((level, at));
            }
        }
                for (name, at) in loose {
            if let Some(level) = places.loose(&name, at) {
                locks.push((level, at));
            }
        }
        (self.targets, self.locks) = (targets, locks);
        // what is there seen from space: the stations' docks, by name, and the ships among them by where they sit
        (self.docks, self.hulls) = (Vec::new(), Vec::new());
        for dock in game.all_of("RaidDockingComponent") {
            let Some(owner) = widgets::ask(game, dock, "GetOwner", &[]) else { continue };
            let Some(class) = widgets::class_of(game, owner) else { continue };
            let station = short(&game.name(class));
            let place = places.all().iter().find(|p| short(&p.key) == station);
            if let (Some(place), Some(at)) = (place, location(game, dock, "K2_GetComponentLocation")) {
                self.docks.push((place.key.clone(), at));
            }
        }
        for inside in game.all_of("RaidSpaceshipInside") {
            if game.get(inside, "IsAnAIShip") != Ok(Value::Bool(true)) {
                continue;
            }
            let hull = widgets::object(game, inside, "SpaceshipToPairTo");
            let at = location(game, inside, "K2_GetActorLocation");
            let (Some(hull), Some(at)) = (hull, at) else { continue };
            let near = places.all().iter().find(|p| p.spots().iter().any(|s| distance(*s, at) < 12_000.0));
            if let (Some(place), Some(handle)) = (near, game.keep(hull)) {
                self.hulls.push((place.key.clone(), handle));
            }
        }
        self.places = places;
    }

    fn start_scan(&mut self, game: &Game, mine: Obj<'_>, me: At, here: Here, now: Instant) {
        let given_up = self.failed.get(&here.key).is_some_and(|(n, at)| *n >= TRIES || now < *at + RETRY);
        if self.scan.is_some() || given_up || !hosting(game, mine) {
            return;
        }
        // where you stand is walkable for certain, which a contract object on a shelf is not
        let seeds = std::iter::once(me).chain(here.seeds).collect();
        let size = (here.frame.cells.0 * FINE, here.frame.cells.1 * FINE);
        self.scan = Some((here.key, Scan::new(here.frame.x1, here.frame.y0, size, CELL / FINE as f32, seeds)));
    }

    fn step_scan(&mut self, game: &Game, mine: Obj<'_>, now: Instant) {
        let Some((key, scan)) = &mut self.scan else { return };
        let Some(nav) = game.find("/Script/NavigationSystem.Default__NavigationSystemV1") else { return };
        let started = Instant::now();
        let done = scan.step(
            |x, y, z| {
                let half = CELL / FINE as f32 / 2.0;
                let extent = Value::Vec3(half, half, 300.0);
                let args = [Value::Obj(mine), Value::Vec3(x, y, z), Value::None, Value::None, Value::None, extent];
                match game.call_out(nav, "K2_ProjectPointToNavigation", &args, 2) {
                    Ok((Value::Bool(true), Value::Vec3(_, _, floor))) => Some(floor),
                    _ => None,
                }
            },
            |_| started.elapsed() >= BUDGET,
        );
        if !done {
            return;
        }
        let (key, found) = (key.clone(), scan.png().map(|png| (png, scan.size(), scan.hits())));
        self.scan = None;
        let Some((png, (w, h), hits)) = found else {
            let tried = self.failed.entry(key.clone()).or_insert((0, now));
            *tried = (tried.0 + 1, now);
            if tried.0 == TRIES {
                game.log(&format!("pve-map: no walkable floor found for {key}"));
            }
            return;
        };
        let dir = self.scans();
        let written = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(dir.join(format!("{key}.txt")), format!("{} {}\n", w / FINE, h / FINE)))
            .and_then(|()| std::fs::write(dir.join(format!("{key}.png")), png));
        match written {
            Ok(()) => {
                game.log(&format!("pve-map: floor plan of {key}, {w} x {h}, {hits} floor cells"));
                // on the map at once, over the coarse one
                if let Some(ui) = self.ui.as_mut() {
                    ui.textures.remove(&key);
                    if ui.on_map == key {
                        ui.on_map.clear();
                    }
                }
            }
            Err(e) => game.log(&format!("pve-map: can't write the floor plan of {key}: {e}")),
        }
    }

    /// The plan `key` on the map, or Ahtu's drawing of the floor you are on. False if the game could not.
    fn put_on_map(&mut self, game: &Game, mine: Obj<'_>, key: &str, height: f32) -> bool {
        if let Some((floor, ..)) = &self.on_floor {
            let Some(ui) = self.ui.as_mut() else { return false };
            let long = self.plan_px;
            let level = LEVELS.into_iter().find(|l| *l as f32 >= long).unwrap_or(LEVELS[2]);
            let file = mapdata::dir(&self.root).join(format!("ground/{}-{}-{level}.png", floor.name, ui.look.name()));
            if file.exists() {
                return ui.brush(game, mine, &format!("{}@{level}", floor.name), || Some(file));
            }
            self.on_floor = None;
        }
        let dir = self.plans();
        let floors = self.floors.entry(key.to_string()).or_insert_with(|| {
            mapfeed::floors(&std::fs::read_to_string(dir.join(format!("ahtu/{key}.ahtu"))).unwrap_or_default())
        });
        let wanted = self.source != Source::Scan;
        let drawing = mapfeed::floor(floors, Some(height)).filter(|_| wanted).map(|file| format!("ahtu/{file}"));
        // a drawing's name keeps its ".png", which is how it is told from a scanned plan
        let file = drawing.clone().unwrap_or_else(|| format!("{key}.png"));
        let key = &drawing.unwrap_or_else(|| key.to_string());
        let art = self.bridge.join("map_art");
        let scanned = self.scans().join(&file);
        let Some(ui) = self.ui.as_mut() else { return false };
        let look = ui.look;
        if scanned.exists() {
            return ui.brush(game, mine, key, || maplook::plan_file(&scanned, &art, look));
        }
        match sharp(&dir, &file, look, self.plan_px) {
            Some((drawn, level)) => ui.brush(game, mine, &format!("{key}@{level}"), || Some(drawn)),
            None => ui.brush(game, mine, key, || maplook::plan_file(&dir.join(&file), &art, look)),
        }
    }

    fn give_mouse_back(&mut self, game: &Game) {
        self.mouse.give_back(game, self.ui.as_ref());
        self.pan = (0.0, 0.0);
        (self.was_down, self.dragging) = (false, false);
    }

    /// The buttons and the drag of the full view: where the pointer is, and whether the button is down.
    fn point(&mut self, game: &Game, view: &View) -> (Option<(f32, f32)>, bool) {
        let Some(ui) = self.ui.as_ref() else { return (None, false) };
        let (at, down) = self.mouse.poll(game, ui);
        let control = at.and_then(|at| ui.full.hit(at));
        let pressed = down && !std::mem::replace(&mut self.was_down, down);
        self.was_down = down;
        if pressed {
            game.log(&format!("pve-map: pressed {control:?}"));
            self.dragging = control.is_none();
            match control {
                Some(Control::Level(level)) => self.browse(level),
                Some(Control::Follow) => self.follow_me(),
                Some(Control::Panel) => {}
                Some(Control::Layer(i)) => self.switches.flip(i),
                Some(Control::All) => self.switches = Switches::all(),
                Some(Control::Usual) => self.switches = Switches::default(),
                Some(Control::Job(i)) => self.follow_card(i),
                None => {}
            }
            if matches!(control, Some(Control::Layer(_) | Control::All | Control::Usual)) {
                self.switches.save(&self.root);
            }
        }
        let card = match control {
            Some(Control::Job(i)) if self.can_follow(i) => Some((i, down)),
            _ => None,
        };
        if let Some(ui) = self.ui.as_mut() {
            ui.pointed = card;
        }
        self.turn_by_hand(game, at, control);
        // the floors' keys, only while the full view is up
        for (vk, step) in [(self.map_keys.up, 1isize), (self.map_keys.down, -1)] {
            if game.key(vk) && !typing(game) {
                let shown = self.on_floor.as_ref().map_or(0, |f| f.1);
                self.browse(shown.saturating_add_signed(step).max(1));
            }
        }
        if game.key(self.map_keys.follow) && !typing(game) {
            self.follow_me();
        }
        let notches = game.wheel();
        for _ in 0..notches.unsigned_abs().min(3) {
            self.obey(Some(if notches > 0 { Command::ZoomIn } else { Command::ZoomOut }));
        }
        let zoom = self.zoom_now.map_or(self.saved.zoom, |z| z.0)[1];
        let by = self.mouse.drag(at.filter(|_| down && self.dragging));
        self.pan = dragged(self.pan, view, by, view.side / view.scale * zoom);
        (at, down)
    }

    /// The right button held over the map turns it: right is clockwise.
    fn turn_by_hand(&mut self, game: &Game, at: Option<(f32, f32)>, control: Option<Control>) {
        let over = at.filter(|(x, y)| {
            self.ui.as_ref().is_some_and(|ui| {
                let (mx, my, side) = ui.place().map();
                control.is_none() && *x >= mx && *x < mx + side && *y >= my && *y < my + side
            })
        });
        let held = game.held(RIGHT_BUTTON);
        match at.filter(|_| held && (self.turning.is_some() || over.is_some())) {
            Some((x, _)) => {
                if let Some(was) = self.turning.replace(x) {
                    self.saved.spin = (self.saved.spin + (x - was) * SPIN).rem_euclid(360.0);
                }
            }
            None => {
                if self.turning.take().is_some() {
                    mapfeed::save(&self.root, &self.saved);
                }
            }
        }
    }

    fn show(&mut self, game: &Game, show: bool) {
        if !show {
            self.give_mouse_back(game);
        }
        let Some(ui) = self.ui.as_mut().filter(|u| u.shown != show) else { return };
        if show {
            ui.open();
        }
        let Some(host) = game.resolve(ui.host) else { return };
        ui.shown = show;
        widgets::shown(game, host, if show { widgets::SELF_HIT_TEST_INVISIBLE } else { widgets::COLLAPSED });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapui::HOST;
    use crate::maplook::linear;
    use crate::game::fake::{self, Rec};
    use crate::widgets::fakeui;

    struct World {
        game: Game,
        dir: test_dir::TestDir,
        map: Minimap,
        now: Instant,
    }

    impl World {
        /// You at (1000, 2000) facing 0, with the widgets the map is made of; nothing else there yet.
        fn new() -> World {
            let (game, _ui) = fakeui::ui();
            for (path, id) in [
                ("/Script/UMG.CanvasPanel", 6),
                ("/Script/UMG.Image", 7),
                ("/Script/UMG.Border", 8),
                ("/Script/Engine.Default__KismetRenderingLibrary", 9),
                (HOST, 10),
                ("/Script/UMG.TextBlock", 13),
                ("/Script/Engine.Default__GameplayStatics", 11),
                ("/Script/NavigationSystem.Default__NavigationSystemV1", 12),
                ("/Script/UMG.Default__WidgetLayoutLibrary", 14),
                ("/Script/UMG.Button", 15),
                ("/Script/UMG.Default__WidgetBlueprintLibrary", 16),
            ] {
                fake::object(path, id);
            }
            let dir = test_dir::TestDir::new("pve-mod-minimap");
            std::fs::create_dir_all(dir.join("assets/minimap")).unwrap();
            std::fs::create_dir_all(dir.join("config")).unwrap();
            // the line about a place would sit over every step a test reads
            std::fs::write(dir.join("config/ai_tuning.txt"), "Features:LORE_ARRIVAL=0\n").unwrap();
            fake::prop(fakeui::PLAYER, "Pawn", Rec::Obj(31));
            fake::prop(fakeui::PLAYER, "ControlRotation.Yaw", Rec::Float(0.0));
            fake::script("K2_GetActorLocation", |_| Ok(Rec::Vec3(1000.0, 2000.0, 0.0)));
            fake::script("K2_GetComponentLocation", |_| Ok(Rec::Vec3(1000.0, 2000.0, 0.0)));
            fake::script_on("IsLocalPlayerController", |who, _| Ok(Rec::Bool(who == fakeui::PLAYER)));
            fake::script("ImportFileAsTexture2D", |_| Ok(Rec::Obj(70)));
            // the first widget made is the host
            fake::prop(101, "WidgetTree", Rec::Obj(80));
            fake::prop(80, "RootWidget", Rec::Obj(81));
            fake::script("AddChildToCanvas", |_| Ok(Rec::Obj(82)));
            std::fs::create_dir_all(dir.join("bridge")).unwrap();
            let map = Minimap::new(dir.to_path_buf(), dir.join("bridge"));
            World { game, dir, map, now: Instant::now() }
        }

        fn tick(&mut self, controller: usize) {
            self.map.raid(&self.game, Obj::new(controller).unwrap(), self.now);
        }

        /// Your frame, a while after the last.
        fn later(&mut self) {
            self.now += LOOK;
            self.tick(fakeui::PLAYER);
        }

        fn ship(&mut self) {
            fake::script_on("GetOwner", |_, _| Ok(Rec::Obj(60)));
            fake::prop(60, "IsAnAIShip", Rec::Bool(false));
            fake::prop(61, "StationAirLock", Rec::Bool(false));
            fake::named(1060, "FrigateInside_Starter_C");
            fake::of_class("RaidUseableAirLockComponent", &[61]);
            fake::of_class("RaidSpaceshipInside", &[60]);
        }

        /// A contract for each title, in the station where you stand.
        fn contracts(&mut self, titles: &'static [&'static str]) {
            fake::script("GetGameInstance", |_| Ok(Rec::Obj(51)));
            fake::script("list:GetAllMissionsForRaid", move |_| {
                let rows = titles.iter().map(|t| format!("row_{t}\u{1f}{t}\u{1f}Look about\u{1f}5\u{1f}3\u{1f}Intel\u{1f}None\u{1e}"));
                Ok(Rec::Str(rows.collect()))
            });
            fake::script("list:Tags", |_| Ok(Rec::Str("Intel\u{1e}".into())));
            self.station();
        }

        fn key(&mut self, command: &str) {
            std::fs::write(self.dir.join("bridge/minimap_cmd"), command).unwrap();
            self.later();
        }

        /// A plan already scanned.
        fn plan(&self, key: &str, cells: u32) {
            let dir = self.dir.join("assets/minimap");
            maplook::grid(10, 0).save(&dir.join(format!("{key}.png"))).unwrap();
            std::fs::write(dir.join(format!("{key}.txt")), format!("{cells} {cells}\n")).unwrap();
        }

        /// A station's contract actor where you stand, and a floor around you.
        fn station(&mut self) {
            fake::of_class("SIGISContractActor", &[40]);
            fake::prop(40, "@path", Rec::Str("/Game/Maps/Mini_Mine.Mini_Mine:PersistentLevel.Contract_Hold_1".into()));
            fake::script("K2_ProjectPointToNavigation", |args| {
                let Rec::Vec3(x, y, _) = args[1] else { return Ok(Rec::Bool(false)) };
                let floor = (x - 1000.0).abs() < 300.0 && (y - 2000.0).abs() < 300.0;
                Ok(Rec::Out(Box::new(Rec::Bool(floor)), Box::new(Rec::Vec3(x, y, 0.0))))
            });
        }
    }

    #[test]
    fn the_task_and_its_next_step_are_written_under_the_map() {
        let mut w = World::new();
        fake::script("GetGameInstance", |_| Ok(Rec::Obj(51)));
        fake::script("list:GetAllMissionsForRaid", |_| {
            Ok(Rec::Str("row1\u{1f}Scout\u{1f}Look about\u{1f}5\u{1f}3\u{1f}Intel\u{1f}None\u{1e}".into()))
        });
        fake::script("list:Tags", |_| Ok(Rec::Str("Intel\u{1e}".into())));
        fake::script("list:ActiveMissions", |_| Ok(Rec::Str("row1\u{1f}1\u{1e}".into())));
        w.station();
        w.later();
        w.later();
        let written: Vec<String> = fake::calls()
            .into_iter()
            .filter(|c| c.1 == "SetText")
            .filter_map(|c| match c.2.first() {
                Some(Rec::Str(s)) => Some(s.clone()),
                _ => None,
            })
            .collect();
        // the line Ahtu's maps have ready is not the task's
        let written: Vec<String> = written.into_iter().filter(|t| !t.starts_with("Map ")).collect();
        assert_eq!(written, ["Scout  1/3", "0 m", "Look at it and hold F for 2 s"]);
    }

    #[test]
    fn aboard_your_ship_the_stations_are_known_too() {
        let mut w = World::new();
        fake::script("GetGameInstance", |_| Ok(Rec::Obj(51)));
        fake::script("list:GetAllMissionsForRaid", |_| {
            Ok(Rec::Str("row1\u{1f}Scout\u{1f}Look about\u{1f}5\u{1f}3\u{1f}Intel\u{1f}None\u{1e}".into()))
        });
        fake::script("list:Tags", |_| Ok(Rec::Str("Intel\u{1e}".into())));
        w.ship();
        w.station();
        // the game has the campaign step before it has the contracts
        let mut looks = 0;
        fake::script("list:GetAllMissionsForRaid", move |_| {
            looks += 1;
            let row = "row1\u{1f}Scout\u{1f}Look about\u{1f}5\u{1f}3\u{1f}Intel\u{1f}None\u{1e}";
            Ok(Rec::Str(if looks < 2 { String::new() } else { row.into() }))
        });
        fake::prop(51, "PrologueChapter.ChapterStage", Rec::Int(0));
        fake::prop(51, "PrologueChapter.Chapter", Rec::Str("A".into()));
        fake::script("list:GetAllMissionsForChapters", |_| {
            Ok(Rec::Str("A0\u{1f}Story\u{1f}Deliver\u{1f}1\u{1f}3\u{1f}\u{1f}\u{1e}".into()))
        });
        w.later();
        w.later();
        assert!(fake::calls().iter().any(|c| c.1 == "SetText" && c.2.first() == Some(&Rec::Str("Scout  0/3".into()))));
    }

    #[test]
    fn at_the_helm_the_stations_are_on_the_map_and_the_way_is_said() {
        let mut w = World::new();
        fake::script("GetGameInstance", |_| Ok(Rec::Obj(51)));
        fake::script("list:GetAllMissionsForRaid", |_| {
            Ok(Rec::Str("row1\u{1f}Scout\u{1f}Look about\u{1f}5\u{1f}3\u{1f}Intel\u{1f}None\u{1e}".into()))
        });
        fake::script("list:Tags", |_| Ok(Rec::Str("Intel\u{1e}".into())));
        w.station();
        fake::of_class("RaidDockingComponent", &[62]);
        fake::script_on("GetOwner", |_, _| Ok(Rec::Obj(63)));
        fake::named(1063, "Node_Mini_Mine_C");
        // the pawn is a ship
        fake::named(1031, "Ship_Frigate_C");
        fake::script("K2_GetActorRotation", |_| Ok(Rec::Vec3(0.0, 0.0, 0.0)));
        w.later();
        let said = |text: &str| fake::calls().iter().any(|c| c.1 == "SetText" && c.2.first() == Some(&Rec::Str(text.into())));
        assert!(said("Fly into the docking arm at Mini Mine"));
    }

    fn said() -> Vec<String> {
        fake::calls()
            .into_iter()
            .filter(|c| c.1 == "SetText")
            .filter_map(|c| match c.2.first() {
                Some(Rec::Str(s)) => Some(s.clone()),
                _ => None,
            })
            .collect()
    }

    fn put_at(x: f32, y: f32) -> bool {
        fake::calls().iter().any(|c| c.1 == "SetPosition" && c.2.first() == Some(&Rec::Vec2(x, y)))
    }

    #[test]
    fn a_hidden_map_stays_hidden_until_n_and_that_is_remembered() {
        let mut w = World::new();
        std::fs::write(w.dir.join("config/minimap.txt"), "hidden\n").unwrap();
        w.contracts(&["Scout"]);
        w.later();
        w.later();
        assert!(said().is_empty());
        assert_eq!(std::fs::read_to_string(w.dir.join("bridge/map_bottom")).unwrap_or_default(), "");
        w.key("toggle");
        assert!(said().contains(&"Scout  0/3".to_string()));
        assert_eq!(std::fs::read_to_string(w.dir.join("config/minimap.txt")).unwrap(), "shown\nzoom 1 1\n");
        // where the small panel ends: the crew readout goes below it
        assert_eq!(std::fs::read_to_string(w.dir.join("bridge/map_bottom")).unwrap(), "438");
    }

    #[test]
    fn m_lists_the_tasks_and_b_follows_the_next() {
        let mut w = World::new();
        w.contracts(&["Scout", "Payday"]);
        w.later();
        w.later();
        w.key("next");
        assert!(said().contains(&"Payday  0/3".to_string()));
        w.key("expand");
        let written = said();
        for text in ["Payday", "Scout", "0/3", "Mini Mine. Look about", "Leave through a space gate"] {
            assert!(written.iter().any(|t| t == text), "{text}: {written:?}");
        }
    }

    #[test]
    fn a_kill_and_your_crew_are_marked() {
        let mut w = World::new();
        // a plan already scanned: marks need a map to be on
        w.plan("Mini_Mine", 100);
        w.contracts(&["Scout"]);
        fake::prop(fakeui::PLAYER, "PlayerState", Rec::Obj(9200));
        fake::object("State", 9200);
        w.later();
        w.later();
        assert!(!put_at(142.0, 142.0));
        w.map.marks.death((1000.0, 2000.0, 0.0), w.now + LOOK);
        fake::script("list:InMatchStats", |_| Ok(Rec::Str("K_Marauders\x1f1\x1e".into())));
        w.later();
        assert!(put_at(142.0, 142.0), "a kill where you stand is a cross in the middle");
        assert!(w.map.marks.crew(&w.game).is_empty());
        fake::object("/Game/Crew.Zeke", 9201);
        fake::object("/Script/RaidGame.RaidBot", 9202);
        fake::prop(9200, "TeamNumber", Rec::Int(1));
        fake::prop(9201, "Controller.TeamNumber", Rec::Int(1));
        fake::script("list:GetAllActorsOfClass", |_| Ok(Rec::Str("/Game/Crew.Zeke\x1e".into())));
        w.later();
        assert_eq!(w.map.marks.crew(&w.game), [(1000.0, 2000.0, 0.0)]);
    }

    #[test]
    fn a_key_of_the_maps_works_unless_you_are_typing() {
        let mut w = World::new();
        w.station();
        w.plan("Mini_Mine", 100);
        w.later();
        fake::press(0x4D);
        w.later();
        assert!(w.map.big, "L opens the full view");
        fake::of_class("EditableTextBox", &[9300]);
        fake::object("Box", 9300);
        fake::script("HasKeyboardFocus", |_| Ok(Rec::Bool(true)));
        fake::press(0x4D);
        w.later();
        assert!(w.map.big, "an l typed in a search box leaves the map");
    }

    #[test]
    fn reaching_a_place_says_a_line_about_it_once() {
        let mut w = World::new();
        std::fs::remove_file(w.dir.join("config/ai_tuning.txt")).unwrap();
        w.contracts(&["Scout"]);
        w.later();
        w.later();
        assert!(said().iter().any(|t| t.starts_with("Mini Mine: ") && t.contains("Look at it")), "{:?}", said());
    }

    #[test]
    fn a_map_brought_back_finds_your_ship_at_once() {
        let mut w = World::new();
        std::fs::write(w.dir.join("config/minimap.txt"), "hidden\n").unwrap();
        std::fs::write(w.dir.join("assets/minimap/ship_FrigateInside_Starter_C.txt"), "150 150\n").unwrap();
        w.ship();
        w.later();
        std::fs::write(w.dir.join("bridge/minimap_cmd"), "toggle").unwrap();
        w.now += FEED;
        w.tick(fakeui::PLAYER);
        assert!(drawn() > 0);
    }

    #[test]
    fn another_deck_of_your_ship_lies_over_the_one_you_are_on() {
        let mut w = World::new();
        let dir = w.dir.join("assets/minimap/ahtu-full/maps");
        std::fs::create_dir_all(dir.join("ground")).unwrap();
        std::fs::write(dir.join("floors.txt"), "ship_scout_1 -1000000 150 150 32451 86182\nship_scout_2 427 150 150 32451 86182\n").unwrap();
        for level in LEVELS {
            for floor in ["ship_scout_1", "ship_scout_2"] {
                maplook::grid(10, 0).save(&dir.join(format!("ground/{floor}-hull-{level}.png"))).unwrap();
            }
        }
        w.ship();
        w.later();
        w.later();
        w.key("expand");
        w.later();
        let deck = |w: &World| w.map.on_floor.as_ref().map(|f| (f.1, f.0.top, f.0.left)).unwrap();
        let own = deck(&w);
        fake::press(if own.0 == 1 { 0x21 } else { 0x22 });
        w.later();
        w.later();
        let other = deck(&w);
        assert_ne!(other.0, own.0);
        assert_eq!((other.1, other.2), (own.1, own.2));
    }

    #[test]
    fn an_airlock_in_the_space_maps_own_level_is_still_the_way_out() {
        let mut w = World::new();
        w.contracts(&["Scout"]);
        fake::of_class("RaidUseableAirLockComponent", &[61]);
        fake::prop(61, "StationAirLock", Rec::Bool(true));
        fake::script_on("GetOwner", |_, _| Ok(Rec::Obj(60)));
        fake::named(1060, "StationAirlockDockingAreaAbility_Mini_Mine");
        fake::prop(60, "@path", Rec::Str("/Game/Maps/Space_Alpha.Space_Alpha:PersistentLevel.Dock_1".into()));
        w.later();
        assert_eq!(w.map.locks, [("Mini_Mine".to_string(), (1000.0, 2000.0, 0.0))]);
    }

    #[test]
    fn plus_zooms_the_view_you_are_looking_at_and_no_other() {
        let mut w = World::new();
        w.plan("Mini_Mine", 100);
        w.contracts(&["Scout"]);
        w.later();
        w.later();
        let plan_width = |scale: f32| 100.0 * CELL * scale;
        let sized = |width: f32| fake::calls().iter().any(|c| c.1 == "SetSize" && c.2.first() == Some(&Rec::Vec2(width, width)));
        assert!(!sized(plan_width(MINI / 2.0 / RANGE * 1.25)));
        w.key("zoomin");
        assert!(sized(plan_width(MINI / 2.0 / RANGE * 1.25)));
        assert_eq!(mapfeed::saved(&w.dir).zoom, [1.25, 1.0]);
        w.key("expand");
        w.key("zoomout");
        assert_eq!(mapfeed::saved(&w.dir).zoom, [1.25, 0.8]);
    }

    #[test]
    fn a_spot_inside_your_ship_is_not_drawn_on_the_view_of_space() {
        let helm = Some((1.0, 2.0, 3.0));
        // on foot the step points indoors, at the helm it points into space
        assert_eq!(on_this_view(helm, false, false), helm);
        assert_eq!(on_this_view(helm, true, true), helm);
        assert_eq!(on_this_view(helm, true, false), None, "the full view aboard is space round your ship");
    }

    #[test]
    fn another_look_in_the_launcher_makes_the_map_again_in_it() {
        let mut w = World::new();
        w.contracts(&["Scout"]);
        w.later();
        let removed = || fake::calls().iter().filter(|c| c.1 == "RemoveFromParent").count();
        let coloured = |rgb| {
            let colour = Rec::Vec4(linear(rgb, 1.0));
            fake::calls().iter().any(|c| c.1 == "SetBrushColor" && c.2.first() == Some(&colour))
        };
        assert!(coloured(maplook::palette(Look::Hull).glass) && removed() == 0);
        // the next widget made is a new host
        for id in 102..6000 {
            fake::prop(id, "WidgetTree", Rec::Obj(80));
        }
        std::fs::write(w.dir.join("config/map_look.txt"), "scope").unwrap();
        w.later();
        assert!(coloured(maplook::palette(Look::Scope).glass));
        assert_eq!(removed(), 1);
    }

    #[test]
    fn the_scopes_round_window_keeps_what_is_pinned_inside_it() {
        let square = View::near((0.0, 0.0, 0.0), 0.0, RANGE);
        let round = View { round: true, ..square };
        // ahead and to the right, far off the map
        let far = (100_000.0, 100_000.0, 0.0);
        assert_eq!(square.pinned(far), (MINI - 12.0, 12.0));
        let (x, y) = round.pinned(far);
        assert!(((x - 150.0).hypot(y - 150.0) - (150.0 - WINDOW)).abs() < 0.1, "{x} {y}");
        assert!(square.inside((10.0, 10.0)) && !round.inside((10.0, 10.0)));
    }

    fn drawn() -> usize {
        fake::calls().iter().filter(|c| c.1 == "SetBrushFromTexture").count()
    }

    #[test]
    fn the_plan_turns_about_you_and_you_stay_in_the_middle() {
        let frame = Frame { x1: 1000.0 + RADIUS, y0: 2000.0 - RADIUS, cells: (150, 150) };
        // standing in the middle of a 150 x 150 plan
        let near = |x, y, yaw| View::near((x, y, 0.0), yaw, RANGE);
        let d = draw(&frame, &near(1000.0, 2000.0, 90.0));
        let scale = MINI / 2.0 / RANGE;
        assert_eq!(d.size, (150.0 * CELL * scale, 150.0 * CELL * scale));
        assert_eq!(d.pivot, (0.5, 0.5));
        assert_eq!(d.position, (MINI / 2.0 - d.size.0 / 2.0, MINI / 2.0 - d.size.1 / 2.0));
        assert_eq!(d.angle, -90.0, "up is where you face");
        // +X is up the picture, +Y to its right
        let ahead = draw(&frame, &near(2500.0, 2000.0, 0.0));
        assert!(ahead.pivot.1 < 0.5 && ahead.pivot.0 == 0.5);
    }

    #[test]
    fn a_quarter_turn_puts_the_top_of_the_full_view_on_its_right() {
        let frame = Frame { x1: 1000.0, y0: 0.0, cells: (100, 100) };
        let up = View::whole(&frame, 200.0);
        let north = (up.focus.0 + 2000.0, up.focus.1, 0.0);
        let (x, y) = up.turned(1).project(north);
        assert!(x > 100.0 && (y - 100.0).abs() < 0.1, "{x} {y}");
        assert_eq!(up.turned(4).angle, 0.0);
        // the arrow turns with the map, and never where up is where you face
        assert_eq!(arrow_turn(Some(up.turned(1)), 30.0), 120.0);
        assert_eq!(arrow_turn(Some(View::near((0.0, 0.0, 0.0), 30.0, RANGE)), 30.0), 0.0);
    }

    #[test]
    fn a_ship_that_is_not_there_yet_is_looked_for_again() {
        let mut w = World::new();
        std::fs::write(w.dir.join("assets/minimap/ship_FrigateInside_Starter_C.txt"), "150 150\n").unwrap();
        w.later();
        assert_eq!(drawn(), 0, "a joiner before the host's ship has arrived");

        w.ship();
        w.later();
        assert!(drawn() > 0, "found on a later look");

        // a host's game ticks a controller for each friend too: their facing must not turn your map
        fake::prop(32, "Pawn", Rec::Obj(31));
        fake::prop(32, "ControlRotation.Yaw", Rec::Float(90.0));
        let turns = || fake::calls().iter().filter(|c| c.1 == "SetRenderTransformAngle").count();
        let before = turns();
        w.tick(32);
        assert_eq!(turns(), before, "a friend's controller");
    }

    #[test]
    fn the_host_scans_a_station_it_has_no_plan_of_and_then_shows_it() {
        let mut w = World::new();
        w.station();
        fake::script("GetGameMode", |_| Ok(Rec::Obj(50)));
        for _ in 0..20 {
            w.later();
        }
        // finer than the plans shipped: four looks to their one, in a place of its own
        let dir = w.dir.join("bridge/map_scan");
        assert_eq!(std::fs::read_to_string(dir.join("Mini_Mine.txt")).unwrap(), "100 100\n");
        assert_eq!(maplook::Picture::load(&dir.join("Mini_Mine.png")).unwrap().width, 400);
        assert!(std::fs::read(dir.join("Mini_Mine.png")).unwrap().starts_with(&[0x89, b'P']));
        assert!(drawn() > 0);
    }

    #[test]
    fn a_floor_drawn_from_the_full_sheet_is_shown_at_the_size_it_fills() {
        let dir = test_dir::TestDir::new("pve-mod-sharper");
        std::fs::create_dir_all(dir.join("ahtu-full/plans/scope")).unwrap();
        assert_eq!(sharp(&dir, "ahtu/a.png", Look::Scope, 900.0), None);
        std::fs::write(dir.join("ahtu-full/plans/scope/a-1024.png"), "x").unwrap();
        let at = |shown: f32| sharp(&dir, "ahtu/a.png", Look::Scope, shown).unwrap();
        assert_eq!(at(900.0), (dir.join("ahtu-full/plans/scope/a-1024.png"), 1024));
        assert_eq!(at(1100.0).1, 2048);
        assert_eq!(at(9000.0).1, 4096);
        assert_eq!(sharp(&dir, "ship.png", Look::Scope, 900.0), None);
    }

    #[test]
    fn a_player_who_chose_the_games_scans_is_shown_no_drawing() {
        let dir = test_dir::TestDir::new("pve-mod-source");
        std::fs::create_dir_all(dir.join("config")).unwrap();
        std::fs::create_dir_all(dir.join("assets/minimap/ahtu")).unwrap();
        std::fs::write(dir.join("assets/minimap/ahtu/A.ahtu"), "A_1.png 0 Level\n").unwrap();
        assert_eq!(mapfeed::source(&dir), Source::Maps);
        std::fs::write(dir.join("config/map_source.txt"), "scan\n").unwrap();
        assert_eq!(mapfeed::source(&dir), Source::Scan);
    }

    fn cursor_sets() -> Vec<bool> {
        let sets = fake::sets().into_iter().filter(|s| s.1 == "bShowMouseCursor");
        sets.map(|s| s.2 == Rec::Bool(true)).collect()
    }

    fn called(function: &str) -> usize {
        fake::calls().iter().filter(|c| c.1 == function).count()
    }

    #[test]
    fn the_full_view_has_a_mouse_and_gives_it_back() {
        let mut w = World::new();
        w.station();
        w.plan("Mini_Mine", 100);
        w.later();
        assert!(cursor_sets().is_empty(), "the small map leaves the mouse alone");
        w.key("expand");
        w.later();
        assert_eq!(cursor_sets(), [true]);
        assert_eq!(called("SetInputMode_GameAndUIEx"), 1);
        w.key("expand");
        assert_eq!(cursor_sets(), [true, false]);
        assert_eq!(called("SetInputMode_GameOnly"), 1);
        let look: Vec<_> = fake::calls().into_iter().filter(|c| c.1 == "SetIgnoreLookInput").map(|c| c.2).collect();
        assert_eq!(look, [vec![Rec::Bool(true)], vec![Rec::Bool(false)]]);
    }

    #[test]
    fn a_menu_of_the_games_keeps_the_mouse_it_has() {
        let mut w = World::new();
        w.station();
        w.plan("Mini_Mine", 100);
        fake::prop(fakeui::PLAYER, "bShowMouseCursor", Rec::Bool(true));
        w.later();
        w.key("expand");
        w.key("expand");
        assert!(cursor_sets().is_empty());
        assert_eq!(called("SetInputMode_GameOnly"), 0);
    }

    #[test]
    fn a_drag_carries_the_map_with_the_mouse_however_it_lies() {
        let frame = Frame { x1: 1000.0, y0: 0.0, cells: (100, 100) };
        for quarters in 0..4 {
            let view = View::whole(&frame, 200.0).turned(quarters);
            let at = (view.focus.0, view.focus.1, 0.0);
            let pan = dragged((0.0, 0.0), &view, (30.0, -10.0), 1e9);
            let (x, y) = view.panned(pan).project(at);
            assert!((x - 130.0).abs() < 0.01 && (y - 90.0).abs() < 0.01, "{quarters}: {x} {y}");
        }
        // never so far that the map is lost
        let view = View::whole(&frame, 200.0);
        let pan = dragged((0.0, 0.0), &view, (9000.0, 9000.0), view.side / view.scale);
        let (x, y) = view.panned(pan).project((view.focus.0, view.focus.1, 0.0));
        assert!((x - 300.0).abs() < 0.01 && (y - 300.0).abs() < 0.01, "{x} {y}");
    }

    #[test]
    fn holding_the_button_down_drags_the_full_view() {
        let mut w = World::new();
        w.station();
        w.plan("Mini_Mine", 100);
        w.later();
        w.key("expand");
        w.later();
        fake::script("IsPressed", |_| Ok(Rec::Bool(true)));
        fake::script("GetMousePositionOnViewport", |_| Ok(Rec::Vec2(10.0, 10.0)));
        w.later();
        fake::script("GetMousePositionOnViewport", |_| Ok(Rec::Vec2(50.0, 10.0)));
        w.later();
        assert!(w.map.pan.1 < 0.0 && w.map.pan.0 == 0.0, "{:?}", w.map.pan);
        w.key("expand");
        assert_eq!(w.map.pan, (0.0, 0.0));
    }

    #[test]
    fn the_hud_lets_the_pointer_through_while_the_map_has_the_mouse() {
        let mut w = World::new();
        w.station();
        w.plan("Mini_Mine", 100);
        const HUD: usize = 9100;
        const BORDER: usize = 9101;
        fake::of_class("HUD_Main_Widget_C", &[HUD]);
        fake::object("HUD", HUD);
        fake::object("Border", BORDER);
        fake::prop(HUD, "Border_PlayerHud", Rec::Obj(BORDER));
        fake::script("GetVisibility", |_| Ok(Rec::Int(0)));
        let set = || -> Vec<_> { fake::calls().into_iter().filter(|c| c.0 == BORDER && c.1 == "SetVisibility").map(|c| c.2[0].clone()).collect() };
        w.later();
        w.key("expand");
        w.later();
        assert_eq!(set(), [Rec::Int(4)]);
        w.key("expand");
        assert_eq!(set(), [Rec::Int(4), Rec::Int(0)]);
    }

    #[test]
    fn a_click_on_a_job_card_follows_that_job() {
        let mut w = World::new();
        w.station();
        w.plan("Mini_Mine", 100);
        w.contracts(&["Furnace Operators"]);
        w.later();
        w.key("expand");
        w.later();
        // the last card is the way out, which can always be followed
        let cards = w.map.list().len();
        w.map.follow_card(cards - 1);
        assert_eq!(w.map.followed.as_deref(), Some("exit"));
        w.map.follow_card(cards + 3);
        assert_eq!(w.map.followed.as_deref(), Some("exit"));
    }

    #[test]
    fn the_wheel_zooms_and_the_right_button_turns_the_full_view() {
        let mut w = World::new();
        w.station();
        w.plan("Mini_Mine", 100);
        w.later();
        w.key("expand");
        w.later();
        fake::roll(2);
        w.later();
        assert!((w.map.saved.zoom[1] - 1.5625).abs() < 1e-3, "{:?}", w.map.saved);
        fake::roll(-1);
        w.later();
        assert!((w.map.saved.zoom[1] - 1.25).abs() < 1e-3, "{:?}", w.map.saved);
        let (x, y, side) = w.map.ui.as_ref().unwrap().place().map();
        fake::hold(0x02, true);
        let at = move |dx: f32| fake::script("GetMousePositionOnViewport", move |_| Ok(Rec::Vec2(x + side / 2.0 + dx, y + side / 2.0)));
        at(0.0);
        w.later();
        at(100.0);
        w.later();
        fake::hold(0x02, false);
        w.later();
        assert!((w.map.saved.spin - 35.0).abs() < 1e-3, "{:?}", w.map.saved);
        assert!((mapfeed::saved(&w.dir).spin - 35.0).abs() < 1e-3, "and it is remembered");
    }

    #[test]
    fn the_tasks_are_written_down_for_the_launcher() {
        let mut w = World::new();
        w.contracts(&["Furnace Operators"]);
        w.later();
        w.later();
        let noted = std::fs::read_to_string(w.dir.join("config/last_tasks.txt")).unwrap();
        let first: Vec<&str> = noted.lines().next().unwrap().split('\t').collect();
        assert_eq!((first[0], first[1], first.len()), ("Furnace Operators", "0/3", 4), "{noted}");
        assert_eq!(noted.lines().count(), 1, "{noted}");
    }

    #[test]
    fn the_new_maps_show_the_floor_you_are_on_with_its_things_and_key() {
        let mut w = World::new();
        w.contracts(&["Scout"]);
        let dir = w.dir.join("assets/minimap/ahtu-full/maps");
        std::fs::create_dir_all(dir.join("ground")).unwrap();
        std::fs::create_dir_all(dir.join("items")).unwrap();
        std::fs::write(dir.join("floors.txt"), "Mini_Mine_1 -1000000 100 100 6000 -3000\nMini_Mine_2 900 100 100 6000 -3000\n").unwrap();
        for level in LEVELS {
            for floor in ["Mini_Mine_1", "Mini_Mine_2"] {
                maplook::grid(10, 0).save(&dir.join(format!("ground/{floor}-hull-{level}.png"))).unwrap();
            }
        }
        // 50 m in from the top left is where you stand
        let lines = "room 50 45 1 rooms ahtu sure Kitchen\nammo 50 50 2 containers ahtu sure\n";
        std::fs::write(dir.join("items/Mini_Mine_1.items"), lines).unwrap();
        w.later();
        w.later();
        w.key("expand");
        w.later();
        let written = said();
        for text in ["Mini Mine", "Level 1 of 2", "Grid squares 20 m", "Key and layers", "Kitchen", "Heading 000", "Zoom 1.0"] {
            assert!(written.iter().any(|t| t == text), "{text}: {written:?}");
        }
        assert!(!written.iter().any(|t| t == "Ammo Case"), "it comes with a closer look");
        // a click on the switch of the rooms turns them off, for the launcher too
        let ui = w.map.ui.as_ref().unwrap();
        let at = (0..1920).step_by(8).flat_map(|x| (0..1080).step_by(8).map(move |y| (x as f32, y as f32)))
            .find(|at| ui.full.hit(*at) == Some(Control::Layer(0)))
            .unwrap();
        static POINTER: std::sync::Mutex<(f32, f32)> = std::sync::Mutex::new((0.0, 0.0));
        *POINTER.lock().unwrap() = at;
        fake::script("IsPressed", |_| Ok(Rec::Bool(true)));
        fake::script("GetMousePositionOnViewport", |_| {
            let at = *POINTER.lock().unwrap();
            Ok(Rec::Vec2(at.0, at.1))
        });
        w.later();
        assert!(!Switches::load(&w.dir).on("rooms"));
        w.later();
        assert!(!Switches::load(&w.dir).on("rooms"), "held down, it flips once");
        // Page Up shows the floor above, which says it is not yours, and Home brings yours back
        fake::script("IsPressed", |_| Ok(Rec::Bool(false)));
        fake::press(0x21);
        w.later();
        w.later();
        let written = said();
        assert!(written.iter().any(|t| t == "Level 2 shown. You are on level 1"), "{written:?}");
        assert_eq!(w.map.on_floor.as_ref().map(|f| f.1), Some(2));
        // Home is the menu's key, so "follow me" is P, which every keyboard has
        fake::press(0x24);
        w.later();
        w.later();
        assert_eq!(w.map.on_floor.as_ref().map(|f| f.1), Some(2));
        fake::press(0x50);
        w.later();
        w.later();
        assert_eq!((w.map.browsing, w.map.on_floor.as_ref().map(|f| f.1)), (None, Some(1)));
        // and it is the player's to choose: the file the menu writes
        std::fs::write(w.dir.join("config/map_keys.txt"), "follow 36\nup 85\n").unwrap();
        for _ in 0..20 {
            w.later();
        }
        fake::press(85);
        w.later();
        w.later();
        assert_eq!(w.map.on_floor.as_ref().map(|f| f.1), Some(2));
        fake::press(0x24);
        w.later();
        w.later();
        assert_eq!(w.map.on_floor.as_ref().map(|f| f.1), Some(1));
        let written = said();
        assert!(written.iter().any(|t| t == "Right-drag, O  turn   U PgDn  level   Home  follow me"), "{written:?}");
    }

    #[test]
    fn a_joiner_has_no_navmesh_to_scan() {
        let mut w = World::new();
        w.station();
        for _ in 0..5 {
            w.later();
        }
        assert!(fake::calls().iter().all(|c| c.1 != "K2_ProjectPointToNavigation"));
        assert!(!w.dir.join("bridge/map_scan/Mini_Mine.txt").exists());
    }
}
