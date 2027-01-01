//! Your crew's health: a name and bar over each crewmate, and under the small map a heart monitor for each
//! (docs/superpowers/specs/mockups/crew-monitor/SPEC.md), or only name and trace in the minimal look
//! (levels-minimal/SPEC.md, section 4). Who your crew is comes from crew.lua (bridge/crew_roster); their health is
//! read from their bodies.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::game::{Game, Handle, Obj, Value};
use crate::mapfeed;
use crate::maplook::Look;
use crate::mapui::{breathe, ignite, Maker, Part, Words};
use crate::mapmarks::location;
use crate::widgets;

pub const CREW: usize = 4;
/// The roster and the settings are read this often, and health this often.
const READ: Duration = Duration::from_millis(250);
/// The traces are moved this often: sixty times a second, however many frames there are.
const MOVE: Duration = Duration::from_millis(15);
/// A nametag is this far above a crewmate's middle, and not drawn beyond this.
const TAG_HEIGHT: f32 = 115.0;
const TAG_FAR: f32 = 6000.0;
/// What the trace runs at, units a second, and what every strip repeats after.
const RUN: f32 = 64.0;
const REPEAT: f32 = 192.0;
/// Where the trace is being drawn, from the window's left.
const DRAWN: f32 = 134.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Ok,
    Hurt,
    Crit,
    Flat,
}

impl State {
    pub fn of(percent: i64) -> State {
        match percent {
            60.. => State::Ok,
            25.. => State::Hurt,
            1.. => State::Crit,
            _ => State::Flat,
        }
    }
}

/// One beat of each trace: how far along, how far up from the line. The art has the same numbers (helpers.js).
fn wave(state: State) -> &'static [(f32, f32)] {
    match state {
        State::Ok => &[(0.0, 0.0), (6.0, 0.0), (9.0, 3.0), (12.0, 0.0), (15.0, 0.0), (16.5, -3.0), (19.0, 17.0), (21.5, -7.0), (23.0, 0.0), (28.0, 0.0), (33.0, 5.0), (36.0, 4.5), (40.0, 0.0), (64.0, 0.0)],
        State::Hurt => &[(0.0, 0.0), (5.0, 0.0), (8.0, 2.0), (10.0, 0.0), (12.0, 0.0), (13.0, -2.0), (15.5, 11.0), (18.0, -5.0), (19.5, 0.0), (23.0, 0.0), (27.0, 3.0), (31.0, 0.0), (48.0, 0.0)],
        State::Crit => &[(0.0, 0.0), (3.0, 0.0), (5.0, 7.0), (7.5, -5.0), (9.0, 1.0), (14.0, -1.0), (22.0, 0.0), (25.0, 0.0), (27.0, 9.0), (30.0, -7.0), (32.0, 0.0), (36.0, 2.0), (40.0, -1.0), (48.0, 0.0)],
        State::Flat => &[(0.0, 0.0), (64.0, 0.0)],
    }
}

/// How far above the line the trace is at `x`.
pub fn up(state: State, x: f32) -> f32 {
    let points = wave(state);
    let x = x.rem_euclid(points[points.len() - 1].0);
    points.windows(2).find(|w| x <= w[1].0).map_or(0.0, |w| w[0].1 + (w[1].1 - w[0].1) * (x - w[0].0) / (w[1].0 - w[0].0).max(0.001))
}

#[derive(Debug, PartialEq, Clone)]
pub struct Mate {
    pub name: String,
    pub level: i64,
    pub max: f32,
    /// For one with no body just now.
    pub hp: f32,
    /// Its body's path, empty with none.
    pub body: String,
}

/// `name level maxHp hp body`, a line a crewmate, tabbed.
pub fn roster(text: &str) -> Vec<Mate> {
    text.lines()
        .filter_map(|line| {
            let mut f = line.split('\t');
            Some(Mate {
                name: f.next()?.to_string(),
                level: f.next()?.parse().ok()?,
                max: f.next()?.parse().ok()?,
                hp: f.next()?.parse().ok()?,
                body: f.next().unwrap_or_default().to_string(),
            })
        })
        .take(CREW)
        .collect()
}

