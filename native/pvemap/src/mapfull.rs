//! What the new maps put on screen (FORMAT.txt and mock.html in ahtu-full/opus-deliver/proper): the things lying on
//! a floor, on both sizes of the map, and round the full view its lettered frame, compass, scale, buttons, title and
//! the key with its layer switches.
use std::collections::HashMap;
use std::path::PathBuf;

use crate::game::{Game, Handle, Value};
use crate::mapdata::{self, Item, Room, Switches, LAYERS};
use crate::maplook::{linear, palette, Look};
use crate::mapui::{Maker, Part, Words};
use crate::widgets;

/// The letters and numbers' border round the full view's map.
pub const BORDER: f32 = 24.0;
/// The column beside it, and a row of the key.
const COLUMN: f32 = 424.0;
const ROW: f32 = 27.0;
const LINE: f32 = 24.0;
/// The layer rows of one column of the key.
const ROWS: usize = 8;
/// Grid squares, metres.
const SQUARE: f32 = 20.0;
/// An item answers the pointer this near.
const POINTED: f32 = 15.0;

const ICONS: usize = 150;
const NAMES: usize = 90;
const GUESSES: usize = 30;
const GRID_LINES: usize = 40;
const LETTERS: usize = 72;
const DASHES: usize = 90;
const KINDS: usize = 24;

impl Levels {
    fn hide(&mut self, game: &Game, textures: &mut Textures, holder: &Holder) {
        for part in self.edges.iter().chain([&self.lift]) {
            part.show(game, false);
        }
        for label in std::iter::once(&mut self.head).chain(&mut self.numbers).chain(&mut self.lit) {
            label.put(game, "", (0.0, 0.0));
        }
        let sprites = [&mut self.me, &mut self.follow, &mut self.lamp, &mut self.stray, &mut self.arrow];
        for sprite in self.keys.iter_mut().chain(sprites) {
            sprite.put(game, textures, holder, "", None);
        }
        for words in [&mut self.word, &mut self.said, &mut self.how] {
            words.say(game, "");
        }
    }
}

/// What a click on the full view asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Control {
    /// A floor's key, counted from 1 at the bottom.
    Level(usize),
    /// Back to the floor you are on.
    Follow,
    /// Plate with nothing to press: a drag does not start on it.
    Panel,
    Layer(usize),
    All,
    Usual,
    /// The job card at this place in the list.
    Job(usize),
}

/// The floor shown: the frame it is drawn in, and how it is named.
pub struct FloorFacts {
    /// Metres across and down.
    pub size: (f32, f32),
    pub level: usize,
    pub levels: usize,
    /// The floor you are on; the one shown may be another.
    pub yours: usize,
}

/// Floors a place can have keys for.
const FLOORS: usize = 6;

/// The level panel, the notice and the edge of another floor than yours.
struct Levels {
    edges: Vec<Part>,
    lift: Part,
    head: Label,
    keys: Vec<Sprite>,
    numbers: Vec<Label>,
    lit: Vec<Label>,
    me: Sprite,
    follow: Sprite,
    lamp: Sprite,
    word: Words,
    stray: Sprite,
    arrow: Sprite,
    said: Words,
    how: Words,
}

/// Where a floor's metres fall on the map's square: `origin` the frame's top left, `right` and `down` one metre.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lie {
    pub origin: (f32, f32),
    pub right: (f32, f32),
    pub down: (f32, f32),
}

impl Lie {
    pub fn at(&self, r: f32, d: f32) -> (f32, f32) {
        (self.origin.0 + self.right.0 * r + self.down.0 * d, self.origin.1 + self.right.1 * r + self.down.1 * d)
    }

    /// Map units to a metre.
    pub fn scale(&self) -> f32 {
        self.right.0.hypot(self.right.1)
    }
}

/// A grid line's place on a side of the frame, or none where it is level with that side.
fn crossing(p: (f32, f32), q: (f32, f32), side: f32, along_y: bool) -> Option<f32> {
    let (from, to, other, past) = if along_y { (p.0, q.0, p.1, q.1) } else { (p.1, q.1, p.0, q.0) };
    ((to - from).abs() > 1.0).then(|| other + (past - other) * (side - from) / (to - from))
}

/// The letters (or numbers) standing on one side of the frame: each midway between where the two lines of its square
/// come out, those off the frame left out. `side` 0 top, 1 bottom, 2 left, 3 right; `inner` the map's side.
pub fn labels(lie: &Lie, size: (f32, f32), side: usize, inner: f32) -> Vec<(f32, String)> {
    // the top and bottom have the letters while the columns run more up and down than across
    let letters = lie.down.1.abs() >= lie.down.0.abs();
    let columns = letters == (side < 2);
    let long = if columns { size.0 } else { size.1 };
    let edge = if side == 0 || side == 2 { 0.0 } else { inner };
    let hit = |v: f32| {
        let (p, q) = if columns { (lie.at(v, 0.0), lie.at(v, size.1)) } else { (lie.at(0.0, v), lie.at(size.0, v)) };
        crossing(p, q, edge, side >= 2)
    };
    (0..(long / SQUARE).ceil() as usize)
        .filter_map(|i| {
            let (u, v) = (hit(i as f32 * SQUARE)?, hit((i + 1) as f32 * SQUARE)?);
            let middle = (u + v) / 2.0;
            let name = if columns { ((b'A' + (i % 26) as u8) as char).to_string() } else { (i + 1).to_string() };
            (middle > 8.0 && middle < inner - 8.0).then_some((middle, name))
        })
        .collect()
}

/// An item on the map and where.
pub type Placed<'a> = (&'a Item, (f32, f32));

/// Picks what there is room for: rooms first, then places, then what lies about; a room's name in the way tries above
/// and below, an icon in the way waits for a closer look.
#[derive(Debug, PartialEq, Default)]
pub struct Shown {
    pub rooms: Vec<(String, (f32, f32))>,
    /// Kind, spot, size, name under it, unsure.
    pub icons: Vec<(String, (f32, f32), f32, String, bool)>,
}

