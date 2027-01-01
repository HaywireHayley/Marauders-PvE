//! The map's widgets, as the mock-ups drew them: each look's frame art (assets/maplook), the game's own condensed
//! Barlow, the plan (cut round by strips on the scope) and the pictures on it.
use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use crate::mapmini::{self, Mini};
use crate::game::{Game, Handle, Obj, Value};
use crate::mapfull::{self, Full};
use crate::maplook::{self, linear, palette, Look};
use crate::widgets;

/// The map's side, UI units, and where it sits: top left.
pub const MINI: f32 = 300.0;
pub const AT: (f32, f32) = (16.0, 34.0);
/// The full view (L): its margin to the window's edges and the width of the task column.
const MARGIN: f32 = 54.0;
const COLUMN: f32 = 424.0;
/// The text under the small map, at least this tall.
pub const TEXT: f32 = 96.0;
/// The scope's round window: its radius, and the strips that cut the plan to it.
const WINDOW_RADIUS: f32 = 143.0;
const STRIPS: usize = 18;
/// Job cards on the full view.
pub const CARDS: usize = 7;
const CARD: (f32, f32) = (58.0, 6.0);
/// The most progress segments under a task.
const BARS: usize = 8;
/// The stripe and the squares are drawn this long: wider than any window.
pub(crate) const LONG: u32 = 2400;
/// Room round a nine-sliced piece for its shadow, and how much of each of its edges is not stretched.
const PAD: f32 = 20.0;
const SLICE: f32 = 0.25;
/// A Blueprint widget with a canvas at its root, to hang the map on.
pub const HOST: &str = "/SIGISPlugin/Widgets/DebugInfo_Widget.DebugInfo_Widget_C";
const FONT: &str = "/Game/ProMainMenu/Fonts/Barlow_SemiCondensed.Barlow_SemiCondensed";

type Rect = (f32, f32, f32, f32);
/// A plan picture's spot, its size, the pivot it turns about and how far.
type Turned = ((f32, f32), (f32, f32), (f32, f32), f32);

/// The ring round the target: how big and how solid, this many seconds in.
fn ping(t: f32) -> (f32, f32) {
    let p = (t / 1.6).fract();
    (0.55 + 0.75 * p, (1.0 - p) * 0.9)
}

/// A lamp's slow rise and fall.
pub(crate) fn breathe(t: f32) -> f32 {
    0.55 + 0.45 * (0.5 + 0.5 * (t * std::f32::consts::TAU / 1.8).cos())
}

/// A cathode tube this many seconds in: a fast hum on a steady burn, and every few seconds it catches.
fn flicker(t: f32) -> f32 {
    let hum = 0.96 + 0.04 * (t * 47.0).sin();
    let into = t.rem_euclid(3.7);
    // two quick drops close together, the second the shallower
    let catching = if (1.0..1.07).contains(&into) { 0.5 } else if (1.16..1.21).contains(&into) { 0.7 } else { 1.0 };
    hum * catching
}

/// A light this many seconds after its switch: it strikes and drops out, catches, and then its glow warms to full.
pub(crate) fn ignite(since: f32) -> f32 {
    const STRIKES: [(f32, f32); 6] = [(0.08, 0.1), (0.14, 0.7), (0.3, 0.05), (0.36, 0.85), (0.5, 0.15), (0.58, 0.6)];
    match STRIKES.iter().find(|s| since < s.0) {
        Some(strike) => strike.1,
        None => 0.6 + 0.4 * ((since - 0.58) / 1.2).clamp(0.0, 1.0),
    }
}

/// How solid and how large what has just opened is.
fn entrance(since: f32) -> (f32, f32) {
    let left = 1.0 - (since / 0.22).clamp(0.0, 1.0);
    let e = 1.0 - left * left * left;
    (e, 0.96 + 0.04 * e)
}

/// How solid what has just changed, or answers a key, is.
fn flash(since: f32) -> f32 {
    0.2 + 0.8 * (since / 0.45).clamp(0.0, 1.0)
}

fn fade(game: &Game, widget: Handle, opacity: f32) {
    if let Some(widget) = game.resolve(widget) {
        game.change(widget, "SetRenderOpacity", &[Value::Float(f64::from(opacity))]);
    }
}

fn scale(game: &Game, widget: Handle, by: f32) {
    if let Some(widget) = game.resolve(widget) {
        game.change(widget, "SetRenderScale", &[Value::Vec2(by, by)]);
    }
}

/// A widget and its slot on a canvas.
#[derive(Clone, Copy)]
pub struct Part {
    pub widget: Handle,
    pub slot: Handle,
    /// How many times its size it is given, and then drawn smaller: a nine-sliced picture keeps its edges as many
    /// units as they are pixels, so one twice as sharp is laid out twice as big.
    over: f32,
}

impl Part {
    pub(crate) fn fade(&self, game: &Game, opacity: f32) {
        if let Some(widget) = game.resolve(self.widget) {
            game.change(widget, "SetRenderOpacity", &[Value::Float(f64::from(opacity))]);
        }
    }

    /// Scaled about its top left corner.
    pub(crate) fn grow(&self, game: &Game, by: f32) {
        if let Some(widget) = game.resolve(self.widget) {
            game.change(widget, "SetRenderTransformPivot", &[Value::Vec2(0.0, 0.0)]);
            game.change(widget, "SetRenderScale", &[Value::Vec2(by, by)]);
        }
    }

    /// A plate's colour, in linear light.
    pub(crate) fn paint(&self, game: &Game, colour: [f32; 4]) {
        if let Some(widget) = game.resolve(self.widget) {
            game.change(widget, "SetBrushColor", &[Value::Vec4(colour)]);
        }
    }

    /// An image's picture.
    pub(crate) fn picture<'e>(&self, game: &'e Game, texture: Obj<'e>) {
        if let Some(widget) = game.resolve(self.widget) {
            game.change(widget, "SetBrushFromTexture", &[Value::Obj(texture), Value::Bool(false)]);
        }
    }

    pub(crate) fn place(&self, game: &Game, (x, y, w, h): Rect) {
        if let Some(slot) = game.resolve(self.slot) {
            game.change(slot, "SetPosition", &[Value::Vec2(x, y)]);
            game.change(slot, "SetSize", &[Value::Vec2(w * self.over, h * self.over)]);
        }
    }

    pub(crate) fn show(&self, game: &Game, show: bool) {
        if let Some(widget) = game.resolve(self.widget) {
            widgets::shown(game, widget, if show { widgets::SELF_HIT_TEST_INVISIBLE } else { widgets::COLLAPSED });
        }
    }
}

/// A line of words, set only when it changes.
pub struct Words {
    pub part: Part,
    said: String,
}

impl Words {
    /// Cut off by its box.
    pub(crate) fn cut(&self, game: &Game) {
        if let Some(text) = game.resolve(self.part.widget) {
            let _ = game.call(text, "SetClipping", &[Value::Int(1)]); // ClipToBounds
        }
    }

    pub(crate) fn wrap(&self, game: &Game) {
        wrap(game, self, false);
    }

    pub(crate) fn fade(&self, game: &Game, opacity: f32) {
        self.part.fade(game, opacity);
    }

