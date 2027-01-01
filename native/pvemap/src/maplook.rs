//! The looks the map can wear (the launcher's "In-game map" setting): hull plate, field chart and helm scope. Their
//! colours, and the pictures they are made of, drawn here: floor plans with smooth walls and each look's frame.
use std::path::Path;

/// As the launcher writes it to `config/map_look.txt`.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    #[default]
    Hull,
    Chart,
    Scope,
}

impl Look {
    pub fn read(text: &str) -> Look {
        match text.trim() {
            "chart" => Look::Chart,
            "scope" => Look::Scope,
            _ => Look::Hull,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Look::Hull => "hull",
            Look::Chart => "chart",
            Look::Scope => "scope",
        }
    }
}

/// A look's colours, as red, green and blue the way the mock-ups name them.
pub struct Palette {
    pub panel: u32,
    pub glass: u32,
    pub floor: u32,
    pub wall: u32,
    pub text: u32,
    pub dim: u32,
    pub accent: u32,
    pub me: u32,
    pub goal: u32,
    pub crew: u32,
    pub door: u32,
}

pub fn palette(look: Look) -> Palette {
    match look {
        Look::Hull => Palette {
            panel: 0x1c1716,
            glass: 0x141010,
            floor: 0x3a302c,
            wall: 0xc9b8a4,
            text: 0xece3d3,
            dim: 0xb0a196,
            accent: 0xff8a24,
            me: 0xffffff,
            goal: 0xff8a24,
            crew: 0x7fbf8f,
            door: 0xe2685a,
        },
        Look::Chart => Palette {
            panel: 0xb9ad8c,
            glass: 0xb9ad8c,
            floor: 0xe3d9bc,
            wall: 0x221c14,
            text: 0x221c14,
            dim: 0x3f3626,
            accent: 0x221c14,
            me: 0x1d4f7a,
            goal: 0xa3271c,
            crew: 0x2f6b3b,
            door: 0x7a1f14,
        },
        Look::Scope => Palette {
            panel: 0x10100d,
            glass: 0x0c1512,
            floor: 0x17382c,
            wall: 0x8fe0b0,
            text: 0xf0e2b6,
            dim: 0xc9c2a8,
            accent: 0x6b5533,
            me: 0xf0e2b6,
            goal: 0xffb347,
            crew: 0x7ac7ff,
            door: 0xff7a62,
        },
    }
}

/// The colour as the game's widgets take it: linear light, where the numbers above are what you see.
pub fn linear(rgb: u32, alpha: f32) -> [f32; 4] {
    let channel = |shift: u32| {
        let c = ((rgb >> shift) & 0xff) as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    [channel(16), channel(8), channel(0), alpha]
}

/// An RGBA picture.
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Picture {
    fn blank(width: u32, height: u32) -> Picture {
        Picture { width, height, rgba: vec![0; (width * height * 4) as usize] }
    }

    fn drawn(width: u32, height: u32, colour: impl Fn(u32, u32) -> Option<u32>) -> Picture {
        let mut picture = Picture::blank(width, height);
        for y in 0..height {
            for x in 0..width {
                if let Some(rgb) = colour(x, y) {
                    picture.set((y * width + x) as usize, rgb);
                }
            }
        }
        picture
    }

    pub fn load(file: &Path) -> Option<Picture> {
        let mut decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(file).ok()?));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().ok()?;
        let mut rgba = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut rgba).ok()?;
        (info.color_type == png::ColorType::Rgba).then_some(Picture { width: info.width, height: info.height, rgba })
    }

    pub fn save(&self, file: &Path) -> Option<()> {
        std::fs::create_dir_all(file.parent()?).ok()?;
        let writer = std::io::BufWriter::new(std::fs::File::create(file).ok()?);
        let mut encoder = png::Encoder::new(writer, self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.write_header().ok()?.write_image_data(&self.rgba).ok()
    }

    /// The top left of the picture.
    pub fn cut(&self, width: u32, height: u32) -> Picture {
        let mut cut = Picture::blank(width.min(self.width), height.min(self.height));
        let row = cut.width as usize * 4;
        for y in 0..cut.height as usize {
            let from = y * self.width as usize * 4;
            cut.rgba[y * row..(y + 1) * row].copy_from_slice(&self.rgba[from..from + row]);
        }
        cut
    }

    fn set(&mut self, i: usize, rgb: u32) {
        let [_, r, g, b] = rgb.to_be_bytes();
        self.rgba[i * 4..i * 4 + 4].copy_from_slice(&[r, g, b, 255]);
    }

    pub(crate) fn brightness(&self, i: usize) -> u32 {
        let p = &self.rgba[i * 4..];
        (u32::from(p[0]) * 3 + u32::from(p[1]) * 6 + u32::from(p[2])) / 10
    }
}