pub fn percent(hp: f32, max: f32) -> i64 {
    (100.0 * (hp / max.max(1.0)).clamp(0.0, 1.0)).round() as i64
}

/// What the small map says about its place on screen.
#[derive(Clone, Copy)]
pub struct Under {
    /// Where the map's panel ends; the tiles start below it.
    pub bottom: f32,
    /// The full view is up.
    pub big: bool,
}

struct Tag {
    name: Words,
    back: Part,
    fill: Part,
}

struct Tile {
    plate: Part,
    lit: Part,
    old: (Part, Part),
    new: (Part, Part),
    beam: Part,
    glass: Part,
    name: Words,
    numbers: [Words; 3],
    state: State,
    was: State,
    since: f32,
    born: Option<f32>,
}

struct Row {
    name: Words,
    cut: Part,
    trace: Part,
    state: Option<State>,
}

struct Ui {
    look: Look,
    minimal: bool,
    host: Handle,
    /// Scaled and moved as the player set it, with the tiles or rows inside.
    stack: Part,
    tags: Vec<Tag>,
    tiles: Vec<Tile>,
    rows: Vec<Row>,
    strips: Vec<Handle>,
    born: Instant,
    shown: bool,
}

#[derive(Default)]
pub struct CrewHud {
    ui: Option<Ui>,
    mates: Vec<Mate>,
    bodies: Vec<Option<Handle>>,
    health: Vec<i64>,
    read: Option<Instant>,
    moved: Option<Instant>,
    off: bool,
    minimal: bool,
    size: f32,
    solid: f32,
    failed: Option<Instant>,
}

fn art_file(root: &Path, look: Look, piece: &str) -> PathBuf {
    root.join("assets/maplook").join(look.name()).join(format!("{piece}.png"))
}