    pub(crate) fn at(&self, game: &Game, (x, y): (f32, f32)) {
        if let Some(slot) = game.resolve(self.part.slot) {
            game.change(slot, "SetPosition", &[Value::Vec2(x, y)]);
        }
    }

    pub(crate) fn justify(&self, game: &Game, side: i64) {
        if let Some(text) = game.resolve(self.part.widget) {
            let _ = game.call(text, "SetJustification", &[Value::Int(side)]);
        }
    }

    pub(crate) fn outline(&self, game: &Game, rgb: u32) {
        if let Some(text) = game.resolve(self.part.widget) {
            let _ = game.set(text, "Font.OutlineSettings.OutlineSize", Value::Int(2));
            let _ = game.set(text, "Font.OutlineSettings.OutlineColor", Value::Vec4(linear(rgb, 1.0)));
        }
    }

    /// The game's plain face with a shadow, sized by what it says and held by `align` of itself.
    pub(crate) fn plain(&mut self, game: &Game, colour: [f32; 4], (ax, ay): (f32, f32)) {
        if let (Some(text), Some(slot)) = (game.resolve(self.part.widget), game.resolve(self.part.slot)) {
            let _ = game.set(text, "ColorAndOpacity.SpecifiedColor", Value::Vec4(colour));
            let _ = game.call(text, "SetShadowOffset", &[Value::Vec2(1.0, 1.0)]);
            let _ = game.call(text, "SetShadowColorAndOpacity", &[Value::Vec4([0.0, 0.0, 0.0, 0.9])]);
            let _ = game.call(slot, "SetAutoSize", &[Value::Bool(true)]);
            let _ = game.call(slot, "SetAlignment", &[Value::Vec2(ax, ay)]);
        }
    }
    /// True when the words are new.
    pub(crate) fn say(&mut self, game: &Game, text: &str) -> bool {
        if self.said != text {
            if let Some(widget) = game.resolve(self.part.widget) {
                game.change(widget, "SetText", &[Value::Str(text.to_string())]);
                self.said = text.to_string();
                self.part.show(game, !text.is_empty());
                return true;
            }
        }
        false
    }
}

/// One picture on the map, hidden until it has somewhere to be.
pub struct Icon {
    pub image: Handle,
    slot: Handle,
    size: f32,
    on: bool,
}

impl Icon {
    pub fn put(&mut self, game: &Game, at: Option<(f32, f32)>) {
        let (Some(image), Some(slot)) = (game.resolve(self.image), game.resolve(self.slot)) else { return };
        if self.on != at.is_some() {
            self.on = at.is_some();
            widgets::shown(game, image, if self.on { widgets::SELF_HIT_TEST_INVISIBLE } else { widgets::COLLAPSED });
        }
        if let Some((x, y)) = at {
            game.change(slot, "SetPosition", &[Value::Vec2(x - self.size / 2.0, y - self.size / 2.0)]);
        }
    }
}

/// Puts the pictures on the spots given, hiding those left over.
pub fn put_all(game: &Game, icons: &mut [Icon], mut spots: impl Iterator<Item = (f32, f32)>) {
    for icon in icons {
        icon.put(game, spots.next());
    }
}

/// A task on the full view.
#[derive(Debug, PartialEq, Default, Clone)]
pub struct Job {
    pub title: String,
    pub count: String,
    pub detail: String,
    pub followed: bool,
    /// What to do, without the place's name, and whether it can be done in this sector: the minimal map's list.
    pub summary: String,
    pub near: bool,
}

struct Card {
    plain: Part,
    lit: Part,
    hover: Part,
    down: Part,
    ready: Part,
    /// The lamp beside the job followed, the same unlit beneath it, and the dark one beside the others.
    cold: Part,
    lamp: Part,
    out: Part,
    title: Words,
    count: Words,
    detail: Words,
}

/// What the words under the map (and beside the full view) say.
#[derive(Default)]
pub struct Said {
    pub title: String,
    pub far: String,
    pub step: String,
    /// The followed task's next step alone.
    pub now: String,
    pub gate: String,
    pub place: String,
    pub jobs: Vec<Job>,
    /// The followed task's progress and need.
    pub count: (i64, i64),
}

/// Where the parts sit, small or full.
struct Layout {
    panel: Rect,
    map: (f32, f32, f32),
    title: Rect,
    bars: Rect,
    far: Rect,
    step: Rect,
    gate: Rect,
    cards: (f32, f32, f32),
}

fn small(look: Look, text: f32) -> Layout {
    let (x, y, w) = (AT.0, AT.1, MINI);
    let under = y + w + 8.0;
    let none = (0.0, 0.0, 0.0, 0.0);
    let mut l = Layout {
        panel: (x - 8.0, y - 8.0, w + 16.0, w + 16.0 + text),
        map: (x, y, w),
        title: (x, under, w, 26.0),
        bars: (x, under + 30.0, w, 6.0),
        far: (x, under + 38.0, 70.0, 36.0),
        step: (x, under + 46.0, w, text - 46.0),
        gate: none,
        cards: (0.0, 0.0, 0.0),
    };
    match look {
        Look::Hull => {}
        // the chart's distance and gate sit in a dark band along its foot
        Look::Chart => {
            l.step = (x, under + 28.0, w, text - 58.0);
            l.far = (x, under + text - 24.0, 130.0, 24.0);
            l.gate = (x + w - 120.0, under + text - 24.0, 120.0, 24.0);
        }
        // the scope's words are on a card under the instrument, centred
        Look::Scope => {
            l.panel = (x + 5.0, under + 2.0, w - 10.0, text);
            l.far = (x, under + 8.0, w, 32.0);
            l.title = (x, under + 40.0, w, 26.0);
            l.step = (x + 10.0, under + 68.0, w - 20.0, text - 70.0);
        }
    }
    l
}

/// How tall the words under the small map are, for a step this tall.
fn text_height(look: Look, step: f32) -> f32 {
    let over = match look {
        Look::Hull => 54.0,
        Look::Chart => 62.0,
        Look::Scope => 82.0,
    };
    (step.ceil() + over).max(TEXT)
}

/// Where the full view's panel sits in a window of this many UI units.
pub fn frame(window: (f32, f32)) -> mapfull::Place {
    let height = window.1 - 2.0 * MARGIN;
    let side = (window.0 - 2.0 * MARGIN - COLUMN - 56.0).min(height - 40.0);
    mapfull::Place { x: (window.0 - side - COLUMN - 56.0) / 2.0, y: MARGIN, side }
}

/// The full view in a window of this many UI units.
fn full(window: (f32, f32)) -> Layout {
    let at = frame(window);
    let text = at.x + at.side + 38.0;
    let none = (0.0, 0.0, 0.0, 0.0);
    Layout {
        panel: (at.x, at.y, at.side + COLUMN + 56.0, at.side + 40.0),
        map: at.map(),
        title: none,
        bars: none,
        far: none,
        step: none,
        gate: none,
        cards: (text, at.y + 110.0, COLUMN),
    }
}