/// The defusing board's tray in one picture: a well for each cell, ruled round its edge, with the gaps between.
pub fn wells(cells: u32, cell: u32, gap: u32, floor: u32, rule: u32, between: u32) -> Picture {
    let side = cells * cell + (cells - 1) * gap;
    Picture::drawn(side, side, |x, y| {
        let (x, y) = (x % (cell + gap), y % (cell + gap));
        Some(match () {
            _ if x >= cell || y >= cell => between,
            _ if x == 0 || y == 0 || x == cell - 1 || y == cell - 1 => rule,
            _ => floor,
        })
    })
}

/// A floor plan is drawn this many pixels across, about what the full view shows it at: less and it blurs.
const ACROSS: f32 = 1400.0;
const MAX_GROWTH: f32 = 10.0;
/// Looks across and down to a pixel, for smooth edges.
const FINE: u32 = 2;
/// Detail in a drawing this far from its floor's brightness is drawn as wall: rooms, fittings, names.
const DETAIL: u32 = 22;
const SHADE: u32 = 10;

/// Halfway from one colour to another.
pub(crate) fn between(a: u32, b: u32) -> u32 {
    let half = |shift: u32| (((a >> shift) & 0xff) + ((b >> shift) & 0xff)) / 2;
    half(16) << 16 | half(8) << 8 | half(0)
}