impl Ui {
    fn build(game: &Game, mine: Obj<'_>, root: &Path, bridge: &Path, look: Look, minimal: bool) -> Option<Ui> {
        let (host, make, canvas) = Maker::host(game, mine, root, bridge, look)?;
        let nowhere = (0.0, 0.0, 0.0, 0.0);
        let hidden = |part: Part| {
            part.show(game, false);
            part
        };
        let tags = (0..CREW)
            .map(|_| {
                let mut name = make.words(canvas, 13, "SemiBold", 0, nowhere)?;
                name.plain(game, linear_of((0.55, 1.0, 0.6)), (0.5, 1.0));
                let back = hidden(make.plate(canvas, 0, nowhere)?);
                back.paint(game, [0.0, 0.0, 0.0, 0.6]);
                let fill = hidden(make.plate(canvas, 0, nowhere)?);
                name.say(game, "");
                Some(Tag { name, back, fill })
            })
            .collect::<Option<_>>()?;
        let (stack, inner) = make.clip(canvas, nowhere, false)?;
        let (mut tiles, mut rows, mut strips) = (Vec::new(), Vec::new(), Vec::new());
        // the strips' pictures, held so a change of state needs no file read
        for state in ["ok", "hurt", "crit", "flat"] {
            let name = if minimal { format!("pulse_{state}") } else { format!("beat_{state}") };
            let texture = crate::mapui::import(game, mine, &art_file(root, look, &name))?;
            let holder = make.blank(inner)?;
            holder.picture(game, texture);
            strips.push(game.keep(texture)?);
        }
        if minimal {
            for i in 0..CREW {
                let y = 32.0 * i as f32;
                let name = make.words(inner, 14, "SemiBold", 0xece3d3, (2.0, y + 7.0, 92.0, 24.0))?;
                name.outline(game, 0x0f0b0a);
                let (cut, within) = make.clip(inner, (98.0, y, 142.0, 30.0), true)?;
                let trace = make.blank(within)?;
                trace.show(game, true);
                rows.push(Row { name, cut, trace, state: None });
            }
        } else {
            let (name_colour, texts) = match look {
                Look::Hull => (0xece3d3, [0x9be8ae, 0xffd24a, 0xff5a45]),
                Look::Chart => (0x221c14, [0x1f5a2b, 0x7a4600, 0xa3271c]),
                Look::Scope => (0xf0e2b6, [0x8fe0b0, 0xffd66b, 0xff7a62]),
            };
            for i in 0..CREW {
                let (x, y) = ((i % 2) as f32 * 162.0, (i / 2) as f32 * 82.0);
                let plate = make.art(inner, "vital", (x - 8.0, y - 8.0, 170.0, 90.0))?;
                let lit = make.art(inner, "vital_lit", (x + 6.0, y + 6.0, 142.0, 42.0))?;
                let strip = |width: f32| {
                    let (cut, within) = make.clip(inner, (x + 6.0, y + 6.0, width, 42.0), true)?;
                    let image = make.blank(within)?;
                    Some((cut, image))
                };
                let old = strip(DRAWN)?;
                let new = strip(0.0)?;
                let beam = make.art(inner, "beam", (x + 6.0 + DRAWN - 7.0, y + 19.0, 14.0, 14.0))?;
                let glass = make.art(inner, "vital_glass", (x + 6.0, y + 6.0, 142.0, 42.0))?;
                let name = make.words(inner, 12, "SemiBold", name_colour, (x + 10.0, y + 50.0, 88.0, 20.0))?;
                let number = |rgb: u32| {
                    let words = make.words(inner, 12, "Bold", rgb, (x + 98.0, y + 50.0, 46.0, 20.0))?;
                    words.justify(game, 2);
                    Some(words)
                };
                let numbers = [number(texts[0])?, number(texts[1])?, number(texts[2])?];
                tiles.push(Tile { plate, lit, old, new, beam, glass, name, numbers, state: State::Ok, was: State::Ok, since: 0.0, born: None });
            }
            for tile in &tiles {
                for part in [&tile.plate, &tile.lit, &tile.beam, &tile.glass, &tile.old.0, &tile.new.0] {
                    part.show(game, false);
                }
            }
        }
        for row in &rows {
            row.cut.show(game, false);
        }
        let host_handle = game.keep(host)?;
        let _ = game.call(host, "AddToViewport", &[Value::Int(-2)]);
        Some(Ui { look, minimal, host: host_handle, stack, tags, tiles, rows, strips, born: Instant::now(), shown: true })
    }