pub struct Ui {
    pub look: Look,
    /// The hull plate's light it was built with.
    pub light: &'static str,
    pub big: bool,
    pub side: f32,
    window: (f32, f32),
    /// Screen pixels to a UI unit.
    pub dpi: f32,
    pub shown: bool,
    pub text_height: f32,
    pub host: Handle,
    tree: Handle,
    root: Handle,
    panel: Part,
    screen: Part,
    glass: Part,
    bezel: Option<Part>,
    back: Part,
    /// The canvas the plan and its pictures are on, cut to the map's square.
    map: Part,
    squares: Part,
    frame: Option<Part>,
    strip: Option<Part>,
    stripe: Option<Part>,
    title: Words,
    far: Words,
    step: Words,
    gate: Words,
    bars: Vec<Part>,
    bars_shown: (i64, i64),
    cards: Vec<Card>,
    /// The card under the pointer that a click would follow, and whether the button is held.
    pub pointed: Option<(usize, bool)>,
    /// The minimal small map's own parts, when that is the style.
    pub mini: Option<Mini>,
    /// The plan on the map's own canvas, and the scope's strips of it: a canvas and the plan inside, each.
    plan: Part,
    strips: Vec<(Part, Part)>,
    plan_on: (bool, bool),
    pub arrow: Icon,
    pub target: Icon,
    pub cone: Icon,
    pub rings: Vec<Icon>,
    pub gates: Vec<Icon>,
    pub kills: Vec<Icon>,
    pub drops: Vec<Icon>,
    pub crew: Vec<Icon>,
    pub doors: Vec<Icon>,
    /// Station names on the full view of space.
    pub labels: Vec<(Handle, Handle)>,
    pub labelled: Vec<String>,
    /// An unseen button over the screen: while the mouse is the map's, a click lands on it and not on your gun.
    pub catcher: Option<Handle>,
    /// Each plan's texture, and which one is on the map.
    pub textures: HashMap<String, Handle>,
    pub on_map: String,
    /// The player's own: how large the small map is, and how solid the map.
    pub size: f32,
    pub solid: f32,
    ping: Icon,
    sweep: Option<Part>,
    /// The scope's line from lamp to lamp, and the light on it where the followed job is.
    wire: Option<(Part, Part)>,
    pub full: Full,
    born: Instant,
    /// What has happened since the last frame, and when it did.
    opening: bool,
    changing: bool,
    pressing: bool,
    opened: f32,
    changed: f32,
    pressed: f32,
    urgent: bool,
}

/// `child` on a canvas, at a spot and a size.
fn placed<'e>(game: &'e Game, parent: Obj<'e>, child: Obj<'e>, (x, y, w, h): Rect) -> Option<Obj<'e>> {
    let slot = widgets::add(game, parent, "AddChildToCanvas", child)?;
    game.change(slot, "SetPosition", &[Value::Vec2(x, y)]);
    game.change(slot, "SetSize", &[Value::Vec2(w, h)]);
    Some(slot)
}

pub fn import<'e>(game: &'e Game, context: Obj<'e>, file: &Path) -> Option<Obj<'e>> {
    let textures = game.find("/Script/Engine.Default__KismetRenderingLibrary")?;
    let path = Value::Str(file.to_string_lossy().into_owned());
    widgets::ask(game, textures, "ImportFileAsTexture2D", &[Value::Obj(context), path])
}

/// An asset of the game's, loaded if it is not yet.
fn asset<'e>(game: &'e Game, path: &str) -> Option<Obj<'e>> {
    game.find(path).or_else(|| {
        let system = game.find("/Script/Engine.Default__KismetSystemLibrary")?;
        widgets::ask(game, system, "LoadAsset_Blocking", &[Value::Str(path.into())])
    })
}

pub(crate) struct Maker<'a, 'e> {
    pub(crate) game: &'e Game,
    context: Obj<'e>,
    tree: Obj<'e>,
    pub(crate) root: &'a Path,
    bridge: &'a Path,
    pub(crate) look: Look,
    font: Option<Obj<'e>>,
}