/// A scanned plan or a drawing of one in a look's colours: grown so its square cells become smooth walls, outlined.
pub fn floor_plan(source: &Picture, look: Look, drawing: bool) -> Picture {
    let colours = palette(look);
    let (w, h) = (i64::from(source.width), i64::from(source.height));
    let grow = (ACROSS / w.max(h).max(1) as f32).clamp(1.0, MAX_GROWTH);
    let (width, height) = ((w as f32 * grow).round() as u32, (h as f32 * grow).round() as u32);
    let (wide, tall) = (i64::from(width * FINE), i64::from(height * FINE));
    let fine = grow * FINE as f32;
    let mut solid: Vec<f32> = (0..(w * h) as usize).map(|i| if source.rgba[i * 4 + 3] > 128 { 1.0 } else { 0.0 }).collect();
    // a scan is in square cells: softened before it is cut, its stairs become slopes and its corners round
    if !drawing {
        for (step, long, count) in [(1, w, h), (w, h, w)] {
            let from = solid.clone();
            let across = if step == 1 { w } else { 1 };
            for line in 0..count {
                for i in 0..long {
                    let at = |i: i64| if i < 0 || i >= long { 0.0 } else { from[(line * across + i * step) as usize] };
                    solid[(line * across + i * step) as usize] = 0.25 * at(i - 1) + 0.5 * at(i) + 0.25 * at(i + 1);
                }
            }
        }
    }
    let cell = |x: i64, y: i64| if x >= 0 && y >= 0 && x < w && y < h { solid[(y * w + x) as usize] } else { 0.0 };
    // where a fine spot falls among the source's pixels
    let among = |x: i64, y: i64| {
        let (fx, fy) = ((x as f32 + 0.5) / fine - 0.5, (y as f32 + 0.5) / fine - 0.5);
        let (cx, cy) = (fx.floor() as i64, fy.floor() as i64);
        (cx, cy, fx - cx as f32, fy - cy as f32)
    };
    let mut floor = vec![false; (wide * tall) as usize];
    for y in 0..tall {
        for x in 0..wide {
            let (cx, cy, tx, ty) = among(x, y);
            let top = cell(cx, cy) * (1.0 - tx) + cell(cx + 1, cy) * tx;
            let bottom = cell(cx, cy + 1) * (1.0 - tx) + cell(cx + 1, cy + 1) * tx;
            floor[(y * wide + x) as usize] = top * (1.0 - ty) + bottom * ty >= 0.5;
        }
    }
    // a scan has one brightness per height and no detail; a drawing has, round what its floor mostly is
    let mut counts = [0u32; 256];
    for i in 0..(w * h) as usize {
        if source.rgba[i * 4 + 3] > 128 {
            counts[source.brightness(i) as usize] += 1;
        }
    }
    let usual = (0..256).max_by_key(|b| counts[*b]).unwrap_or(0) as u32;
    // a drawing's brightness between its pixels, the floor's where it is clear
    let tone_of = |x: i64, y: i64| {
        if x < 0 || y < 0 || x >= w || y >= h || source.rgba[(y * w + x) as usize * 4 + 3] <= 128 {
            usual as f32
        } else {
            source.brightness((y * w + x) as usize) as f32
        }
    };
    let tone_at = |x: i64, y: i64| {
        let (cx, cy, tx, ty) = among(x, y);
        let top = tone_of(cx, cy) * (1.0 - tx) + tone_of(cx + 1, cy) * tx;
        let bottom = tone_of(cx, cy + 1) * (1.0 - tx) + tone_of(cx + 1, cy + 1) * tx;
        (top * (1.0 - ty) + bottom * ty) as u32
    };

    // loot markers and coloured lettering say what they are by their colour: they keep it
    let mark = |x: i64, y: i64| {
        let (cx, cy, tx, ty) = among(x, y);
        let (px, py) = (cx + i64::from(tx >= 0.5), cy + i64::from(ty >= 0.5));
        if px < 0 || py < 0 || px >= w || py >= h {
            return None;
        }
        let p = &source.rgba[(py * w + px) as usize * 4..];
        let (most, least) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
        (p[3] > 128 && most - least > 90).then(|| u32::from_be_bytes([0, p[0], p[1], p[2]]))
    };
    let thick = (width.max(height) / 450).max(2) as i64 * i64::from(FINE);
    let at = |x: i64, y: i64| x >= 0 && y >= 0 && x < wide && y < tall && floor[(y * wide + x) as usize];
    let colour = |x: i64, y: i64| {
        if !at(x, y) {
            return None;
        }
        let edge = [(thick, 0), (-thick, 0), (0, thick), (0, -thick), (thick, thick), (-thick, -thick), (thick, -thick), (-thick, thick)]
            .iter()
            .any(|(dx, dy)| !at(x + dx, y + dy));
        if let Some(own) = mark(x, y).filter(|_| drawing) {
            return Some(own);
        }
        if edge {
            return Some(colours.wall);
        }
        let tone = if drawing { tone_at(x, y) } else { usual };
        // a little darker than the floor: a block you cannot walk on. Far from it: a line, a name or a fitting
        Some(match () {
            _ if tone + SHADE < usual && tone > usual / 2 => between(colours.floor, colours.glass),
            _ if tone.abs_diff(usual) > DETAIL => colours.wall,
            _ => colours.floor,
        })
    };
    let mut picture = Picture::blank(width, height);
    for y in 0..i64::from(height) {
        for x in 0..i64::from(width) {
            let (mut sum, mut hit) = ([0u32; 3], 0u32);
            for (dx, dy) in (0..i64::from(FINE)).flat_map(|dy| (0..i64::from(FINE)).map(move |dx| (dx, dy))) {
                if let Some(rgb) = colour(x * i64::from(FINE) + dx, y * i64::from(FINE) + dy) {
                    let [_, r, g, b] = rgb.to_be_bytes();
                    (sum, hit) = ([sum[0] + u32::from(r), sum[1] + u32::from(g), sum[2] + u32::from(b)], hit + 1);
                }
            }
            if hit > 0 {
                let i = (y * i64::from(width) + x) as usize * 4;
                let mean = |c: u32| (c / hit) as u8;
                let alpha = (hit * 255 / (FINE * FINE)) as u8;
                picture.rgba[i..i + 4].copy_from_slice(&[mean(sum[0]), mean(sum[1]), mean(sum[2]), alpha]);
            }
        }
    }
    picture
}