    fn texture<'e>(&self, game: &'e Game, state: State) -> Option<Obj<'e>> {
        game.resolve(*self.strips.get(state as usize)?)
    }

    fn close(&mut self, game: &Game) {
        if let Some(host) = game.resolve(self.host) {
            let _ = game.call(host, "RemoveFromParent", &[]);
        }
    }

    fn tags(&mut self, game: &Game, mine: Obj<'_>, mates: &[Mate], bodies: &[Option<Handle>], health: &[i64]) {
        let eye = widgets::object(game, mine, "PlayerCameraManager").and_then(|c| match game.call(c, "GetCameraLocation", &[]) {
            Ok(Value::Vec3(x, y, z)) => Some((x, y, z)),
            _ => None,
        });
        let layout = game.find("/Script/UMG.Default__WidgetLayoutLibrary");
        for (i, tag) in self.tags.iter_mut().enumerate() {
            let seen = (|| {
                let mate = mates.get(i)?;
                let body = game.resolve((*bodies.get(i)?)?)?;
                let hp = *health.get(i)?;
                if hp <= 0 {
                    return None;
                }
                let (x, y, z) = location(game, body)?;
                let (ex, ey, ez) = eye?;
                let far = ((x - ex).powi(2) + (y - ey).powi(2) + (z + TAG_HEIGHT - ez).powi(2)).sqrt();
                if far >= TAG_FAR {
                    return None;
                }
                let args = [Value::Obj(mine), Value::Vec3(x, y, z + TAG_HEIGHT), Value::None, Value::Bool(false)];
                match game.call_out(layout?, "ProjectWorldLocationToWidgetPosition", &args, 2) {
                    Ok((Value::Bool(true), Value::Vec2(sx, sy))) => Some((mate, hp as f32 / 100.0, far, sx, sy)),
                    _ => None,
                }
            })();
            tag.back.show(game, seen.is_some());
            tag.fill.show(game, seen.is_some());
            let Some((mate, share, far, x, y)) = seen else {
                tag.name.say(game, "");
                continue;
            };
            tag.name.say(game, &format!("{}  Lv {}", mate.name, mate.level));
            tag.name.fade(game, if far < 1500.0 { 1.0 } else { (1.0 - (far - 1500.0) / 9000.0).max(0.45) });
            tag.name.at(game, (x, y - 6.0));
            tag.back.place(game, (x - 30.0, y - 4.0, 60.0, 4.0));
            tag.fill.place(game, (x - 30.0, y - 4.0, 60.0 * share, 4.0));
            let colour = match () {
                _ if share > 0.5 => (0.55, 1.0, 0.6),
                _ if share > 0.25 => (1.0, 0.75, 0.2),
                _ => (1.0, 0.3, 0.25),
            };
            tag.fill.paint(game, [colour.0, colour.1, colour.2, 1.0]);
        }
    }

    fn tile(&mut self, game: &Game, i: usize, mate: Option<&Mate>, health: i64, t: f32) {
        let Some(mate) = mate else {
            let tile = &mut self.tiles[i];
            if tile.born.take().is_some() {
                for part in [&tile.plate, &tile.lit, &tile.beam, &tile.glass, &tile.old.0, &tile.new.0] {
                    part.show(game, false);
                }
                tile.name.say(game, "");
                for n in &mut tile.numbers {
                    n.say(game, "");
                }
            }
            return;
        };
        let state = State::of(health);
        let (first, changed) = (self.tiles[i].born.is_none(), self.tiles[i].state != state);
        if first || changed {
            let was = if first { None } else { Some(self.tiles[i].state) };
            let (new, old) = (self.texture(game, state), was.and_then(|w| self.texture(game, w)));
            let tile = &mut self.tiles[i];
            if first {
                tile.born = Some(t + i as f32 * 0.12);
                for part in [&tile.plate, &tile.lit, &tile.beam, &tile.glass, &tile.new.0] {
                    part.show(game, true);
                }
            }
            tile.old.0.show(game, old.is_some());
            if let Some(old) = old {
                tile.old.1.picture(game, old);
                tile.old.1.show(game, true);
            }
            if let Some(new) = new {
                tile.new.1.picture(game, new);
                tile.new.1.show(game, true);
            }
            (tile.was, tile.state, tile.since) = (was.unwrap_or(state), state, t);
        }
        let tile = &mut self.tiles[i];
        let (x, y) = ((i % 2) as f32 * 162.0, (i / 2) as f32 * 82.0);
        let off = ((t + i as f32 * 0.37) * RUN).rem_euclid(REPEAT);
        let new = (RUN * (t - tile.since)).min(DRAWN).max(0.0);
        tile.new.0.place(game, (x + 6.0 + DRAWN - new, y + 6.0, new, 42.0));
        tile.new.1.place(game, (-(off + DRAWN - new), 0.0, 334.0, 42.0));
        tile.old.0.place(game, (x + 6.0, y + 6.0, DRAWN - new, 42.0));
        tile.old.1.place(game, (-off, 0.0, 334.0, 42.0));
        tile.beam.place(game, (x + 6.0 + DRAWN - 7.0, y + 6.0 + 26.0 - up(state, off + DRAWN) - 7.0, 14.0, 14.0));
        // switched on, and dimmed some seconds after the line goes flat
        let lit = ignite(t - tile.born.unwrap_or(t));
        let dim = if state == State::Flat { 1.0 - 0.45 * (t - tile.since - 4.0).clamp(0.0, 1.0) } else { 1.0 };
        for part in [&tile.lit, &tile.old.0, &tile.new.0, &tile.beam] {
            part.fade(game, lit * dim);
        }
        tile.name.say(game, &mate.name);
        let said = if state == State::Flat { "DOWN".to_string() } else { format!("{health}%") };
        let showing = (state as usize).min(2);
        for (k, number) in tile.numbers.iter_mut().enumerate() {
            number.say(game, if k == showing { &said } else { "" });
        }
        tile.numbers[showing].fade(game, if state == State::Crit { 0.4 + 0.6 * breathe(t * 2.0) } else { 1.0 });
    }

    fn row(&mut self, game: &Game, i: usize, mate: Option<&Mate>, health: i64, t: f32) {
        let state = mate.map(|_| State::of(health));
        if self.rows[i].state != state {
            let texture = state.and_then(|s| self.texture(game, s));
            let row = &mut self.rows[i];
            row.state = state;
            row.cut.show(game, state.is_some());
            if let Some(texture) = texture {
                row.trace.picture(game, texture);
                row.trace.show(game, true);
            }
        }
        let row = &mut self.rows[i];
        row.name.say(game, mate.map_or("", |m| &m.name));
        let Some(state) = state else { return };
        row.name.fade(game, if state == State::Crit { 0.4 + 0.6 * breathe(t * 2.0) } else { 1.0 });
        let off = if state == State::Flat { 0.0 } else { ((t + i as f32 * 0.37) * RUN).rem_euclid(REPEAT) };
        row.trace.place(game, (-off, 0.0, 334.0, 30.0));
    }

    /// Where the stack goes and how big; None hides it.
    fn lay(&mut self, game: &Game, at: Option<f32>, size: f32, solid: f32) {
        if self.shown != at.is_some() {
            self.shown = at.is_some();
            self.stack.show(game, self.shown);
        }
        if let Some(top) = at {
            self.stack.place(game, (if self.minimal { 16.0 } else { 8.0 }, top, 340.0, 200.0));
            self.stack.grow(game, size);
            self.stack.fade(game, solid);
        }
    }
}