impl<'e> Maker<'_, 'e> {
    fn keep(&self, widget: Obj<'e>, slot: Obj<'e>) -> Option<Part> {
        Some(Part { widget: self.game.keep(widget)?, slot: self.game.keep(slot)?, over: 1.0 })
    }

    pub(crate) fn widget(&self, class: &str) -> Option<Obj<'e>> {
        widgets::spawn(self.game, class, self.tree)
    }

    fn catcher(&self, on: Obj<'e>) -> Option<Handle> {
        let button = self.widget("/Script/UMG.Button")?;
        let _ = self.game.call(button, "SetBackgroundColor", &[Value::Vec4([0.0; 4])]);
        placed(self.game, on, button, (-4000.0, -4000.0, 12000.0, 10000.0))?;
        widgets::shown(self.game, button, widgets::COLLAPSED);
        self.game.keep(button)
    }

    /// A flat box of one colour.
    pub(crate) fn plate(&self, on: Obj<'e>, rgb: u32, at: Rect) -> Option<Part> {
        let border = self.widget("/Script/UMG.Border")?;
        self.game.change(border, "SetBrushColor", &[Value::Vec4(linear(rgb, 1.0))]);
        widgets::shown(self.game, border, widgets::HIT_TEST_INVISIBLE);
        let slot = placed(self.game, on, border, at)?;
        self.keep(border, slot)
    }

    /// A picture of a file, tinted.
    pub(crate) fn image(&self, on: Obj<'e>, file: &Path, tint: [f32; 4], at: Rect) -> Option<Part> {
        let image = self.widget("/Script/UMG.Image")?;
        if let Some(texture) = import(self.game, self.context, file) {
            let _ = self.game.call(image, "SetBrushFromTexture", &[Value::Obj(texture), Value::Bool(false)]);
        }
        self.game.change(image, "SetColorAndOpacity", &[Value::Vec4(tint)]);
        widgets::shown(self.game, image, widgets::HIT_TEST_INVISIBLE);
        let slot = placed(self.game, on, image, at)?;
        self.keep(image, slot)
    }

    /// A canvas of its own; `cut` keeps what is in it inside its box.
    pub(crate) fn clip(&self, on: Obj<'e>, at: Rect, cut: bool) -> Option<(Part, Obj<'e>)> {
        let canvas = self.widget("/Script/UMG.CanvasPanel")?;
        if cut {
            let _ = self.game.call(canvas, "SetClipping", &[Value::Int(1)]); // ClipToBounds
        }
        let slot = placed(self.game, on, canvas, at)?;
        Some((self.keep(canvas, slot)?, canvas))
    }

    /// An image with no picture yet.
    pub(crate) fn blank(&self, on: Obj<'e>) -> Option<Part> {
        let image = self.widget("/Script/UMG.Image")?;
        widgets::shown(self.game, image, widgets::COLLAPSED);
        let slot = placed(self.game, on, image, (0.0, 0.0, 0.0, 0.0))?;
        self.keep(image, slot)
    }

    fn art_file(&self, piece: &str) -> std::path::PathBuf {
        self.root.join("assets/maplook").join(self.look.name()).join(format!("{piece}.png"))
    }

    /// A piece of the look's art, as it is.
    pub(crate) fn art(&self, on: Obj<'e>, piece: &str, at: Rect) -> Option<Part> {
        self.image(on, &self.art_file(piece), [1.0; 4], at)
    }

    /// One whose edges stay their size whatever the piece is stretched to: nine-sliced.
    pub(crate) fn sliced(&self, on: Obj<'e>, piece: &str, at: Rect) -> Option<Part> {
        self.sliced_of(on, piece, self.texture(piece)?, at)
    }

    /// A piece of the look's art, read from its file.
    pub(crate) fn texture(&self, piece: &str) -> Option<Obj<'e>> {
        import(self.game, self.context, &self.art_file(piece))
    }

    /// `sliced` with the picture already read: many of one piece share it.
    pub(crate) fn sliced_of(&self, on: Obj<'e>, piece: &str, texture: Obj<'e>, at: Rect) -> Option<Part> {
        let image = self.widget("/Script/UMG.Image")?;
        let size = maplook::ART.iter().find(|a| a.0 == piece).map(|a| (a.1 as f32, a.2 as f32))?;
        let _ = self.game.set(image, "Brush.DrawAs", Value::Int(1)); // Box
        let _ = self.game.set(image, "Brush.Margin", Value::Vec4([SLICE; 4]));
        let _ = self.game.set(image, "Brush.ImageSize", Value::Vec2(size.0, size.1));
        let _ = self.game.call(image, "SetBrushFromTexture", &[Value::Obj(texture), Value::Bool(false)]);
        self.game.change(image, "SetRenderTransformPivot", &[Value::Vec2(0.0, 0.0)]);
        self.game.change(image, "SetRenderScale", &[Value::Vec2(1.0 / maplook::SHARP as f32, 1.0 / maplook::SHARP as f32)]);
        let slot = placed(self.game, on, image, at)?;
        widgets::shown(self.game, image, widgets::HIT_TEST_INVISIBLE);
        let part = Part { over: maplook::SHARP as f32, ..self.keep(image, slot)? };
        part.place(self.game, at);
        Some(part)
    }

    /// A picture longer than it is ever shown, in a box that cuts it off: stretched to fit, a stripe slants wrong and
    /// squares grow.
    pub(crate) fn ruled(&self, on: Obj<'e>, name: &str, drawn: maplook::Picture, at: Rect) -> Option<Part> {
        let file = self.bridge.join("map_art").join(self.look.name()).join(name);
        drawn.save(&file)?;
        let cut = self.widget("/Script/UMG.CanvasPanel")?;
        let _ = self.game.call(cut, "SetClipping", &[Value::Int(1)]); // ClipToBounds
        let slot = placed(self.game, on, cut, at)?;
        self.image(cut, &file, [1.0; 4], (0.0, 0.0, drawn.width as f32, drawn.height as f32))?;
        self.keep(cut, slot)
    }

    /// White words to go inside a button: justified in the middle, and coloured by the button.
    pub(crate) fn label(&self, size: i64, face: &str, say: &str) -> Option<Obj<'e>> {
        let text = self.widget("/Script/UMG.TextBlock")?;
        if let Some(font) = self.font {
            let _ = self.game.set(text, "Font.FontObject", Value::Obj(font));
            let _ = self.game.set(text, "Font.TypefaceFontName", Value::Str(format!("BarlowSemiCondensed-{face}")));
        }
        let _ = self.game.set(text, "Font.Size", Value::Int(size));
        let _ = self.game.call(text, "SetText", &[Value::Str(say.to_string())]);
        let _ = self.game.call(text, "SetJustification", &[Value::Int(1)]);
        Some(text)
    }

    /// Words in the game's condensed Barlow; `face` is its weight.
    pub(crate) fn words(&self, on: Obj<'e>, size: i64, face: &str, rgb: u32, at: Rect) -> Option<Words> {
        let text = self.widget("/Script/UMG.TextBlock")?;
        if let Some(font) = self.font {
            let _ = self.game.set(text, "Font.FontObject", Value::Obj(font));
            let _ = self.game.set(text, "Font.TypefaceFontName", Value::Str(format!("BarlowSemiCondensed-{face}")));
        }
        let _ = self.game.set(text, "Font.Size", Value::Int(size));
        let _ = self.game.set(text, "ColorAndOpacity.SpecifiedColor", Value::Vec4(linear(rgb, 1.0)));
        let slot = placed(self.game, on, text, at)?;
        widgets::shown(self.game, text, widgets::COLLAPSED);
        Some(Words { part: self.keep(text, slot)?, said: String::new() })
    }
}

fn wrap(game: &Game, words: &Words, centred: bool) {
    if let Some(text) = game.resolve(words.part.widget) {
        let _ = game.call(text, "SetAutoWrapText", &[Value::Bool(true)]);
        if centred {
            let _ = game.call(text, "SetJustification", &[Value::Int(1)]);
        }
    }
}

impl<'e> Maker<'static, 'e> {
    /// A widget of our own over the game's, and what makes things on its canvas.
    pub(crate) fn host<'a>(game: &'e Game, mine: Obj<'e>, root: &'a Path, bridge: &'a Path, look: Look) -> Option<(Obj<'e>, Maker<'a, 'e>, Obj<'e>)> {
        let player = widgets::local_player(game, mine)?;
        let class = game.find(HOST).or_else(|| {
            let system = game.find("/Script/Engine.Default__KismetSystemLibrary")?;
            widgets::ask(game, system, "LoadClassAsset_Blocking", &[Value::Str(HOST.into())])
        })?;
        game.redraw();
        let host = widgets::create(game, player, class)?;
        let tree = widgets::object(game, host, "WidgetTree")?;
        let canvas = widgets::object(game, tree, "RootWidget")?;
        let _ = game.call(canvas, "ClearChildren", &[]);
        Some((host, Maker { game, context: mine, tree, root, bridge, look, font: asset(game, FONT) }, canvas))
    }
}