/// The hull plate's hazard stripe, this long.
pub fn stripe(width: u32) -> Picture {
    let accent = palette(Look::Hull).accent;
    Picture::drawn(width, 7, |x, y| Some(if (x + y) % 20 < 10 { accent } else { 0x160f0c }))
}

/// The full view's ruled squares, on nothing.
pub fn grid(side: u32, rgb: u32) -> Picture {
    Picture::drawn(side, side, |x, y| (x % 40 == 10 || y % 40 == 10).then_some(rgb))
}

/// `source` as a floor plan of this look in `dir`, drawn again only when the source is newer. Where it is.
pub fn plan_file(source: &Path, dir: &Path, look: Look) -> Option<std::path::PathBuf> {
    // numbered: a plan drawn the old way is not this one
    let file = dir.join(format!("{}-2", look.name())).join(source.file_name()?);
    let changed = |f: &Path| std::fs::metadata(f).and_then(|m| m.modified()).ok();
    if changed(&file).is_none_or(|drawn| changed(source).is_none_or(|s| s > drawn)) {
        let drawing = source.parent().is_some_and(|p| p.ends_with("ahtu"));
        floor_plan(&Picture::load(source)?, look, drawing).save(&file)?;
    }
    Some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alpha(p: &Picture, x: u32, y: u32) -> u8 {
        p.rgba[((y * p.width + x) * 4 + 3) as usize]
    }

    fn rgb(p: &Picture, x: u32, y: u32) -> u32 {
        let i = ((y * p.width + x) * 4) as usize;
        u32::from_be_bytes([0, p.rgba[i], p.rgba[i + 1], p.rgba[i + 2]])
    }

    #[test]
    fn the_launchers_word_picks_the_look() {
        assert_eq!(Look::read("chart\n"), Look::Chart);
        assert_eq!(Look::read("scope"), Look::Scope);
        assert_eq!(Look::read(""), Look::Hull);
        assert_eq!(linear(0xffffff, 1.0), [1.0, 1.0, 1.0, 1.0]);
        assert!(linear(0x808080, 1.0)[0] < 0.25);
    }

    #[test]
    fn a_scanned_floor_grows_into_a_smooth_outlined_one() {
        // a 150 x 150 scan with a square room in it
        let room = Picture::drawn(150, 150, |x, y| ((50..100).contains(&x) && (50..100).contains(&y)).then_some(0x304254));
        let plan = floor_plan(&room, Look::Chart, false);
        assert_eq!((plan.width, plan.height), (1400, 1400));
        assert_eq!(alpha(&plan, 10, 10), 0);
        assert_eq!(rgb(&plan, 700, 700), palette(Look::Chart).floor);
        assert_eq!(rgb(&plan, 468, 700), palette(Look::Chart).wall);
        assert!(alpha(&plan, 467, 467) < 128, "the corner is rounded off");
    }

    #[test]
    fn a_plans_edges_are_smoothed_and_it_is_big_enough_to_stay_sharp() {
        let slope = Picture::drawn(400, 400, |x, y| (x > y / 3 + 40 && x < 300 && y < 300).then_some(0x304254));
        let plan = floor_plan(&slope, Look::Hull, false);
        assert_eq!(plan.width, 1400);
        assert!((0..plan.width).any(|x| (1..255).contains(&alpha(&plan, x, 500))), "a slanted edge is part covered");
    }

    #[test]
    fn a_drawings_details_stay() {
        let drawing = Picture::drawn(1000, 1000, |x, y| {
            let name = (400..600).contains(&x) && (500..520).contains(&y);
            let block = (200..300).contains(&x) && (200..300).contains(&y);
            let colour = if name { 0x101010 } else if block { 0x3c4248 } else { 0x505860 };
            ((100..900).contains(&x) && (100..900).contains(&y)).then_some(colour)
        });
        let plan = floor_plan(&drawing, Look::Scope, true);
        assert_eq!(rgb(&plan, 700, 714), palette(Look::Scope).wall);
        assert_eq!(rgb(&plan, 700, 420), palette(Look::Scope).floor);
        // the drawing's darker blocks are what you cannot walk on: set back, not drawn as wall
        assert_eq!(rgb(&plan, 350, 350), between(palette(Look::Scope).floor, palette(Look::Scope).glass));
    }

    #[test]
    fn a_drawings_coloured_marks_keep_their_colour() {
        let drawing = Picture::drawn(1000, 1000, |x, y| {
            let marker = (400..440).contains(&x) && (400..440).contains(&y);
            ((100..900).contains(&x) && (100..900).contains(&y)).then_some(if marker { 0x20e040 } else { 0x505860 })
        });
        let plan = floor_plan(&drawing, Look::Chart, true);
        assert_eq!(rgb(&plan, 588, 588), 0x20e040);
    }

    #[test]
    fn a_saved_plan_is_read_back_and_drawn_in_the_look() {
        let dir = test_dir::TestDir::new("pve-mod-maplook");
        let source = dir.join("plan.png");
        Picture::drawn(150, 150, |x, y| ((50..100).contains(&x) && (50..100).contains(&y)).then_some(0x304254)).save(&source).unwrap();
        let file = plan_file(&source, &dir.join("art"), Look::Chart).unwrap();
        assert_eq!(rgb(&Picture::load(&file).unwrap(), 700, 700), palette(Look::Chart).floor);
    }

    #[test]
    fn a_stripe_is_as_long_as_asked() {
        assert_eq!(stripe(50).width, 50);
    }

    /// `cargo test real_plans -- --ignored` draws this checkout's plans in every look into bridge/map_art.
    #[test]
    #[ignore]
    fn real_plans() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for look in [Look::Hull, Look::Chart, Look::Scope] {
            for name in ["ship_FrigateInside_Starter_C.png", "ahtu/Spaceport_01_1.png"] {
                plan_file(&root.join("assets/minimap").join(name), &root.join("bridge/map_art"), look).unwrap();
            }
        }
    }
}