pub fn arrange_items(items: &[Placed<'_>], zoom: f32, inner: f32, room: &mut Room, small: bool) -> Shown {
    let mut sorted: Vec<&Placed<'_>> = items.iter().collect();
    sorted.sort_by_key(|(i, _)| if i.is_room() { 0 } else if i.is_place() { 1 } else { 2 });
    let mut shown = Shown::default();
    for (item, (x, y)) in sorted.into_iter().copied() {
        if x < 10.0 || y < 10.0 || x > inner - 10.0 || y > inner - 10.0 {
            continue;
        }
        if item.is_room() {
            if small {
                continue;
            }
            let size = if zoom > 2.0 { 21.0 } else { 18.0 };
            let wide = item.name.chars().count() as f32 * size * 0.46;
            if let Some(dy) = [0.0, -24.0, 24.0, -42.0, 42.0].into_iter().find(|dy| room.free((x, y + dy), (wide, size + 6.0))) {
                shown.rooms.push((item.name.clone(), (x, y + dy)));
            }
            continue;
        }
        let side = match () {
            _ if small => 20.0,
            _ if item.is_place() => 30.0,
            _ => 24.0,
        };
        if !room.free((x, y), (side - 5.0, side - 5.0)) {
            continue;
        }
        let name = if small { String::new() } else { item.name.clone() };
        if !name.is_empty() {
            room.take((x, y + side / 2.0 + 8.0), (name.chars().count() as f32 * 6.5, 14.0));
        }
        shown.icons.push((item.kind.clone(), (x, y), side, name, item.unsure));
    }
    shown
}

/// The pictures of a look, loaded once each. A collapsed image of its own holds each, or the game frees it under the
/// map (issue #53).
struct Textures {
    dir: PathBuf,
    held: HashMap<String, Handle>,
}

impl Textures {
    fn apply(&mut self, game: &Game, make: &Holder, image: Handle, piece: &str) {
        let texture = match self.held.get(piece).and_then(|t| game.resolve(*t)) {
            Some(t) => t,
            None => {
                let (Some(context), Some(tree), Some(root)) = (game.resolve(make.context), game.resolve(make.tree), game.resolve(make.root))
                else {
                    return;
                };
                let file = self.dir.join(format!("{piece}.png"));
                let Some(texture) = crate::mapui::import(game, context, &file) else { return };
                if let Some(holder) = widgets::spawn(game, "/Script/UMG.Image", tree) {
                    let _ = game.call(holder, "SetBrushFromTexture", &[Value::Obj(texture), Value::Bool(false)]);
                    widgets::shown(game, holder, widgets::COLLAPSED);
                    widgets::add(game, root, "AddChildToCanvas", holder);
                }
                if let Some(handle) = game.keep(texture) {
                    self.held.insert(piece.to_string(), handle);
                }
                texture
            }
        };
        if let Some(image) = game.resolve(image) {
            let _ = game.call(image, "SetBrushFromTexture", &[Value::Obj(texture), Value::Bool(false)]);
        }
    }
}

struct Holder {
    context: Handle,
    tree: Handle,
    root: Handle,
}

/// An image whose picture and place change.
struct Sprite {
    part: Part,
    piece: String,
    at: (f32, f32, f32, f32),
    on: bool,
}

impl Sprite {
    /// Centred on `at`, `side` across; hidden for None.
    fn put(&mut self, game: &Game, textures: &mut Textures, holder: &Holder, piece: &str, at: Option<((f32, f32), f32)>) {
        self.fill(game, textures, holder, piece, at.map(|((x, y), side)| (x - side / 2.0, y - side / 2.0, side, side)));
    }

    /// Over the rectangle `at`; hidden for None.
    fn fill(&mut self, game: &Game, textures: &mut Textures, holder: &Holder, piece: &str, at: Option<(f32, f32, f32, f32)>) {
        let on = at.is_some();
        if self.on != on {
            self.on = on;
            self.part.show(game, on);
        }
        let Some(rect) = at else { return };
        if self.piece != piece {
            self.piece = piece.to_string();
            textures.apply(game, holder, self.part.widget, piece);
        }
        if self.at != rect {
            self.at = rect;
            self.part.place(game, rect);
        }
    }

    fn turn(&self, game: &Game, degrees: f32) {
        if let Some(image) = game.resolve(self.part.widget) {
            game.change(image, "SetRenderTransformPivot", &[Value::Vec2(0.5, 0.5)]);
            game.change(image, "SetRenderTransformAngle", &[Value::Float(f64::from(degrees))]);
        }
    }
}

/// A line of words whose place changes, centred on its spot.
struct Label {
    words: Words,
    at: (f32, f32),
}

impl Label {
    fn put(&mut self, game: &Game, text: &str, at: (f32, f32)) {
        self.words.say(game, text);
        if !text.is_empty() && self.at != at {
            self.at = at;
            if let Some(slot) = game.resolve(self.words.part.slot) {
                game.change(slot, "SetPosition", &[Value::Vec2(at.0, at.1)]);
            }
        }
    }
}

fn label(make: &Maker<'_, '_>, on: crate::game::Obj<'_>, size: i64, face: &str, rgb: u32, align: f32, halo: Option<u32>) -> Option<Label> {
    let words = make.words(on, size, face, rgb, (0.0, 0.0, 0.0, 0.0))?;
    let game = make.game;
    let slot = game.resolve(words.part.slot)?;
    let _ = game.call(slot, "SetAutoSize", &[Value::Bool(true)]);
    let _ = game.call(slot, "SetAlignment", &[Value::Vec2(align, 0.0)]);
    if let (Some(halo), Some(text)) = (halo, game.resolve(words.part.widget)) {
        let _ = game.set(text, "Font.OutlineSettings.OutlineSize", Value::Int(2));
        let _ = game.set(text, "Font.OutlineSettings.OutlineColor", Value::Vec4(linear(halo, 1.0)));
    }
    Some(Label { words, at: (f32::MIN, f32::MIN) })
}

/// The pictures on the map's own canvas, in the order they cover each other.
pub struct Floorings {
    grid: Vec<Part>,
    grid_on: usize,
    dashes: Vec<(Part, bool)>,
    icons: Vec<Sprite>,
    guesses: Vec<Sprite>,
    rooms: Vec<Label>,
    under: Vec<Label>,
    /// What the followed task asks, under its marker.
    goal: Label,
}

impl Floorings {
    fn build(make: &Maker<'_, '_>, map: crate::game::Obj<'_>) -> Option<Floorings> {
        let game = make.game;
        let c = palette(make.look);
        let (halo, place, asked) = match make.look {
            Look::Hull => (0x0f0b0a, 0x9fd6ae, 0xff8a24),
            Look::Chart => (0xe9dfc2, 0x1d4f7a, 0xa8480a),
            Look::Scope => (0x06100c, 0xf0e2b6, 0xffb35c),
        };
        let faint = match make.look {
            Look::Hull => linear(0xc9b8a4, 0.13),
            Look::Chart => linear(0x221c14, 0.22),
            Look::Scope => linear(0x8fe0b0, 0.13),
        };
        let grid = (0..GRID_LINES)
            .map(|_| {
                let line = make.plate(map, 0, (0.0, 0.0, 0.0, 0.0))?;
                let widget = game.resolve(line.widget)?;
                game.change(widget, "SetBrushColor", &[Value::Vec4(faint)]);
                game.change(widget, "SetRenderTransformPivot", &[Value::Vec2(0.0, 0.0)]);
                line.show(game, false);
                Some(line)
            })
            .collect::<Option<_>>()?;
        let image = |count: usize| -> Option<Vec<Sprite>> {
            (0..count)
                .map(|_| {
                    let part = make.blank(map)?;
                    part.show(game, false);
                    Some(Sprite { part, piece: String::new(), at: (0.0, 0.0, 0.0, 0.0), on: false })
                })
                .collect()
        };
        let dashes = (0..DASHES)
            .map(|_| {
                let part = make.art(map, "dash", (0.0, 0.0, 14.0, 8.0))?;
                part.show(game, false);
                Some((part, false))
            })
            .collect::<Option<_>>()?;
        let icons = image(ICONS)?;
        let guesses = image(GUESSES)?;
        let rooms = (0..NAMES).map(|_| label(make, map, 13, "SemiBold", c.text, 0.5, Some(halo))).collect::<Option<_>>()?;
        let under = (0..NAMES).map(|_| label(make, map, 10, "SemiBold", place, 0.5, Some(halo))).collect::<Option<_>>()?;
        let goal = label(make, map, 11, "SemiBold", asked, 0.5, Some(halo))?;
        Some(Floorings { grid, grid_on: 0, dashes, icons, guesses, rooms, under, goal })
    }

    fn grid(&mut self, game: &Game, lie: Option<(&Lie, (f32, f32))>) {
        let mut lines = Vec::new();
        if let Some((lie, size)) = lie {
            let turn = lie.right.1.atan2(lie.right.0).to_degrees();
            let scale = lie.scale();
            for i in 0..=(size.0 / SQUARE) as usize {
                lines.push((lie.at(i as f32 * SQUARE, 0.0), (1.2, size.1 * scale), turn));
            }
            for i in 0..=(size.1 / SQUARE) as usize {
                lines.push((lie.at(0.0, i as f32 * SQUARE), (size.0 * scale, 1.2), turn));
            }
        }
        for (i, part) in self.grid.iter().enumerate() {
            match lines.get(i) {
                Some(((x, y), (w, h), turn)) => {
                    part.show(game, true);
                    part.place(game, (*x, *y, *w, *h));
                    if let Some(widget) = game.resolve(part.widget) {
                        game.change(widget, "SetRenderTransformAngle", &[Value::Float(f64::from(*turn))]);
                    }
                }
                None if i < self.grid_on => part.show(game, false),
                None => break,
            }
        }
        self.grid_on = lines.len().min(self.grid.len());
    }

    /// The route's dashes, each middle and the way it runs.
    fn way(&mut self, game: &Game, dashes: &[((f32, f32), f32)]) {
        for (i, (part, on)) in self.dashes.iter_mut().enumerate() {
            let dash = dashes.get(i);
            if *on != dash.is_some() {
                *on = dash.is_some();
                part.show(game, *on);
            }
            if let Some(((x, y), turn)) = dash {
                part.place(game, (x - 7.0, y - 4.0, 14.0, 8.0));
                if let Some(widget) = game.resolve(part.widget) {
                    game.change(widget, "SetRenderTransformPivot", &[Value::Vec2(0.5, 0.5)]);
                    game.change(widget, "SetRenderTransformAngle", &[Value::Float(f64::from(*turn))]);
                }
            }
        }
    }

    fn goal(&mut self, game: &Game, goal: Option<(&str, (f32, f32))>) {
        match goal {
            Some((text, (x, y))) => self.goal.put(game, text, (x, y + 20.0)),
            None => self.goal.put(game, "", (0.0, 0.0)),
        }
    }

    fn items(&mut self, game: &Game, textures: &mut Textures, holder: &Holder, shown: &Shown) {
        for (i, sprite) in self.icons.iter_mut().enumerate() {
            let icon = shown.icons.get(i);
            let piece = icon.map(|i| format!("icon_{}", i.0)).unwrap_or_default();
            sprite.put(game, textures, holder, &piece, icon.map(|i| (i.1, i.2)));
        }
        let mut unsure = shown.icons.iter().filter(|i| i.4);
        for sprite in &mut self.guesses {
            let icon = unsure.next();
            sprite.put(game, textures, holder, "unsure", icon.map(|i| (i.1, 34.0)));
        }
        for (i, name) in self.rooms.iter_mut().enumerate() {
            match shown.rooms.get(i) {
                Some((text, (x, y))) => name.put(game, text, (*x, y - 10.0)),
                None => name.put(game, "", (0.0, 0.0)),
            }
        }
        let mut named = shown.icons.iter().filter(|i| !i.3.is_empty());
        for name in &mut self.under {
            match named.next() {
                Some((_, (x, y), side, text, _)) => name.put(game, text, (*x, y + side / 2.0)),
                None => name.put(game, "", (0.0, 0.0)),
            }
        }
    }
}

/// A switch's row in the key.
struct Switch {
    toggle: Sprite,
    icon: Option<Sprite>,
    mark: Option<Part>,
    name: Words,
    count: Words,
}

/// The chrome round the full view.
struct Chrome {
    frame: Vec<Part>,
    ticks: Vec<Part>,
    letters: Vec<Label>,
    dial: Part,
    rose: Part,
    scale: Vec<Part>,
    scale_words: Vec<Label>,
    pager: Part,
    levels: Levels,
    zoom: Words,
    heading: Words,
    title_box: Part,
    name: Words,
    level: Words,
    astray: Words,
    squares: Words,
    key_box: Part,
    key_head: Words,
    presses: Vec<(Words, Part)>,
    legend: Vec<(Part, Words)>,
    lines: Vec<Part>,
    switches: Vec<Switch>,
    kinds: Vec<(Sprite, Words)>,
    more: Words,
    presses_line: Vec<Words>,
    tip: Part,
    tip_name: Words,
}

pub struct Full {
    pub floorings: Floorings,
    chrome: Chrome,
    textures: Textures,
    holder: Holder,
    /// Where each control is on the screen.
    hits: Vec<((f32, f32, f32, f32), Control)>,
    open: bool,
    drawn: String,
}

/// Where the full view's parts are: the panel's left edge and top, and the frame's side.
#[derive(Clone, Copy)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub side: f32,
}

