//! A place's floor plan, read from the navmesh a little per frame and written as the PNG the map shows: top of the
//! picture +X, right +Y, off the floor transparent. The same picture the old Lua map wrote.
use std::collections::{HashSet, VecDeque};

/// World units to a cell of a map's frame: a plan's size is said in these.
pub const CELL: f32 = 100.0;
/// Pixels of a scanned plan to a cell, each way: at one the map's walls were a metre thick and ragged.
pub const FINE: u32 = 4;
/// Surfaces this far apart in height count as separate floors.
const FLOOR: f32 = 250.0;

/// A flood over the walkable floor from known spots. The navmesh only answers a short way up and down, so each cell is
/// asked at its neighbour's height, which follows stairs onto other floors.
pub struct Scan {
    /// The world at the picture's top left.
    x1: f32,
    y0: f32,
    size: (u32, u32),
    /// World units to a cell of this scan.
    cell: f32,
    /// The highest floor of each cell.
    cells: Vec<Option<f32>>,
    seen: HashSet<(usize, i64)>,
    queue: VecDeque<(i64, i64, f32)>,
    seeds: VecDeque<(f32, f32, f32)>,
}

impl Scan {
    pub fn new(x1: f32, y0: f32, size: (u32, u32), cell: f32, seeds: Vec<(f32, f32, f32)>) -> Scan {
        let cells = vec![None; size.0 as usize * size.1 as usize];
        Scan { x1, y0, size, cell, cells, seen: HashSet::new(), queue: VecDeque::new(), seeds: seeds.into() }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn hits(&self) -> usize {
        self.cells.iter().flatten().count()
    }

    /// Some more of the floor, until `enough` of the number of looks this call: true once there is no more. `probe`
    /// gives the floor's height at a spot, looked for near the height given.
    pub fn step(&mut self, mut probe: impl FnMut(f32, f32, f32) -> Option<f32>, mut enough: impl FnMut(u32) -> bool) -> bool {
        let mut looks = 0;
        while !enough(looks) {
            if let Some((cx, cy, z)) = self.queue.pop_front() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    looks += u32::from(self.visit(cx + dx, cy + dy, z, &mut probe));
                }
            } else if let Some((x, y, z)) = self.seeds.pop_front() {
                let cell = (((y - self.y0) / self.cell).floor() as i64, ((self.x1 - x) / self.cell).floor() as i64);
                looks += u32::from(self.visit(cell.0, cell.1, z, &mut probe));
            } else {
                return true;
            }
        }
        false
    }

    /// Whether the navmesh was asked.
    fn visit(&mut self, cx: i64, cy: i64, z: f32, probe: &mut impl FnMut(f32, f32, f32) -> Option<f32>) -> bool {
        if cx < 0 || cy < 0 || cx >= i64::from(self.size.0) || cy >= i64::from(self.size.1) {
            return false;
        }
        let (x, y) = (self.x1 - (cy as f32 + 0.5) * self.cell, self.y0 + (cx as f32 + 0.5) * self.cell);
        let Some(floor) = probe(x, y, z) else { return true };
        let i = cy as usize * self.size.0 as usize + cx as usize;
        if self.seen.insert((i, (floor / FLOOR).floor() as i64)) {
            if self.cells[i].is_none_or(|top| floor > top) {
                self.cells[i] = Some(floor);
            }
            self.queue.push_back((cx, cy, floor));
        }
        true
    }

    #[cfg(test)]
    fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for z in self.cells.iter().flatten() {
            (lo, hi) = (lo.min(*z), hi.max(*z));
        }
        self.colour(x, y, lo, hi)
    }

    /// The colour at a pixel: an outline at the floor's edges, inside them brighter the higher.
    fn colour(&self, x: u32, y: u32, lo: f32, hi: f32) -> [u8; 4] {
        let (w, h) = (i64::from(self.size.0), i64::from(self.size.1));
        let at = |x: i64, y: i64| (x >= 0 && y >= 0 && x < w && y < h).then(|| self.cells[(y * w + x) as usize]).flatten();
        let (x, y) = (i64::from(x), i64::from(y));
        let Some(z) = at(x, y) else { return [0; 4] };
        if [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dy)| at(x + dx, y + dy).is_none()) {
            return [150, 185, 205, 255];
        }
        let lift = (z - lo) / (hi - lo).max(1.0);
        [48 + (lift * 40.0) as u8, 66 + (lift * 48.0) as u8, 84 + (lift * 56.0) as u8, 255]
    }

    /// None when no floor was found (the navmesh may still be building).
    pub fn png(&self) -> Option<Vec<u8>> {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for z in self.cells.iter().flatten() {
            (lo, hi) = (lo.min(*z), hi.max(*z));
        }
        if lo > hi {
            return None;
        }
        let (w, h) = self.size;
        let mut raw = Vec::with_capacity((w * 4 + 1) as usize * h as usize);
        for y in 0..h {
            raw.push(0); // PNG filter: none
            for x in 0..w {
                raw.extend(self.colour(x, y, lo, hi));
            }
        }
        Some(png(w, h, &raw))
    }
}