/// How many pixels the frame art is drawn with to the map's unit: the screen shows more than one.
pub const SHARP: u32 = 2;

/// The frame art's pieces and their sizes as drawn, in the map's UI units, shadow room included.
pub const ART: [(&str, u32, u32); 112] = [
    ("panel", 160, 160),
    ("screen", 160, 160),
    ("glass", 300, 300),
    ("bezel", 332, 332),
    ("card", 60, 60),
    ("card_on", 60, 60),
    ("cone", 140, 140),
    ("goal", 36, 36),
    ("me", 26, 26),
    ("crew", 13, 13),
    ("btn", 60, 34),
    ("way", 16, 16),
    ("led", 26, 26),
    ("led_off", 26, 26),
    ("tube", 26, 58),
    ("tube_off", 26, 58),
    ("cathode", 26, 58),
    ("cathode_off", 26, 58),
    ("bulkhead", 26, 58),
    ("bulkhead_off", 26, 58),
    ("beacon", 26, 58),
    ("beacon_off", 26, 58),
    ("ping", 48, 48),
    ("sweep", 286, 286),
    ("icon_ammo", 28, 28),
    ("icon_briefcase", 28, 28),
    ("icon_body", 28, 28),
    ("icon_depot_crate", 28, 28),
    ("icon_depot_terminal", 28, 28),
    ("icon_forklift", 28, 28),
    ("icon_gate_control", 28, 28),
    ("icon_hidden_stash", 28, 28),
    ("icon_industrial", 28, 28),
    ("icon_locked_door", 28, 28),
    ("icon_safe", 28, 28),
    ("icon_locker", 28, 28),
    ("icon_medical_bag", 28, 28),
    ("icon_metal_trunk", 28, 28),
    ("icon_motor_oil", 28, 28),
    ("icon_pressure_suit", 28, 28),
    ("icon_pistol", 28, 28),
    ("icon_rare_loot", 28, 28),
    ("icon_tool_box", 28, 28),
    ("icon_vending", 28, 28),
    ("icon_slots", 28, 28),
    ("icon_security_key", 28, 28),
    ("icon_switch", 28, 28),
    ("icon_metal_detector", 28, 28),
    ("icon_spawn", 28, 28),
    ("icon_dock", 28, 28),
    ("icon_pod", 28, 28),
    ("icon_depot", 28, 28),
    ("icon_vault", 28, 28),
    ("icon_canister", 28, 28),
    ("icon_rooms", 28, 28),
    ("icon_grid", 28, 28),
    ("icon_unsure", 28, 28),
    ("icon_spot", 28, 28),
    ("icon_engine", 28, 28),
    ("icon_extinguisher", 28, 28),
    ("icon_periscope", 28, 28),
    ("icon_pilot", 28, 28),
    ("icon_salvage_lever", 28, 28),
    ("icon_turret", 28, 28),
    ("icon_stairs", 28, 28),
    ("switch_on", 38, 20),
    ("switch_on_hover", 38, 20),
    ("switch_off", 38, 20),
    ("switch_off_hover", 38, 20),
    ("lamp_on", 14, 14),
    ("lamp_off", 14, 14),
    ("rose", 104, 104),
    ("dial", 104, 104),
    ("unsure", 34, 34),
    ("web", 34, 34),
    ("kill", 18, 18),
    ("drop", 18, 18),
    ("wire", 26, 64),
    ("wire_lit", 26, 64),
    ("dash", 14, 8),
    ("key", 60, 60),
    ("tip", 60, 60),
    ("lift", 60, 60),
    ("level", 56, 36),
    ("level_hover", 56, 36),
    ("level_down", 56, 36),
    ("level_on", 56, 36),
    ("follow", 84, 34),
    ("follow_hover", 84, 34),
    ("follow_down", 84, 34),
    ("pager", 204, 44),
    ("stray", 396, 56),
    ("stray_hover", 396, 56),
    ("stray_down", 396, 56),
    ("card_hover", 60, 60),
    ("card_down", 60, 60),
    ("led_hover", 26, 26),
    ("mini_shade", 240, 240),
    ("mini_edge", 240, 240),
    ("pulse_ok", 334, 30),
    ("pulse_hurt", 334, 30),
    ("pulse_crit", 334, 30),
    ("pulse_flat", 334, 30),
    ("vital", 170, 90),
    ("vital_lit", 142, 42),
    ("beat_ok", 334, 42),
    ("beat_hurt", 334, 42),
    ("beat_crit", 334, 42),
    ("beat_flat", 334, 42),
    ("beam", 14, 14),
    ("vital_glass", 142, 42),
    ("task_on", 14, 14),
];