impl Place {
    fn column(&self) -> f32 {
        self.x + self.side + 38.0
    }

    /// Where the key starts, under `jobs` job cards.
    fn key(&self, jobs: usize) -> f32 {
        self.y + 20.0 + 90.0 + 64.0 * jobs as f32 + 8.0
    }

    pub fn map(&self) -> (f32, f32, f32) {
        (self.x + 20.0 + BORDER, self.y + 20.0 + BORDER, self.side - 2.0 * BORDER)
    }
}

/// What the full view says, each time.
pub struct Sheet<'a> {
    /// The map's keys, for the hints under it.
    pub keys: crate::mapfeed::Keys,
    pub place: &'a str,
    pub floor: Option<&'a FloorFacts>,
    pub lie: Option<Lie>,
    pub zoom: f32,
    /// How far round the view lies, in degrees.
    pub turn: f32,
    pub jobs: usize,
    pub switches: Switches,
    /// Every item of the floor, and those on the map and where.
    pub items: &'a [Item],
    pub shown: &'a [Placed<'a>],
    /// The followed task's marker on the map, and what it asks.
    pub goal: Option<(&'a str, (f32, f32))>,
    /// The pointer on the screen, and whether the button is held.
    pub pointer: Option<(f32, f32)>,
    pub held: bool,
}