impl Ui {
    pub fn build(game: &Game, mine: Obj<'_>, root: &Path, bridge: &Path, look: Look, light: &'static str, minimal: bool) -> Option<Ui> {
        let player = widgets::local_player(game, mine)?;
        let class = game.find(HOST).or_else(|| {
            let system = game.find("/Script/Engine.Default__KismetSystemLibrary")?;
            widgets::ask(game, system, "LoadClassAsset_Blocking", &[Value::Str(HOST.into())])
        })?;
        game.redraw();
        let host = widgets::create(game, player, class)?;
        let tree = widgets::object(game, host, "WidgetTree")?;
        let canvas = widgets::object(game, tree, "RootWidget")?;
        let _ = game.call(canvas, "ClearChildren", &[]);
        let make = Maker { game, context: mine, tree, root, bridge, look, font: asset(game, FONT) };
        let c = palette(look);
        let scope = look == Look::Scope;
        let at = small(look, TEXT);
        let (x, y, w) = at.map;
        let padded = |(x, y, w, h): Rect| (x - PAD, y - PAD, w + 2.0 * PAD, h + 2.0 * PAD);
        let instrument = (x - 16.0, y - 16.0, w + 32.0, w + 32.0);

        // from the back to the front
        let catcher = make.catcher(canvas);
        let screen = make.sliced(canvas, "screen", padded(at.panel))?;
        let panel = make.sliced(canvas, "panel", padded(at.panel))?;
        let stripe = match look {
            Look::Hull => make.ruled(canvas, "stripe.png", maplook::stripe(LONG), (at.panel.0, at.panel.1, at.panel.2, 7.0)),
            _ => None,
        };
        let strip = match look {
            Look::Chart => make.plate(canvas, c.wall, (x - 8.0, at.far.1, w + 16.0, 24.0)),
            _ => None,
        };
        let frame = match look {
            Look::Chart => make.plate(canvas, c.wall, (x - 2.0, y - 2.0, w + 4.0, w + 4.0)),
            _ => None,
        };
        let back = make.plate(canvas, c.glass, (x, y, w, w))?;
        let ruling = match look {
            Look::Hull => 0x2a211e,
            Look::Chart => 0x8f8568,
            Look::Scope => 0x1d3a2e,
        };
        let squares = make.ruled(canvas, "grid.png", maplook::grid(LONG, ruling), (x, y, w, w))?;
        let glass = make.art(canvas, "glass", (x, y, w, w))?;
        let shade = match minimal {
            true => Some(Mini::under(&make, canvas)?),
            false => None,
        };
        let (window_side, circle) = if minimal { (mapmini::SIDE, mapmini::CIRCLE) } else { (w, WINDOW_RADIUS) };

        // the scope's plan in strips, each as wide as the circle is there
        let mut strips = Vec::new();
        if scope {
            let each = 2.0 * circle / STRIPS as f32;
            for i in 0..STRIPS {
                let top = -circle + each * i as f32;
                let near = if top * (top + each) <= 0.0 { 0.0 } else { top.abs().min((top + each).abs()) };
                let half = (circle * circle - near * near).sqrt();
                let cut = make.widget("/Script/UMG.CanvasPanel")?;
                let _ = game.call(cut, "SetClipping", &[Value::Int(1)]);
                let rect = (x + window_side / 2.0 - half, y + window_side / 2.0 + top, 2.0 * half, each + 0.5);
                let slot = placed(game, canvas, cut, rect)?;
                let image = make.widget("/Script/UMG.Image")?;
                let image_slot = placed(game, cut, image, (0.0, 0.0, w, w))?;
                widgets::shown(game, image, widgets::COLLAPSED);
                strips.push((make.keep(cut, slot)?, make.keep(image, image_slot)?));
            }
        }

        let map = make.widget("/Script/UMG.CanvasPanel")?;
        let _ = game.call(map, "SetClipping", &[Value::Int(1)]);
        let map_slot = placed(game, canvas, map, (x, y, w, w))?;
        let map_part = make.keep(map, map_slot)?;
        let plan_image = make.widget("/Script/UMG.Image")?;
        let plan_slot = placed(game, map, plan_image, (0.0, 0.0, w, w))?;
        widgets::shown(game, plan_image, widgets::COLLAPSED);
        let plan = make.keep(plan_image, plan_slot)?;
        let floorings = Full::floorings(&make, map)?;

        // pictures on the map, in the order they cover each other
        let icon = |file: std::path::PathBuf, size: f32, tint: [f32; 4]| {
            let part = make.image(map, &file, tint, (0.0, 0.0, size, size))?;
            part.show(game, false);
            Some(Icon { image: part.widget, slot: part.slot, size, on: false })
        };
        let plain = |name: &str| root.join("assets/minimap").join(name);
        let pool = |count: usize, name: &str, size: f32, rgb: u32| -> Option<Vec<Icon>> {
            (0..count).map(|_| icon(plain(name), size, linear(rgb, 1.0))).collect()
        };
        let cone = icon(make.art_file("cone"), 140.0, [1.0; 4])?;
        let ping = icon(make.art_file("ping"), 48.0, [1.0; 4])?;
        let rings = pool(8, "station.png", 20.0, c.wall)?;
        let gates = pool(2, "gate.png", 22.0, c.crew)?;
        let doors = pool(16, "lock.png", 13.0, c.door)?;
        let kills: Vec<Icon> = (0..40).map(|_| icon(make.art_file("kill"), 16.0, [1.0; 4])).collect::<Option<_>>()?;
        let drops: Vec<Icon> = (0..20).map(|_| icon(make.art_file("drop"), 18.0, [1.0; 4])).collect::<Option<_>>()?;
        let crew: Vec<Icon> = (0..4).map(|_| icon(make.art_file("crew"), 13.0, [1.0; 4])).collect::<Option<_>>()?;
        let target = icon(make.art_file("goal"), 36.0, [1.0; 4])?;
        let arrow = icon(make.art_file("me"), 26.0, [1.0; 4])?;

        let sweep = match look {
            Look::Scope => make.art(canvas, "sweep", (x + w / 2.0 - WINDOW_RADIUS, y + w / 2.0 - WINDOW_RADIUS, 2.0 * WINDOW_RADIUS, 2.0 * WINDOW_RADIUS)),
            _ => None,
        };
        let bezel = match look {
            Look::Scope => make.art(canvas, "bezel", instrument),
            _ => None,
        };
        let mini = match shade {
            Some(shade) => Some(Mini::build(&make, canvas, shade)?),
            None => None,
        };
        // names that size themselves, on the map
        let note = |size: i64| {
            let words = make.words(map, size, "SemiBold", c.text, (0.0, 0.0, 0.0, 0.0))?;
            let slot = game.resolve(words.part.slot)?;
            let _ = game.call(slot, "SetAutoSize", &[Value::Bool(true)]);
            Some((words.part.widget, words.part.slot))
        };
        let labels: Vec<(Handle, Handle)> = (0..8).map(|_| note(12)).collect::<Option<_>>()?;

        let far_colour = match look {
            Look::Hull => c.accent,
            Look::Chart => c.floor,
            Look::Scope => c.crew,
        };
        let nowhere = (0.0, 0.0, 0.0, 0.0);
        let title = make.words(canvas, if scope { 17 } else { 18 }, "Bold", c.text, at.title)?;
        let far = make.words(canvas, if look == Look::Chart { 14 } else { 22 }, "Bold", far_colour, at.far)?;
        let step = make.words(canvas, 13, "Medium", c.dim, at.step)?;
        wrap(game, &step, scope);
        let gate = make.words(canvas, 14, "SemiBold", c.floor, nowhere)?;
        if scope {
            for words in [&title, &far] {
                if let Some(text) = game.resolve(words.part.widget) {
                    let _ = game.call(text, "SetJustification", &[Value::Int(1)]);
                }
            }
        }
        let bars: Vec<Part> = (0..BARS)
            .map(|_| {
                let bar = make.plate(canvas, 0x46332e, nowhere)?;
                bar.show(game, false);
                Some(bar)
            })
            .collect::<Option<_>>()?;
        let mut backs = Vec::new();
        for _ in 0..CARDS {
            let plain_card = make.sliced(canvas, "card", nowhere)?;
            let lit = make.sliced(canvas, "card_on", nowhere)?;
            plain_card.show(game, false);
            lit.show(game, false);
            let hover = make.sliced(canvas, "card_hover", nowhere)?;
            let down = make.sliced(canvas, "card_down", nowhere)?;
            hover.show(game, false);
            down.show(game, false);
            backs.push((plain_card, lit, hover, down));
        }
        let wire = match look {
            Look::Scope => Some((make.art(canvas, "wire", nowhere)?, make.art(canvas, "wire_lit", nowhere)?)),
            _ => None,
        };
        if let Some((line, light)) = &wire {
            line.show(game, false);
            light.show(game, false);
        }
        let mut cards = Vec::new();
        for (plain_card, lit, hover, down) in backs {
            let title = make.words(canvas, 15, "SemiBold", c.text, nowhere)?;
            let count = make.words(canvas, 15, "SemiBold", c.text, nowhere)?;
            let detail = make.words(canvas, 12, "Medium", c.dim, nowhere)?;
            // the light unlit under the light lit: only the glow flickers, the glass and metal stay
            let (unlit, lit_piece) = if look == Look::Hull { (format!("{light}_off"), light) } else { ("led_off".to_string(), "led") };
            let cold = make.art(canvas, &unlit, nowhere)?;
            let lamp = make.art(canvas, lit_piece, nowhere)?;
            let out = make.art(canvas, "led_off", nowhere)?;
            cold.show(game, false);
            lamp.show(game, false);
            out.show(game, false);
            // the light it would get, not yet lit: the hull's is the unlit tube above
            let ready = make.art(canvas, "led_hover", nowhere)?;
            ready.show(game, false);
            cards.push(Card { hover, down, ready, plain: plain_card, lit, cold, lamp, out, title, count, detail });
        }
        let holder = (game.keep(mine)?, game.keep(tree)?, game.keep(canvas)?);
        let full = Full::build(&make, canvas, floorings, holder)?;

        // the window in UI units
        let layout = game.find("/Script/UMG.Default__WidgetLayoutLibrary");
        let ask = |function: &str| layout.and_then(|l| game.call(l, function, &[Value::Obj(mine)]).ok());
        let (window, dpi) = match (ask("GetViewportSize"), ask("GetViewportScale")) {
            (Some(Value::Vec2(w, h)), Some(Value::Float(scale))) if scale > 0.0 => ((w / scale as f32, h / scale as f32), scale as f32),
            _ => ((1920.0, 1080.0), 1.0),
        };
        // below the game's own widgets, so the inventory and Esc menu cover it
        let _ = game.call(host, "AddToViewport", &[Value::Int(-1)]);
        widgets::shown(game, host, widgets::COLLAPSED);
        let mut ui = Ui {
            look,
            light,
            big: false,
            side: MINI,
            window,
            dpi,
            shown: false,
            text_height: TEXT,
            catcher,
            host: game.keep(host)?,
            tree: game.keep(tree)?,
            root: game.keep(canvas)?,
            panel,
            screen,
            glass,
            bezel,
            back,
            map: map_part,
            squares,
            frame,
            strip,
            stripe,
            title,
            far,
            step,
            gate,
            bars,
            bars_shown: (-1, -1),
            cards,
            pointed: None,
            mini,
            plan,
            strips,
            plan_on: (false, false),
            arrow,
            target,
            cone,
            rings,
            gates,
            kills,
            drops,
            crew,
            doors,
            labelled: vec![String::new(); labels.len()],
            labels,
            textures: HashMap::new(),
            on_map: String::new(),
            size: 1.0,
            solid: 1.0,
            ping,
            sweep,
            wire,
            full,
            born: Instant::now(),
            opening: true,
            changing: false,
            pressing: false,
            opened: 0.0,
            changed: -9.0,
            pressed: -9.0,
            urgent: false,
        };
        ui.arrange(game, false);
        Some(ui)
    }
}