fn linear_of((r, g, b): (f32, f32, f32)) -> [f32; 4] {
    [r, g, b, 1.0]
}

impl CrewHud {
    pub fn minimal(&self) -> bool {
        self.minimal
    }

    /// Leaves nothing on screen: a new raid, or no crew.
    pub fn forget(&mut self, game: &Game) {
        if let Some(mut ui) = self.ui.take() {
            ui.close(game);
        }
        self.mates.clear();
        self.bodies.clear();
        self.health.clear();
        self.read = None;
    }

    fn read(&mut self, game: &Game, root: &Path, bridge: &Path) {
        let settings = std::fs::read_to_string(root.join("config/ai_tuning.txt")).unwrap_or_default();
        self.off = settings.lines().any(|l| l.trim() == "Features:CREW_HUD=0");
        self.minimal = mapfeed::flag(root, "crew_minimal.txt");
        self.size = mapfeed::percent(root, "crew_size.txt", mapfeed::MAP_SIZE);
        self.solid = mapfeed::percent(root, "crew_solid.txt", mapfeed::MAP_SOLID);
        let mates = roster(&std::fs::read_to_string(bridge.join("crew_roster")).unwrap_or_default());
        self.bodies.resize(mates.len(), None);
        for (i, mate) in mates.iter().enumerate() {
            let same = self.mates.get(i).is_some_and(|m| m.body == mate.body);
            if !same || self.bodies[i].and_then(|b| game.resolve(b)).is_none() {
                self.bodies[i] = (!mate.body.is_empty()).then(|| game.find(&mate.body)).flatten().and_then(|b| game.keep(b));
            }
        }
        self.mates = mates;
        self.health = self
            .mates
            .iter()
            .zip(&self.bodies)
            .map(|(mate, body)| {
                let hp = body.and_then(|b| game.resolve(b)).and_then(|b| match game.get(b, "Health") {
                    Ok(Value::Float(h)) => Some(h as f32),
                    _ => None,
                });
                percent(if mate.hp <= 0.0 { 0.0 } else { hp.unwrap_or(mate.hp) }, mate.max)
            })
            .collect();
    }