impl Full {
    /// The map's pictures are made now, the rest after it: the key and frame lie over the map.
    pub(crate) fn floorings(make: &Maker<'_, '_>, map: crate::game::Obj<'_>) -> Option<Floorings> {
        Floorings::build(make, map)
    }

    pub(crate) fn build(make: &Maker<'_, '_>, canvas: crate::game::Obj<'_>, floorings: Floorings, holder: (Handle, Handle, Handle)) -> Option<Full> {
        let game = make.game;
        let c = palette(make.look);
        let look = make.look;
        let (edge, rule) = match look {
            Look::Hull => (0x2a211e, 0x6d5248),
            Look::Chart => (0xe6dbba, 0x221c14),
            Look::Scope => (0x2b2213, 0xb08f56),
        };
        let letter = match look {
            Look::Hull => 0xd8c9b8,
            Look::Chart => 0x221c14,
            Look::Scope => 0xf0d9a0,
        };
        let readout = match look {
            Look::Hull => 0x6dff8e,
            Look::Chart => 0x221c14,
            Look::Scope => 0x8fe0b0,
        };
        let nowhere = (0.0, 0.0, 0.0, 0.0);
        let hidden = |part: Option<Part>| {
            part.inspect(|p| p.show(game, false))
        };
        let plate = |rgb: u32| hidden(make.plate(canvas, rgb, nowhere));
        let art = |piece: &str| hidden(make.art(canvas, piece, nowhere));
        let sliced = |piece: &str| hidden(make.sliced(canvas, piece, nowhere));
        let sprite = || Some(Sprite { part: hidden(make.blank(canvas))?, piece: String::new(), at: (0.0, 0.0, 0.0, 0.0), on: false });
        let words = |size: i64, face: &str, rgb: u32| make.words(canvas, size, face, rgb, nowhere);
        let centred = |size: i64, face: &str, rgb: u32| label(make, canvas, size, face, rgb, 0.5, None);

        // the four bands of the border, then its two rules
        let mut frame = Vec::new();
        for _ in 0..4 {
            frame.push(plate(edge)?);
        }
        for _ in 0..8 {
            frame.push(plate(rule)?);
        }
        let ticks = (0..LETTERS).map(|_| plate(rule)).collect::<Option<_>>()?;
        let letters = (0..LETTERS).map(|_| centred(10, "Bold", letter)).collect::<Option<_>>()?;
        let dial = art("dial")?;
        let rose = art("rose")?;
        let scale = vec![plate(c.text)?, plate(if look == Look::Chart { 0xefe6cb } else { 0x0f0b0a })?, plate(c.text)?, plate(c.text)?];
        let scale_words = (0..3).map(|_| label(make, canvas, 10, "SemiBold", c.text, 0.5, None)).collect::<Option<_>>()?;
        let pager = art("pager")?;
        let zoom = words(11, "SemiBold", readout)?;
        let heading = words(11, "SemiBold", readout)?;
        let lit_number = match look {
            Look::Hull => 0x1d0f05,
            Look::Chart => 0xf3ead2,
            Look::Scope => 0x0c1512,
        };
        let levels = Levels {
            edges: (0..4).map(|_| plate(c.goal)).collect::<Option<_>>()?,
            lift: sliced("lift")?,
            head: centred(11, "SemiBold", c.text)?,
            keys: (0..FLOORS).map(|_| sprite()).collect::<Option<_>>()?,
            numbers: (0..FLOORS).map(|_| centred(15, "Bold", c.text)).collect::<Option<_>>()?,
            lit: (0..FLOORS).map(|_| centred(15, "Bold", lit_number)).collect::<Option<_>>()?,
            me: sprite()?,
            follow: sprite()?,
            lamp: sprite()?,
            word: words(10, "SemiBold", c.text)?,
            stray: sprite()?,
            arrow: sprite()?,
            said: words(15, "Bold", c.text)?,
            how: words(11, "Medium", c.dim)?,
        };
        let title_box = sliced("key")?;
        let name = words(23, "Bold", c.text)?;
        let level = words(13, "Medium", c.dim)?;
        let astray = words(13, "Bold", c.goal)?;
        let squares = words(11, "Medium", c.dim)?;
        let key_box = sliced("key")?;
        let key_head = words(13, "SemiBold", c.text)?;
        let presses = (0..2).map(|_| Some((words(11, "SemiBold", c.text)?, plate(c.goal)?))).collect::<Option<_>>()?;
        let legend = ["me", "cone", "station", "gate"]
            .into_iter()
            .map(|which| {
                let mark = match which {
                    "station" | "gate" => {
                        let file = make.root.join("assets/minimap").join(format!("{which}.png"));
                        let tint = linear(if which == "gate" { c.crew } else { c.text }, 1.0);
                        hidden(make.image(canvas, &file, tint, nowhere))?
                    }
                    _ => art(which)?,
                };
                Some((mark, words(11, "SemiBold", c.text)?))
            })
            .collect::<Option<_>>()?;
        let lines = (0..2).map(|_| plate(c.dim)).collect::<Option<_>>()?;
        let switches = LAYERS
            .iter()
            .map(|layer| {
                let icon = if layer.icon.is_empty() { None } else { Some(sprite()?) };
                let mark = match layer.id {
                    "way" => Some(art("dash")?),
                    "crew" => Some(art("crew")?),
                    "kills" => Some(art("kill")?),
                    _ => None,
                };
                Some(Switch { toggle: sprite()?, icon, mark, name: words(12, "SemiBold", c.text)?, count: words(10, "Medium", c.dim)? })
            })
            .collect::<Option<_>>()?;
        let kinds = (0..KINDS).map(|_| Some((sprite()?, words(11, "Medium", c.text)?))).collect::<Option<_>>()?;
        let more = words(11, "Medium", c.dim)?;
        let presses_line = (0..2).map(|_| words(10, "Medium", c.dim)).collect::<Option<_>>()?;
        let tip = sliced("tip")?;
        let tip_name = words(13, "SemiBold", c.text)?;
        let chrome = Chrome {
            frame,
            ticks,
            letters,
            dial,
            rose,
            scale,
            scale_words,
            pager,
            levels,
            zoom,
            heading,
            title_box,
            name,
            level,
            astray,
            squares,
            key_box,
            key_head,
            presses,
            legend,
            lines,
            switches,
            kinds,
            more,
            presses_line,
            tip,
            tip_name,
        };
        Some(Full {
            floorings,
            chrome,
            textures: Textures { dir: make.root.join("assets/maplook").join(look.name()), held: HashMap::new() },
            holder: Holder { context: holder.0, tree: holder.1, root: holder.2 },
            hits: Vec::new(),
            open: false,
            drawn: String::new(),
        })
    }