impl Ui {
    /// Everything to where it belongs, small or full.
    pub fn arrange(&mut self, game: &Game, big: bool) {
        // the other size opens: it does not jump there
        self.opening |= self.big != big;
        self.big = big;
        // the small map grows from its corner, the full view opens from the middle
        if let Some(root) = game.resolve(self.root) {
            let pivot = if big { 0.5 } else { 0.0 };
            game.change(root, "SetRenderTransformPivot", &[Value::Vec2(pivot, pivot)]);
        }
        let look = self.look;
        let at = if big { full(self.window) } else { small(look, TEXT) };
        let (x, y, side) = at.map;
        let minimal = self.mini.is_some() && !big;
        let side = if minimal { mapmini::SIDE } else { side };
        self.side = side;
        // fitted to its words again
        self.text_height = TEXT;
        self.bars_shown = (-1, -1);
        let (px, py, pw, ph) = at.panel;
        let around = (px - PAD, py - PAD, pw + 2.0 * PAD, ph + 2.0 * PAD);
        let scope = look == Look::Scope;
        self.screen.place(game, around);
        self.screen.show(game, big);
        self.panel.place(game, around);
        self.panel.show(game, !big);
        // the round window is the small map's: the full view is a square screen
        if let Some(bezel) = &self.bezel {
            bezel.show(game, !big);
        }
        self.back.place(game, (x, y, side, side));
        self.back.show(game, big || !scope);
        self.squares.place(game, (x, y, side, side));
        self.squares.show(game, !big && look == Look::Chart);
        self.glass.show(game, !big);
        self.map.place(game, (x, y, side, side));
        if let Some(frame) = &self.frame {
            frame.place(game, (x - 2.0, y - 2.0, side + 4.0, side + 4.0));
        }
        if let Some(stripe) = &self.stripe {
            stripe.place(game, (px, py, pw, 7.0));
        }
        if let Some(strip) = &self.strip {
            strip.place(game, (px, at.far.1, pw, 24.0));
            strip.show(game, false);
        }
        self.gate.part.place(game, at.gate);
        self.title.part.place(game, at.title);
        self.far.part.place(game, at.far);
        self.step.part.place(game, at.step);
        if !big {
            self.full.close(game);
        }
        self.step.part.show(game, !big && !self.step.said.is_empty());
        // on the full view the followed task's card says what these do
        self.title.part.show(game, !big && !self.title.said.is_empty());
        if let Some(sweep) = &self.sweep {
            sweep.show(game, !big);
        }
        if let Some((line, light)) = &self.wire {
            line.show(game, false);
            light.show(game, false);
        }
        // beside the words: the lamps' room, or the hull plate's bar with its glow laid over it
        let hull = look == Look::Hull;
        let from = if hull { 14.0 } else { 30.0 };
        let (cx, cy, width) = at.cards;
        for (i, card) in self.cards.iter_mut().enumerate() {
            let top = cy + (CARD.0 + CARD.1) * i as f32;
            card.plain.place(game, (cx, top, width, CARD.0));
            card.lit.place(game, (cx, top, width, CARD.0));
            card.hover.place(game, (cx, top, width, CARD.0));
            card.down.place(game, (cx, top, width, CARD.0));
            card.ready.place(game, (cx + 1.0, top + 6.0, 26.0, 26.0));
            let lamp = if hull { (cx - 11.0, top, 26.0, CARD.0) } else { (cx + 1.0, top + 6.0, 26.0, 26.0) };
            card.cold.place(game, lamp);
            card.lamp.place(game, lamp);
            card.out.place(game, (cx + 1.0, top + 6.0, 26.0, 26.0));
            card.title.part.place(game, (cx + from, top + 8.0, width - from - 76.0, 22.0));
            card.count.part.place(game, (cx + width - 62.0, top + 8.0, 56.0, 22.0));
            card.detail.part.place(game, (cx + from, top + 32.0, width - from - 10.0, 18.0));
            if !big {
                card.plain.show(game, false);
                card.lit.show(game, false);
                card.hover.show(game, false);
                card.down.show(game, false);
                card.ready.show(game, false);
                card.cold.show(game, false);
                card.lamp.show(game, false);
                card.out.show(game, false);
                for words in [&mut card.title, &mut card.count, &mut card.detail] {
                    words.say(game, "");
                }
            }
        }
    }