/// An 8-bit RGBA PNG with its data stored as it is: nothing here reads it but the game.
fn png(w: u32, h: u32, raw: &[u8]) -> Vec<u8> {
    let mut zlib = vec![0x78, 0x01];
    let blocks = raw.chunks(65535);
    let count = blocks.len();
    for (i, block) in blocks.enumerate() {
        let n = block.len() as u16;
        zlib.push(u8::from(i + 1 == count));
        zlib.extend(n.to_le_bytes());
        zlib.extend((!n).to_le_bytes());
        zlib.extend(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for byte in raw {
        a = (a + u32::from(*byte)) % 65521;
        b = (b + a) % 65521;
    }
    zlib.extend((b << 16 | a).to_be_bytes());
    let mut header = Vec::new();
    header.extend(w.to_be_bytes());
    header.extend(h.to_be_bytes());
    header.extend([8, 6, 0, 0, 0]);
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    for (kind, data) in [(b"IHDR", header.as_slice()), (b"IDAT", &zlib), (b"IEND", &[])] {
        out.extend((data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend(kind);
        out.extend(data);
        let sum = crc32(&out[start..]);
        out.extend(sum.to_be_bytes());
    }
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for byte in data {
        c ^= u32::from(*byte);
        for _ in 0..8 {
            c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor 3 cells wide and 2 tall at height 10, in a 6 x 4 frame whose top left is at x 400, y 0.
    fn probe(x: f32, y: f32, _z: f32) -> Option<f32> {
        ((150.0..=250.0).contains(&x) && (50.0..=250.0).contains(&y)).then_some(10.0)
    }

    #[test]
    fn the_floor_is_followed_from_a_seed_and_no_further() {
        let mut scan = Scan::new(400.0, 0.0, (6, 4), CELL, vec![(250.0, 150.0, 0.0)]);
        let mut asked = 0;
        let mut frames = 0;
        // a budget of five looks a frame
        loop {
            frames += 1;
            let mut here = 0;
            let done = scan.step(
                |x, y, z| {
                    here += 1;
                    asked += 1;
                    probe(x, y, z)
                },
                |looks| looks >= 5,
            );
            if done {
                break;
            }
        }
        assert_eq!(scan.hits(), 6);
        assert!(frames > 2 && asked < 40, "{frames} frames, {asked} looks");
    }

    #[test]
    fn the_picture_has_an_edge_colour_and_is_clear_off_the_floor() {
        let mut scan = Scan::new(400.0, 0.0, (6, 4), CELL, vec![(250.0, 150.0, 0.0)]);
        while !scan.step(probe, |_| false) {}
        // row 1 holds x 250, columns 0 to 2 are the floor: all of them edges on a floor two cells tall
        assert_eq!(scan.pixel(0, 1), [150, 185, 205, 255]);
        assert_eq!(scan.pixel(3, 1), [0, 0, 0, 0]);
        let png = scan.png().expect("floor found");
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
        assert!(png.ends_with(&[0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82]));
        // 4 rows of a filter byte and 6 RGBA pixels, stored: the zlib header, one block header, the sum
        assert_eq!(png.len(), 8 + 25 + (12 + 2 + 5 + 4 * 25 + 4) + 12);
    }

    #[test]
    fn no_floor_no_picture() {
        let mut scan = Scan::new(400.0, 0.0, (6, 4), CELL, vec![(250.0, 150.0, 0.0)]);
        while !scan.step(|_, _, _| None, |_| false) {}
        assert_eq!(scan.png(), None);
    }
}