    /// The control under the pointer.
    pub fn hit(&self, (x, y): (f32, f32)) -> Option<Control> {
        self.hits.iter().find(|((hx, hy, w, h), _)| x >= *hx && x < hx + w && y >= *hy && y < hy + h).map(|h| h.1)
    }

    /// The small map's share: the floor's items as small icons, and the route. `shown` in the map's own units.
    pub fn small(&mut self, game: &Game, shown: &[Placed<'_>], zoom: f32, side: f32, dashes: &[((f32, f32), f32)]) {
        self.close(game);
        let shown = arrange_items(shown, zoom, side, &mut Room::default(), true);
        self.floorings.goal(game, None);
        self.floorings.grid(game, None);
        self.floorings.items(game, &mut self.textures, &self.holder, &shown);
        self.floorings.way(game, dashes);
    }

    /// Hides everything round the full view.
    pub fn close(&mut self, game: &Game) {
        if !std::mem::take(&mut self.open) {
            return;
        }
        self.hits.clear();
        self.drawn.clear();
        let c = &mut self.chrome;
        let parts = c.frame.iter().chain(&c.ticks).chain(&c.scale).chain(&c.lines);
        let parts = parts.chain([&c.dial, &c.rose, &c.pager, &c.title_box, &c.key_box, &c.tip]);
        let parts = parts.chain(c.legend.iter().map(|l| &l.0)).chain(c.presses.iter().map(|p| &p.1));
        for part in parts {
            part.show(game, false);
        }
        c.levels.hide(game, &mut self.textures, &self.holder);
        for words in &mut c.presses_line {
            words.say(game, "");
        }
        c.astray.say(game, "");
        for label in c.letters.iter_mut().chain(&mut c.scale_words) {
            label.put(game, "", (0.0, 0.0));
        }
        let words = [&mut c.zoom, &mut c.heading, &mut c.name, &mut c.level, &mut c.squares, &mut c.key_head, &mut c.more, &mut c.tip_name];
        for words in words {
            words.say(game, "");
        }
        for (words, _) in &mut c.presses {
            words.say(game, "");
        }
        for (_, words) in &mut c.legend {
            words.say(game, "");
        }
        let holder = &self.holder;
        for s in &mut c.switches {
            s.toggle.put(game, &mut self.textures, holder, "", None);
            if let Some(icon) = &mut s.icon {
                icon.put(game, &mut self.textures, holder, "", None);
            }
            if let Some(mark) = &s.mark {
                mark.show(game, false);
            }
            s.name.say(game, "");
            s.count.say(game, "");
        }
        for (icon, words) in &mut c.kinds {
            icon.put(game, &mut self.textures, holder, "", None);
            words.say(game, "");
        }
    }

    /// The full view this frame. Drawn again only when something on it changes.
    pub fn draw(&mut self, game: &Game, at: Place, sheet: &Sheet<'_>, dashes: &[((f32, f32), f32)]) {
        let (mx, my, inner) = at.map();
        let pointed = sheet.pointer.and_then(|p| self.hit(p));
        let near = sheet.pointer.and_then(|(px, py)| {
            sheet
                .shown
                .iter()
                .filter(|(i, _)| !i.is_room())
                .map(|(i, (x, y))| ((x + mx - px).hypot(y + my - py), *i, (*x, *y)))
                .filter(|n| n.0 <= POINTED)
                .min_by(|a, b| a.0.total_cmp(&b.0))
        });
        let state = format!(
            "{:?}{}{}{}{}{:?}{}{:?}{:?}{:?}{}{}{:?}",
            sheet.lie,
            sheet.zoom,
            sheet.turn,
            sheet.jobs,
            sheet.place,
            sheet.switches,
            sheet.held,
            pointed,
            near.map(|n| n.2),
            sheet.floor.map(|f| (f.level, f.yours, f.size)),
            sheet.shown.len(),
            sheet.items.len(),
            sheet.goal,
        );
        self.floorings.way(game, dashes);
        if state == self.drawn {
            return;
        }
        self.drawn = state;
        self.open = true;
        let mut room = Room::default();
        room.take((inner - 68.0, 66.0), (110.0, 110.0));
        room.take((inner - 114.0, inner - 34.0), (212.0, 52.0));
        if let Some(floor) = sheet.floor.filter(|f| f.levels > 1) {
            let n = floor.levels.min(FLOORS) as f32;
            room.take((64.0, 51.0 + 20.0 * n), (112.0, 40.0 * n + 86.0));
            if floor.level != floor.yours {
                room.take((inner / 2.0 - 2.0, 40.0), (404.0, 64.0));
            }
        }
        let shown = arrange_items(sheet.shown, sheet.zoom, inner, &mut room, false);
        let map_lie = sheet.lie.zip(sheet.floor.map(|f| f.size));
        let grid = map_lie.filter(|_| sheet.switches.on("grid"));
        self.floorings.grid(game, grid.as_ref().map(|g| (&g.0, g.1)));
        self.floorings.items(game, &mut self.textures, &self.holder, &shown);
        self.floorings.goal(game, sheet.goal);

        self.border(game, at, grid.as_ref().map(|g| (&g.0, g.1)));
        self.compass(game, at, sheet.turn);
        self.scale(game, at, sheet.lie);
        self.hits.clear();
        // the job cards, where `Ui` lays them
        let cards = (0..sheet.jobs).map(|i| ((at.column(), at.y + 110.0 + 64.0 * i as f32, COLUMN, 58.0), Control::Job(i)));
        self.hits.extend(cards);
        self.levels(game, at, sheet, pointed);
        self.pager(game, at, sheet);
        self.title(game, at, sheet);
        self.key(game, at, sheet, pointed);
        self.footer(game, at, sheet.floor.is_some_and(|f| f.levels > 1), sheet.keys);
        self.tooltip(game, at, near.map(|n| (n.1, n.2)));
    }

    fn border(&mut self, game: &Game, at: Place, grid: Option<(&Lie, (f32, f32))>) {
        let c = &mut self.chrome;
        let (fx, fy, side) = (at.x + 20.0, at.y + 20.0, at.side);
        let inner = side - 2.0 * BORDER;
        let bands = [
            (fx, fy, side, BORDER),
            (fx, fy + side - BORDER, side, BORDER),
            (fx, fy + BORDER, BORDER, inner),
            (fx + side - BORDER, fy + BORDER, BORDER, inner),
        ];
        let ring = |x: f32, y: f32, s: f32| [(x, y, s, 1.6), (x, y + s - 1.6, s, 1.6), (x, y, 1.6, s), (x + s - 1.6, y, 1.6, s)];
        let rules = ring(fx, fy, side).into_iter().chain(ring(fx + BORDER - 1.6, fy + BORDER - 1.6, inner + 3.2));
        for (part, rect) in c.frame.iter().zip(bands.into_iter().chain(rules)) {
            part.show(game, true);
            part.place(game, rect);
        }
        let mut letters = Vec::new();
        let mut ticks = Vec::new();
        if let Some((lie, size)) = grid {
            for wall in 0..4 {
                let along = wall >= 2;
                let base = if wall == 1 || wall == 3 { BORDER + inner } else { 0.0 };
                for (middle, name) in labels(lie, size, wall, inner) {
                    let spot = if along { (fx + base + BORDER / 2.0, fy + BORDER + middle - 8.0) } else { (fx + BORDER + middle, fy + base + 4.0) };
                    letters.push((name, spot));
                    let edge = if wall == 0 || wall == 2 { BORDER - 8.0 } else { 0.0 };
                    // a tick halfway between two letters marks the line between them
                    ticks.push(if along { (fx + base + edge, fy + BORDER + middle, 8.0, 1.5) } else { (fx + BORDER + middle, fy + base + edge, 1.5, 8.0) });
                }
            }
        }
        for (i, label) in c.letters.iter_mut().enumerate() {
            match letters.get(i) {
                Some((name, spot)) => label.put(game, name, *spot),
                None => label.put(game, "", (0.0, 0.0)),
            }
        }
        for (i, tick) in c.ticks.iter().enumerate() {
            let rect = ticks.get(i);
            tick.show(game, rect.is_some());
            if let Some(rect) = rect {
                tick.place(game, *rect);
            }
        }
    }

    fn compass(&mut self, game: &Game, at: Place, turn: f32) {
        let (mx, my, inner) = at.map();
        let c = &mut self.chrome;
        let rect = (mx + inner - 120.0, my + 14.0, 104.0, 104.0);
        for part in [&c.dial, &c.rose] {
            part.show(game, true);
            part.place(game, rect);
        }
        if let Some(rose) = game.resolve(c.rose.widget) {
            game.change(rose, "SetRenderTransformPivot", &[Value::Vec2(0.5, 0.5)]);
            game.change(rose, "SetRenderTransformAngle", &[Value::Float(f64::from(turn))]);
        }
    }

    fn scale(&mut self, game: &Game, at: Place, lie: Option<Lie>) {
        let (mx, my, inner) = at.map();
        let c = &mut self.chrome;
        let wide = lie.map(|l| l.scale() * SQUARE);
        let (x, y) = (mx + 18.0, my + inner - 44.0);
        for part in &c.scale {
            part.show(game, wide.is_some());
        }
        let Some(wide) = wide else {
            for word in &mut c.scale_words {
                word.put(game, "", (0.0, 0.0));
            }
            return;
        };
        // an edge, the bar in the ground's colour, and two dark quarters
        c.scale[0].place(game, (x - 1.0, y + 15.0, wide + 2.0, 10.0));
        c.scale[1].place(game, (x, y + 16.0, wide, 8.0));
        c.scale[2].place(game, (x, y + 16.0, wide / 4.0, 8.0));
        c.scale[3].place(game, (x + wide / 2.0, y + 16.0, wide / 4.0, 8.0));
        for (word, (text, part)) in c.scale_words.iter_mut().zip([("0", 0.0), ("10", 0.5), ("20 m", 1.0)]) {
            word.put(game, text, (x + wide * part + if part == 1.0 { 6.0 } else { 0.0 }, y - 2.0));
        }
    }

    /// The pager: how close and which way round.
    fn pager(&mut self, game: &Game, at: Place, sheet: &Sheet<'_>) {
        let (mx, my, inner) = at.map();
        let c = &mut self.chrome;
        let (x, y) = (mx + inner - 216.0, my + inner - 56.0);
        c.pager.show(game, true);
        c.pager.place(game, (x, y, 204.0, 44.0));
        self.hits.push(((x, y, 204.0, 44.0), Control::Panel));
        let heading = (360.0 - sheet.turn).rem_euclid(360.0).round() as u32 % 360;
        for (words, text, left, wide) in [(&mut c.zoom, format!("Zoom {:.1}", sheet.zoom), 18.0, 62.0), (&mut c.heading, format!("Heading {heading:03}"), 92.0, 86.0)] {
            words.say(game, &text);
            words.part.place(game, (x + left, y + 13.0, wide, 20.0));
        }
    }

    /// The floors' keys, and what says the floor shown is not yours.
    fn levels(&mut self, game: &Game, at: Place, sheet: &Sheet<'_>, pointed: Option<Control>) {
        let Some(floor) = sheet.floor.filter(|f| f.levels > 1) else {
            self.chrome.levels.hide(game, &mut self.textures, &self.holder);
            return;
        };
        let (mx, my, inner) = at.map();
        let (textures, holder) = (&mut self.textures, &self.holder);
        let l = &mut self.chrome.levels;
        let n = floor.levels.min(FLOORS);
        let stray = floor.level != floor.yours;
        let state = |control: Control| match () {
            _ if pointed != Some(control) => "",
            _ if sheet.held => "_down",
            _ => "_hover",
        };

        // the edge lies under the panel, the notice and the pager
        let edges = [(mx, my, inner, 3.0), (mx, my + inner - 3.0, inner, 3.0), (mx, my, 3.0, inner), (mx + inner - 3.0, my, 3.0, inner)];
        for (part, rect) in l.edges.iter().zip(edges) {
            part.show(game, stray);
            if stray {
                part.place(game, rect);
            }
        }

        let (x, y) = (mx + 12.0, my + 12.0);
        let tall = 40.0 * n as f32 + 78.0;
        l.lift.show(game, true);
        l.lift.place(game, (x, y, 104.0, tall));
        l.head.put(game, "Level", (x + 64.0, y + 8.0));
        for i in 0..FLOORS {
            // the top floor's key on top
            let number = (i < n).then(|| n - i);
            let top = y + 28.0 + 40.0 * i as f32;
            let lit = number == Some(floor.level);
            let piece = match number {
                _ if lit => "level_on".to_string(),
                Some(level) => format!("level{}", state(Control::Level(level))),
                None => String::new(),
            };
            l.keys[i].fill(game, textures, holder, &piece, number.map(|_| (x + 36.0, top, 56.0, 36.0)));
            let down = if lit || piece == "level_down" { 1.5 } else { 0.0 };
            let text = number.map(|v| v.to_string()).unwrap_or_default();
            let spot = (x + 64.0, top + 5.0 + down);
            l.numbers[i].put(game, if lit { "" } else { &text }, spot);
            l.lit[i].put(game, if lit { &text } else { "" }, spot);
            if let Some(level) = number {
                self.hits.push(((x + 6.0, top - 2.0, 92.0, 40.0), Control::Level(level)));
            }
        }
        let row = n.saturating_sub(floor.yours) as f32;
        l.me.fill(game, textures, holder, "me", Some((x + 11.0, y + 28.0 + 40.0 * row + 7.0, 22.0, 22.0)));
        l.me.turn(game, 90.0);
        let top = y + 34.0 + 40.0 * n as f32;
        let held = if stray { state(Control::Follow) } else { "_down" };
        l.follow.fill(game, textures, holder, &format!("follow{held}"), Some((x + 10.0, top, 84.0, 34.0)));
        l.lamp.fill(game, textures, holder, if stray { "lamp_off" } else { "lamp_on" }, Some((x + 15.0, top + 10.0, 14.0, 14.0)));
        l.word.say(game, "Follow me");
        l.word.part.place(game, (x + 31.0, top + 7.0 + if held == "_down" { 1.5 } else { 0.0 }, 66.0, 18.0));
        self.hits.push(((x + 10.0, top, 84.0, 34.0), Control::Follow));
        // after the keys, so theirs are found first
        self.hits.push(((x, y, 104.0, tall), Control::Panel));

        let (sx, sy) = (mx + inner / 2.0 - 200.0, my + 12.0);
        let held = state(Control::Follow);
        l.stray.fill(game, textures, holder, &format!("stray{held}"), stray.then_some((sx, sy, 396.0, 56.0)));
        l.arrow.fill(game, textures, holder, "me", stray.then_some((sx + 25.0, sy + 15.0, 26.0, 26.0)));
        let below = floor.level > floor.yours;
        l.arrow.turn(game, if below { 180.0 } else { 0.0 });
        let by = floor.level.abs_diff(floor.yours);
        let count = ["", "One level", "Two levels", "Three levels", "Four levels", "Five levels"].get(by).copied().unwrap_or("Levels");
        let way = if below { "down" } else { "up" };
        let said = if stray { format!("Level {} shown. You are on level {}", floor.level, floor.yours) } else { String::new() };
        let how = if stray { format!("{count} {way}. Click here to go back") } else { String::new() };
        let lower = if held == "_down" { 1.0 } else { 0.0 };
        l.said.say(game, &said);
        l.said.part.place(game, (sx + 64.0, sy + 6.0 + lower, 324.0, 24.0));
        l.how.say(game, &how);
        l.how.part.place(game, (sx + 64.0, sy + 31.0 + lower, 324.0, 20.0));
        if stray {
            self.hits.push(((sx, sy, 396.0, 56.0), Control::Follow));
        }
    }

    fn title(&mut self, game: &Game, at: Place, sheet: &Sheet<'_>) {
        let c = &mut self.chrome;
        let (t, y) = (at.column(), at.y + 20.0);
        c.title_box.show(game, true);
        c.title_box.place(game, (t, y, COLUMN, 78.0));
        c.name.say(game, sheet.place);
        c.name.part.place(game, (t + 16.0, y + 9.0, COLUMN - 32.0, 36.0));
        let level = sheet.floor.filter(|f| f.levels > 1).map(|f| format!("Level {} of {}", f.level, f.levels)).unwrap_or_default();
        let stray = sheet.floor.is_some_and(|f| f.level != f.yours);
        for (words, text) in [(&mut c.level, if stray { "" } else { &level }), (&mut c.astray, if stray { &level } else { "" })] {
            words.say(game, text);
            words.part.place(game, (t + 16.0, y + 48.0, 200.0, 22.0));
        }
        c.squares.say(game, if sheet.floor.is_some() { "Grid squares 20 m" } else { "" });
        c.squares.part.place(game, (t + COLUMN - 130.0, y + 50.0, 120.0, 20.0));
    }

    fn key(&mut self, game: &Game, at: Place, sheet: &Sheet<'_>, pointed: Option<Control>) {
        let holder = &self.holder;
        let c = &mut self.chrome;
        let (t, top) = (at.column(), at.key(sheet.jobs));
        let foot = at.y + at.side - 34.0;
        let switches_top = top + 92.0;
        let key_top = switches_top + ROWS as f32 * ROW + 9.0;
        // the kinds: those of the switch pointed at, else all seen now
        let over = match pointed {
            Some(Control::Layer(i)) => Some(LAYERS[i].id),
            _ => None,
        };
        let kinds = match over {
            Some(layer) => mapdata::kinds_shown(sheet.items.iter().filter(|i| i.layer == layer)),
            None => mapdata::kinds_shown(sheet.shown.iter().map(|s| s.0)),
        };
        let fit = ((foot - 10.0 - key_top) / LINE).floor().max(0.0) as usize;
        let rows = fit.min(kinds.len().div_ceil(2)).min(KINDS / 2);
        let height = key_top + rows as f32 * LINE + 8.0 - top;
        c.key_box.show(game, true);
        c.key_box.place(game, (t, top, COLUMN, height));
        c.key_head.say(game, "Key and layers");
        c.key_head.part.place(game, (t + 16.0, top + 8.0, 200.0, 22.0));
        for (i, ((words, under), (text, x, control))) in c.presses.iter_mut().zip([("All", t + COLUMN - 112.0, Control::All), ("Usual", t + COLUMN - 66.0, Control::Usual)]).enumerate() {
            words.say(game, text);
            words.part.place(game, (x, top + 8.0, 50.0, 20.0));
            let wide = if i == 0 { 18.0 } else { 34.0 };
            under.show(game, true);
            under.place(game, (x, top + 28.0, wide, 2.0));
            self.hits.push(((x - 4.0, top + 4.0, wide + 10.0, 28.0), control));
        }
        for (i, ((mark, words), text)) in c.legend.iter_mut().zip(["You", "Where you look", "Station, in space", "Space gate, in space"]).enumerate() {
            let (x, y) = (t + 16.0 + (i % 2) as f32 * 200.0, top + 38.0 + (i / 2) as f32 * 24.0);
            mark.show(game, true);
            mark.place(game, (x + 2.0, y, 20.0, 20.0));
            words.say(game, text);
            words.part.place(game, (x + 36.0, y, 160.0, 20.0));
        }
        for (part, y) in c.lines.iter().zip([switches_top - 6.0, key_top - 5.0]) {
            part.show(game, true);
            part.place(game, (t + 16.0, y, COLUMN - 32.0, 1.0));
        }
        for (i, (layer, s)) in LAYERS.iter().zip(&mut c.switches).enumerate() {
            let (x, y) = (t + 12.0 + (i / ROWS) as f32 * 206.0, switches_top + (i % ROWS) as f32 * ROW);
            let on = sheet.switches.on(layer.id);
            let hover = if pointed == Some(Control::Layer(i)) { "_hover" } else { "" };
            let piece = format!("switch_{}{hover}", if on { "on" } else { "off" });
            s.toggle.part.show(game, true);
            s.toggle.on = true;
            if s.toggle.piece != piece {
                s.toggle.piece = piece.clone();
                self.textures.apply(game, holder, s.toggle.part.widget, &piece);
            }
            s.toggle.part.place(game, (x, y + 2.0, 38.0, 20.0));
            if let Some(icon) = &mut s.icon {
                icon.put(game, &mut self.textures, holder, &format!("icon_{}", layer.icon), Some(((x + 55.0, y + 12.0), 22.0)));
                fade(game, icon.part.widget, if on { 1.0 } else { 0.55 });
            }
            if let Some(mark) = &s.mark {
                mark.show(game, true);
                let rect = match layer.id {
                    "way" => (x + 44.0, y + 8.0, 22.0, 8.0),
                    "crew" => (x + 48.0, y + 5.0, 14.0, 14.0),
                    _ => (x + 46.0, y + 3.0, 18.0, 18.0),
                };
                mark.place(game, rect);
                fade(game, mark.widget, if on { 1.0 } else { 0.55 });
            }
            s.name.say(game, layer.name);
            s.name.part.place(game, (x + 72.0, y + 2.0, 118.0, 20.0));
            fade(game, s.name.part.widget, if on { 1.0 } else { 0.55 });
            let n = match layer.id {
                "unsure" => sheet.items.iter().filter(|i| i.unsure).count(),
                id => sheet.items.iter().filter(|i| i.layer == id).count(),
            };
            s.count.say(game, &if n == 0 { String::new() } else { n.to_string() });
            s.count.part.place(game, (x + 170.0, y + 3.0, 28.0, 20.0));
            self.hits.push(((x, y, 198.0, ROW), Control::Layer(i)));
        }
        let left = kinds.len().saturating_sub(rows * 2);
        let listed = if left > 0 { (rows * 2).saturating_sub(1) } else { rows * 2 };
        for (i, (icon, words)) in c.kinds.iter_mut().enumerate() {
            let kind = kinds.get(i).filter(|_| i < listed);
            let spot = (i / rows.max(1), i % rows.max(1));
            let (x, y) = (t + 16.0 + spot.0 as f32 * 200.0, key_top + spot.1 as f32 * LINE);
            let piece = kind.map(|k| format!("icon_{k}")).unwrap_or_default();
            icon.put(game, &mut self.textures, holder, &piece, kind.map(|_| ((x + 13.0, y + 11.0), 22.0)));
            words.say(game, kind.map_or("", |k| mapdata::kind_name(k)));
            words.part.place(game, (x + 36.0, y + 1.0, 164.0, 20.0));
        }
        let more = if left > 0 && rows > 0 { format!("and {} more", left + 1) } else { String::new() };
        c.more.say(game, &more);
        c.more.part.place(game, (t + 252.0, key_top + rows.saturating_sub(1) as f32 * LINE + 1.0, 160.0, 20.0));
    }

    fn footer(&mut self, game: &Game, at: Place, floors: bool, keys: crate::mapfeed::Keys) {
        let c = &mut self.chrome;
        for (i, (words, text)) in c.presses_line.iter_mut().zip(keys.hints(floors)).enumerate() {
            words.say(game, &text);
            words.part.place(game, (at.column(), at.y + at.side - 25.0 + 20.0 * i as f32, COLUMN, 20.0));
        }
    }

    fn tooltip(&mut self, game: &Game, at: Place, near: Option<(&Item, (f32, f32))>) {
        let (mx, my, inner) = at.map();
        let c = &mut self.chrome;
        c.tip.show(game, near.is_some());
        let Some((item, (x, y))) = near else {
            c.tip_name.say(game, "");
            return;
        };
        let wide = 318.0;
        let (tx, ty) = (mx + x.min(inner - wide - 32.0) + 20.0, my + (y - 52.0).max(4.0) - 30.0 + 30.0);
        c.tip.place(game, (tx, ty, wide, 38.0));
        let name = if item.name.is_empty() { mapdata::kind_name(&item.kind) } else { &item.name };
        c.tip_name.say(game, name);
        c.tip_name.part.place(game, (tx + 14.0, ty + 7.0, wide - 20.0, 24.0));
    }
}

fn fade(game: &Game, widget: Handle, opacity: f32) {
    if let Some(widget) = game.resolve(widget) {
        game.change(widget, "SetRenderOpacity", &[Value::Float(f64::from(opacity))]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(scale: f32) -> Lie {
        Lie { origin: (0.0, 0.0), right: (scale, 0.0), down: (0.0, scale) }
    }

    #[test]
    fn letters_stand_over_the_middle_of_their_squares_and_turn_with_the_map() {
        let size = (60.0, 40.0);
        let top = labels(&flat(5.0), size, 0, 400.0);
        assert_eq!(top, [(50.0, "A".into()), (150.0, "B".into()), (250.0, "C".into())]);
        let left = labels(&flat(5.0), size, 2, 400.0);
        assert_eq!(left, [(50.0, "1".into()), (150.0, "2".into())]);
        // a quarter turn: the columns lie across, so their letters stand on the sides
        let turned = Lie { origin: (400.0, 0.0), right: (0.0, 5.0), down: (-5.0, 0.0) };
        assert_eq!(labels(&turned, size, 2, 400.0)[0], (50.0, "A".into()));
        assert_eq!(labels(&turned, size, 0, 400.0)[0], (350.0, "1".into()));
    }

    fn item(kind: &str, name: &str) -> Item {
        Item { kind: kind.into(), right: 0.0, down: 0.0, from: 1.0, layer: "rooms".into(), source: "ahtu".into(), unsure: false, name: name.into() }
    }

    #[test]
    fn rooms_come_first_and_move_out_of_the_way() {
        let (cargo, depot, ammo) = (item("room", "Cargo"), item("depot", "Depot"), item("ammo", ""));
        let shown = arrange_items(&[(&ammo, (100.0, 100.0)), (&depot, (100.0, 101.0)), (&cargo, (100.0, 100.0))], 1.0, 400.0, &mut Room::default(), false);
        assert_eq!(shown.rooms, [("Cargo".to_string(), (100.0, 100.0))]);
        assert!(shown.icons.is_empty(), "both icons lie under the room's name: {:?}", shown.icons);
        // the small map has no room names, and its icons are small
        let small = arrange_items(&[(&cargo, (100.0, 100.0)), (&ammo, (200.0, 200.0))], 1.0, 300.0, &mut Room::default(), true);
        assert!(small.rooms.is_empty());
        assert_eq!(small.icons, [("ammo".to_string(), (200.0, 200.0), 20.0, String::new(), false)]);
    }
}