    pub fn say(&mut self, game: &Game, said: &Said) {
        if let Some(mini) = self.mini.as_mut() {
            mini.say(game, (!self.big).then_some(said));
            mini.window(game, !self.big);
            if !self.big {
                self.quiet(game);
                return;
            }
        }
        self.changing |= self.title.say(game, &said.title);
        // a gate that is nearly gone beats like a lamp
        let soon = said.gate.strip_prefix("Gate in 0:").and_then(|s| s.parse::<u32>().ok()).is_some_and(|s| s <= 30);
        self.urgent = soon;
        if self.big {
            self.title.part.show(game, false);
        }
        self.far.say(game, &said.far);
        // the full view is the map and the jobs: how far and when are the small map's
        self.far.part.show(game, !self.big && !said.far.is_empty());
        self.step.say(game, &said.step);
        self.step.part.show(game, !self.big && !said.step.is_empty());
        self.gate.say(game, &said.gate);
        self.gate.part.show(game, self.look == Look::Chart && !self.big && !said.gate.is_empty());
        if let Some(strip) = &self.strip {
            strip.show(game, !self.big && !(said.far.is_empty() && said.gate.is_empty()));
        }
        // beside the distance, or in its place when there is none
        if self.look == Look::Hull && !self.big {
            let at = small(self.look, self.text_height);
            let (x, y, w, h) = at.step;
            let in_from = if said.far.is_empty() { 0.0 } else { at.far.2 };
            self.step.part.place(game, (x + in_from, y, w - in_from, h));
        }
        self.show_bars(game, said.count);
        if self.big {
            if let Some((line, light)) = &self.wire {
                let (cx, cy, _) = full(self.window).cards;
                let jobs = said.jobs.len().min(CARDS);
                line.show(game, jobs > 0);
                if jobs > 0 {
                    line.place(game, (cx + 1.0, cy, 26.0, (CARD.0 + CARD.1) * jobs as f32 - CARD.1));
                }
                let followed = said.jobs.iter().take(CARDS).position(|j| j.followed);
                light.show(game, followed.is_some());
                if let Some(i) = followed {
                    light.place(game, (cx + 1.0, cy + (CARD.0 + CARD.1) * i as f32 - 13.0, 26.0, 64.0));
                }
            }
            for (i, card) in self.cards.iter_mut().enumerate() {
                let job = said.jobs.get(i);
                let over = self.pointed.filter(|p| p.0 == i && job.is_some_and(|j| !j.followed));
                card.plain.show(game, job.is_some_and(|j| !j.followed) && over.is_none());
                card.hover.show(game, over.is_some_and(|p| !p.1));
                card.down.show(game, over.is_some_and(|p| p.1));
                card.lit.show(game, job.is_some_and(|j| j.followed));
                // on the scope the followed job's light is on the wire itself
                let own_lamp = self.wire.is_none() && job.is_some_and(|j| j.followed);
                let tube = self.look == Look::Hull && over.is_some();
                card.cold.show(game, own_lamp || tube);
                card.ready.show(game, over.is_some() && self.look != Look::Hull);
                card.lamp.show(game, own_lamp);
                card.out.show(game, job.is_some_and(|j| !j.followed) && over.is_none());
                card.title.say(game, job.map_or("", |j| &j.title));
                card.count.say(game, job.map_or("", |j| &j.count));
                card.detail.say(game, job.map_or("", |j| &j.detail));
            }
        } else {
            self.fit(game);
        }
    }

    /// Everything round the minimal map's plan is not there.
    fn quiet(&mut self, game: &Game) {
        for part in [Some(&self.screen), Some(&self.panel), self.stripe.as_ref(), self.strip.as_ref(), Some(&self.squares), Some(&self.glass), self.bezel.as_ref(), self.sweep.as_ref()].into_iter().flatten() {
            part.show(game, false);
        }
        if let Some(frame) = &self.frame {
            frame.show(game, self.look == Look::Chart);
        }
        // the chart's window stays paper; the others have only the tint
        self.back.show(game, self.look == Look::Chart);
        for words in [&mut self.title, &mut self.far, &mut self.step, &mut self.gate] {
            words.say(game, "");
        }
        for bar in &self.bars {
            bar.show(game, false);
        }
    }

    /// A key was pressed, and the map says it heard.
    pub fn press(&mut self) {
        self.pressing = true;
    }

    /// Shown again: it opens.
    pub fn open(&mut self) {
        self.opening = true;
    }

    /// What moves, each frame.
    pub fn animate(&mut self, game: &Game, now: Instant) {
        let t = now.saturating_duration_since(self.born).as_secs_f32();
        for (flag, at) in [(&mut self.opening, &mut self.opened), (&mut self.changing, &mut self.changed), (&mut self.pressing, &mut self.pressed)] {
            if std::mem::take(flag) {
                *at = t;
            }
        }
        let (solid, size) = entrance(t - self.opened);
        fade(game, self.root, solid * self.solid);
        scale(game, self.root, if self.big { size } else { self.size });
        let (size, solid) = ping(t);
        scale(game, self.ping.image, size);
        fade(game, self.ping.image, solid);
        if let Some(sweep) = self.sweep.filter(|_| !self.big) {
            if let Some(sweep) = game.resolve(sweep.widget) {
                game.change(sweep, "SetRenderTransformAngle", &[Value::Float(f64::from((t * 80.0) % 360.0))]);
            }
        }
        let new = flash(t - self.changed);
        fade(game, self.title.part.widget, new);
        if self.big {
            for card in &self.cards {
                // switched on when the view opens and when another job takes the light
                let burn = ignite(t - self.opened.max(self.changed)) * if self.look == Look::Hull { flicker(t) } else { breathe(t) };
                fade(game, card.lamp.widget, burn);
            }
            if let Some((_, light)) = &self.wire {
                fade(game, light.widget, breathe(t));
            }
        }
        fade(game, self.gate.part.widget, if self.urgent { breathe(t * 2.0) } else { 1.0 });
    }

    /// The small panel grows to fit the wrapped step.
    fn fit(&mut self, game: &Game) {
        let Some(text) = game.resolve(self.step.part.widget) else { return };
        let Ok(Value::Vec2(_, wanted)) = game.call(text, "GetDesiredSize", &[]) else { return };
        let height = text_height(self.look, wanted);
        if height == self.text_height {
            return;
        }
        self.text_height = height;
        let at = small(self.look, height);
        let (px, py, pw, ph) = at.panel;
        self.panel.place(game, (px - PAD, py - PAD, pw + 2.0 * PAD, ph + 2.0 * PAD));
        let (x, y, _, h) = at.step;
        let in_from = if self.look == Look::Hull && !self.far.said.is_empty() { at.far.2 } else { 0.0 };
        self.step.part.place(game, (x + in_from, y, at.step.2 - in_from, h));
        if let Some(strip) = &self.strip {
            strip.place(game, (px, at.far.1, pw, 24.0));
        }
        self.far.part.place(game, at.far);
        self.gate.part.place(game, at.gate);
    }