#[cfg(test)]
mod art {
    use super::*;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    #[ignore]
    fn draw_art() {
        let page = root().join("native/pvemap/art/maplook.html").canonicalize().unwrap();
        for look in [Look::Hull, Look::Chart, Look::Scope] {
            let dir = root().join("assets/maplook").join(look.name());
            std::fs::create_dir_all(&dir).unwrap();
            for (piece, width, height) in ART {
                // chromium has a smallest window: draw in a big one and cut the piece out
                let shot = dir.join(format!("{piece}.png"));
                let done = std::process::Command::new("chromium")
                    .args(["--headless=new", "--disable-gpu", "--hide-scrollbars"])
                    .arg(format!("--force-device-scale-factor={SHARP}"))
                    .args(["--default-background-color=00000000", "--virtual-time-budget=2000", "--window-size=700,700"])
                    .arg(format!("--screenshot={}", shot.display()))
                    .arg(format!("file://{}#{}/{piece}", page.display(), look.name()))
                    .output()
                    .unwrap();
                assert!(done.status.success());
                let whole = Picture::load(&shot).unwrap();
                whole.cut(width * SHARP, height * SHARP).save(&shot).unwrap();
            }
        }
    }

    #[test]
    fn every_look_has_every_piece_at_its_size() {
        for look in [Look::Hull, Look::Chart, Look::Scope] {
            for (piece, width, height) in ART {
                let file = root().join("assets/maplook").join(look.name()).join(format!("{piece}.png"));
                let picture = Picture::load(&file).unwrap_or_else(|| panic!("{}", file.display()));
                assert_eq!((picture.width, picture.height), (width * SHARP, height * SHARP), "{}", file.display());
            }
        }
    }
}