    /// Each frame of a raid. Gives back where the last tile or row ends, when any shows.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(&mut self, game: &Game, mine: Obj<'_>, root: &Path, bridge: &Path, look: Look, under: Under, now: Instant) -> Option<f32> {
        if !self.read.is_some_and(|at| now < at + READ) {
            self.read = Some(now);
            self.read(game, root, bridge);
        }
        if self.ui.as_ref().is_some_and(|u| u.look != look || u.minimal != self.minimal || game.resolve(u.host).is_none()) {
            if let Some(mut ui) = self.ui.take() {
                ui.close(game);
            }
        }
        if self.mates.is_empty() {
            if let Some(mut ui) = self.ui.take() {
                ui.close(game);
            }
            return None;
        }
        if self.ui.is_none() {
            if self.failed.is_some_and(|at| now < at + Duration::from_secs(5)) {
                return None;
            }
            self.ui = Ui::build(game, mine, root, bridge, look, self.minimal);
            if self.ui.is_none() {
                self.failed = Some(now);
                game.log("pve-map: crew: can't draw the health meters");
            }
        }
        let ui = self.ui.as_mut()?;
        ui.tags(game, mine, &self.mates, &self.bodies, &self.health);
        let top = under.bottom + if ui.minimal { 8.0 } else { 10.0 };
        let shown = !self.off && !under.big;
        ui.lay(game, shown.then_some(top), self.size, self.solid);
        if !shown {
            return None;
        }
        let t = now.saturating_duration_since(ui.born).as_secs_f32();
        let due = !self.moved.is_some_and(|at| now < at + MOVE);
        if due {
            self.moved = Some(now);
        }
        for i in (0..CREW).filter(|_| due) {
            let (mate, health) = (self.mates.get(i), self.health.get(i).copied().unwrap_or(0));
            if ui.minimal {
                ui.row(game, i, mate, health, t);
            } else {
                ui.tile(game, i, mate, health, t);
            }
        }
        let n = self.mates.len() as f32;
        let tall = if ui.minimal { 32.0 * n - 2.0 } else { 82.0 * (n / 2.0).ceil() - 8.0 };
        Some(top + tall * self.size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_roster_and_the_states_of_health() {
        let mates = roster("Zeke\t4\t120\t60\t/Game/A.B:C\nFinch\t1\t100\t0\t\n");
        assert_eq!((mates.len(), mates[0].body.as_str(), mates[1].body.as_str()), (2, "/Game/A.B:C", ""));
        assert_eq!(percent(60.0, 120.0), 50);
        assert_eq!([100, 60, 59, 25, 24, 1, 0].map(State::of), [State::Ok, State::Ok, State::Hurt, State::Hurt, State::Crit, State::Crit, State::Flat]);
    }

    #[test]
    fn every_beat_fits_the_strips_repeat() {
        for state in [State::Ok, State::Hurt, State::Crit, State::Flat] {
            let long = wave(state).last().unwrap().0;
            assert_eq!((REPEAT / long).fract(), 0.0, "{state:?}");
            assert_eq!(up(state, 0.0), up(state, REPEAT));
        }
        assert_eq!(up(State::Ok, 19.0), 17.0);
    }
}