    /// Where the full view's parts sit.
    pub fn place(&self) -> mapfull::Place {
        frame(self.window)
    }

    /// Where the small panel ends.
    pub fn bottom(&self) -> f32 {
        if let Some(mini) = self.mini.as_ref().filter(|_| !self.big) {
            return mini.end * self.size;
        }
        let at = small(self.look, self.text_height);
        (at.panel.1 + at.panel.3) * self.size
    }

    /// The hull plate's segments: one for each thing the task needs, lit for those done.
    fn show_bars(&mut self, game: &Game, (done, need): (i64, i64)) {
        let wanted = self.look == Look::Hull && !self.big && (2..=BARS as i64).contains(&need);
        let shown = if wanted { (done, need) } else { (0, 0) };
        if self.bars_shown == shown {
            return;
        }
        self.bars_shown = shown;
        let (x, y, width, height) = small(self.look, TEXT).bars;
        let each = width / shown.1.max(1) as f32;
        for (i, bar) in self.bars.iter().enumerate() {
            let used = (i as i64) < shown.1;
            bar.show(game, used);
            if used {
                let lit = if (i as i64) < shown.0 { 0xff8a24 } else { 0x46332e };
                if let Some(bar) = game.resolve(bar.widget) {
                    game.change(bar, "SetBrushColor", &[Value::Vec4(linear(lit, 1.0))]);
                }
                bar.place(game, (x + each * i as f32, y, each - 3.0, height));
            }
        }
    }

    /// The pictures of the plan: the whole one, and the scope's strips.
    fn plans(&self) -> impl Iterator<Item = &Part> {
        std::iter::once(&self.plan).chain(self.strips.iter().map(|s| &s.1))
    }

    /// The plan `key`'s picture from `file` onto every one of them. The game would free a texture nothing holds under
    /// the map, and painting it then crashes (issue #53): a collapsed picture of its own keeps it.
    pub fn brush(&mut self, game: &Game, context: Obj<'_>, key: &str, file: impl FnOnce() -> Option<std::path::PathBuf>) -> bool {
        if self.on_map == key {
            return true;
        }
        let texture = match self.textures.get(key).and_then(|t| game.resolve(*t)) {
            Some(texture) => texture,
            None => {
                let Some(texture) = file().and_then(|file| import(game, context, &file)) else { return false };
                let held = game.resolve(self.tree).and_then(|tree| widgets::spawn(game, "/Script/UMG.Image", tree));
                if let (Some(held), Some(root)) = (held, game.resolve(self.root)) {
                    let _ = game.call(held, "SetBrushFromTexture", &[Value::Obj(texture), Value::Bool(false)]);
                    widgets::shown(game, held, widgets::COLLAPSED);
                    widgets::add(game, root, "AddChildToCanvas", held);
                }
                if let Some(handle) = game.keep(texture) {
                    self.textures.insert(key.to_string(), handle);
                }
                texture
            }
        };
        for part in self.plans() {
            if let Some(image) = game.resolve(part.widget) {
                let _ = game.call(image, "SetBrushFromTexture", &[Value::Obj(texture), Value::Bool(false)]);
            }
        }
        self.on_map = key.to_string();
        true
    }

    /// The plan to its spot on the map, turned about the player; nothing for none. The scope's window shows it in
    /// its strips.
    pub fn put_ping(&mut self, game: &Game, at: Option<(f32, f32)>) {
        self.ping.put(game, at);
    }

    pub fn put_plan(&mut self, game: &Game, drawn: Option<Turned>) {
        let round = self.look == Look::Scope && !self.big;
        let on = (drawn.is_some() && !round, drawn.is_some() && round);
        if self.plan_on != on {
            self.plan_on = on;
            self.plan.show(game, on.0);
            for (_, image) in &self.strips {
                image.show(game, on.1);
            }
        }
        let Some((position, size, pivot, angle)) = drawn else { return };
        let turn = |part: &Part, (x, y): (f32, f32)| {
            part.place(game, (x, y, size.0, size.1));
            if let Some(image) = game.resolve(part.widget) {
                game.change(image, "SetRenderTransformPivot", &[Value::Vec2(pivot.0, pivot.1)]);
                game.change(image, "SetRenderTransformAngle", &[Value::Float(f64::from(angle))]);
            }
        };
        if !round {
            turn(&self.plan, position);
            return;
        }
        let (side, circle) = if self.mini.is_some() { (mapmini::SIDE, mapmini::CIRCLE) } else { (MINI, WINDOW_RADIUS) };
        let middle = (AT.0 + side / 2.0, AT.1 + side / 2.0);
        let each = 2.0 * circle / STRIPS as f32;
        for (i, (_, image)) in self.strips.iter().enumerate() {
            let top = -circle + each * i as f32;
            let near = if top * (top + each) <= 0.0 { 0.0 } else { top.abs().min((top + each).abs()) };
            let half = (circle * circle - near * near).sqrt();
            // where the map's corner is, seen from the strip's
            turn(image, (position.0 + AT.0 - (middle.0 - half), position.1 + AT.1 - (middle.1 + top)));
        }
    }
}

#[cfg(test)]
mod motion {
    use super::*;

    #[test]
    fn the_ring_round_the_target_opens_out_and_fades_again_and_again() {
        let (start, later) = (ping(0.0), ping(1.0));
        assert!(later.0 > start.0 && later.1 < start.1);
        assert_eq!(ping(1.6), start);
    }

    #[test]
    fn a_light_switched_on_stutters_then_warms_up_to_full() {
        let seen: Vec<f32> = (0..180).map(|i| ignite(i as f32 / 60.0)).collect();
        assert!(seen[0] < 0.2 && seen.iter().all(|s| (0.0..=1.0).contains(s)));
        // it catches and drops out again more than once before it holds
        let drops = seen[..60].windows(2).filter(|w| w[0] - w[1] > 0.3).count();
        assert!(drops >= 2, "{drops} drops");
        assert!(seen[60] < 0.9 && seen[120..].iter().all(|s| *s == 1.0));
    }

    #[test]
    fn a_tube_burns_nearly_steady_and_stutters_now_and_then() {
        let seen: Vec<f32> = (0..600).map(|i| flicker(i as f32 / 60.0)).collect();
        assert!(seen.iter().all(|s| (0.4..=1.0).contains(s)));
        let dim = seen.iter().filter(|s| **s < 0.75).count();
        assert!(dim > 0 && dim < 60, "{dim} dim frames in ten seconds");
    }

    #[test]
    fn what_opens_or_changes_eases_in_and_then_rests() {
        assert!(entrance(0.0).0 < 0.1);
        assert_eq!(entrance(1.0), (1.0, 1.0));
        assert!(flash(0.0) < 0.5);
        assert_eq!(flash(1.0), 1.0);
    }
}
