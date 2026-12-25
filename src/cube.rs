//! Scrambles plus a tiny cube simulator for the net preview.
//!
//! Stickers are just (position, normal, colour) in 3D, so turning a face
//! is rotating one layer by 90 degrees. Way easier than permutation
//! tables, and I can test it by scrambling then unscrambling.

use std::time::{SystemTime, UNIX_EPOCH};

// xorshift64* - not crypto, just needs to shuffle moves well.
pub struct Rng(u64);

impl Rng {
    pub fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        let seed = nanos ^ ((std::process::id() as u64) << 32) ^ 0x2545_F491_4F6C_DD1D;
        Rng(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    #[cfg(test)]
    pub fn seeded(seed: u64) -> Self {
        Rng(if seed == 0 { 1 } else { seed })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    // 0..n, near enough uniform for this
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

const FACES: [char; 6] = ['U', 'D', 'L', 'R', 'F', 'B'];
const SUFFIXES: [&str; 3] = ["", "'", "2"];

fn axis_of(face: char) -> usize {
    match face {
        'U' | 'D' => 0,
        'L' | 'R' => 1,
        _ => 2,
    }
}

// 20-move random-move scramble. No face twice in a row, and no three
// moves on the same axis either (R L R is pointless).
// TODO: proper random-state scrambles like TNoodle one day.
pub fn scramble_moves(rng: &mut Rng, len: usize) -> Vec<String> {
    let mut moves: Vec<String> = Vec::with_capacity(len);
    let mut last_face: Option<char> = None;
    let mut last_axis: Option<usize> = None;
    let mut axis_streak = 0usize;

    while moves.len() < len {
        let face = FACES[rng.below(6)];
        let axis = axis_of(face);
        if Some(face) == last_face {
            continue;
        }
        if Some(axis) == last_axis && axis_streak >= 2 {
            continue;
        }
        if Some(axis) == last_axis {
            axis_streak += 1;
        } else {
            axis_streak = 1;
            last_axis = Some(axis);
        }
        last_face = Some(face);
        moves.push(format!("{}{}", face, SUFFIXES[rng.below(3)]));
    }
    moves
}

pub fn scramble(rng: &mut Rng) -> String {
    scramble_moves(rng, 20).join(" ")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White,
    Yellow,
    Green,
    Blue,
    Red,
    Orange,
}

impl Color {
    pub fn rgb(self) -> (u8, u8, u8) {
        match self {
            Color::White => (245, 245, 245),
            Color::Yellow => (255, 213, 0),
            Color::Green => (0, 155, 72),
            Color::Blue => (0, 70, 173),
            Color::Red => (183, 18, 52),
            Color::Orange => (255, 88, 0),
        }
    }

    fn ansi(self) -> u8 {
        match self {
            Color::White => 255,
            Color::Yellow => 226,
            Color::Green => 40,
            Color::Blue => 33,
            Color::Red => 196,
            Color::Orange => 208,
        }
    }
}

#[derive(Clone, Copy)]
struct Sticker {
    pos: [i8; 3],
    normal: [i8; 3],
    color: Color,
}

pub struct Cube {
    stickers: Vec<Sticker>,
}

impl Default for Cube {
    fn default() -> Self {
        Self::solved()
    }
}

impl Cube {
    pub fn solved() -> Self {
        // (normal, colour) per face, Western colour scheme.
        let faces: [([i8; 3], Color); 6] = [
            ([0, 1, 0], Color::White),   // U
            ([0, -1, 0], Color::Yellow), // D
            ([0, 0, 1], Color::Green),   // F
            ([0, 0, -1], Color::Blue),   // B
            ([1, 0, 0], Color::Red),     // R
            ([-1, 0, 0], Color::Orange), // L
        ];
        let mut stickers = Vec::with_capacity(54);
        for (normal, color) in faces {
            for a in -1..=1i8 {
                for b in -1..=1i8 {
                    let mut pos = [0i8; 3];
                    let mut slot = 0;
                    for axis in 0..3 {
                        if normal[axis] != 0 {
                            pos[axis] = normal[axis];
                        } else {
                            pos[axis] = if slot == 0 { a } else { b };
                            slot += 1;
                        }
                    }
                    stickers.push(Sticker { pos, normal, color });
                }
            }
        }
        Cube { stickers }
    }

    pub fn apply(&mut self, scramble: &str) {
        for token in scramble.split_whitespace() {
            self.apply_move(token);
        }
    }

    pub fn apply_move(&mut self, token: &str) {
        let mut chars = token.chars();
        let Some(face) = chars.next() else { return };
        let suffix: String = chars.collect();
        // (axis, layer, clockwise looking at that face?)
        let (axis, layer, clockwise) = match face {
            'U' => (1, 1, true),
            'D' => (1, -1, false),
            'R' => (0, 1, true),
            'L' => (0, -1, false),
            'F' => (2, 1, true),
            'B' => (2, -1, false),
            _ => return,
        };
        // A clockwise turn seen from outside is -90 degrees about the
        // outward normal; for D/L/B the outward normal points along the
        // negative axis, which flips the sign.
        let quarter_turns = match suffix.as_str() {
            "2" => 2,
            "'" => 3,
            _ => 1,
        };
        for _ in 0..quarter_turns {
            for sticker in &mut self.stickers {
                if sticker.pos[axis] == layer {
                    sticker.pos = rotate(sticker.pos, axis, clockwise);
                    sticker.normal = rotate(sticker.normal, axis, clockwise);
                }
            }
        }
    }

    fn color_at(&self, pos: [i8; 3], normal: [i8; 3]) -> Color {
        self.stickers
            .iter()
            .find(|s| s.pos == pos && s.normal == normal)
            .map(|s| s.color)
            .unwrap_or(Color::White)
    }

    fn face_colors(&self, face: char) -> Vec<Vec<Color>> {
        let mut rows = Vec::with_capacity(3);
        for row in 0..3i8 {
            let mut line = Vec::with_capacity(3);
            for col in 0..3i8 {
                let (pos, normal) = match face {
                    // U: back edge on top, front edge at the bottom.
                    'U' => ([col - 1, 1, row - 1], [0, 1, 0]),
                    // D: front edge on top (unfolded downwards).
                    'D' => ([col - 1, -1, 1 - row], [0, -1, 0]),
                    'F' => ([col - 1, 1 - row, 1], [0, 0, 1]),
                    'B' => ([1 - col, 1 - row, -1], [0, 0, -1]),
                    'L' => ([-1, 1 - row, col - 1], [-1, 0, 0]),
                    _ => ([1, 1 - row, 1 - col], [1, 0, 0]), // R
                };
                line.push(self.color_at(pos, normal));
            }
            rows.push(line);
        }
        rows
    }

    fn face_rows(&self, face: char) -> Vec<String> {
        self.face_colors(face)
            .iter()
            .map(|row| {
                row.iter()
                    .map(|color| format!("\x1b[38;5;{}m██\x1b[0m", color.ansi()))
                    .collect()
            })
            .collect()
    }

    // net as colours for the GUI; None = empty space in the layout
    pub fn net_colors(&self) -> Vec<Vec<Option<Color>>> {
        let blank = || vec![None, None, None];
        let mut rows: Vec<Vec<Option<Color>>> = Vec::with_capacity(9);
        for row in self.face_colors('U') {
            let mut line = blank();
            line.extend(row.into_iter().map(Some));
            rows.push(line);
        }
        let (l, f, r, b) = (
            self.face_colors('L'),
            self.face_colors('F'),
            self.face_colors('R'),
            self.face_colors('B'),
        );
        for i in 0..3 {
            let mut line = Vec::with_capacity(12);
            for face in [&l, &f, &r, &b] {
                line.extend(face[i].iter().copied().map(Some));
            }
            rows.push(line);
        }
        for row in self.face_colors('D') {
            let mut line = blank();
            line.extend(row.into_iter().map(Some));
            rows.push(line);
        }
        rows
    }

    /// Unfolded net: U on top, L F R B across the middle, D underneath.
    pub fn net_lines(&self) -> Vec<String> {
        let pad = "      ";
        let mut lines = Vec::with_capacity(9);
        for row in self.face_rows('U') {
            lines.push(format!("{pad}{row}"));
        }
        let l = self.face_rows('L');
        let f = self.face_rows('F');
        let r = self.face_rows('R');
        let b = self.face_rows('B');
        for i in 0..3 {
            lines.push(format!("{} {} {} {}", l[i], f[i], r[i], b[i]));
        }
        for row in self.face_rows('D') {
            lines.push(format!("{pad}{row}"));
        }
        lines
    }

    #[cfg(test)]
    fn is_solved(&self) -> bool {
        // Every sticker's colour must match its face's solved colour.
        self.stickers.iter().all(|s| {
            let expected = match s.normal {
                [0, 1, 0] => Color::White,
                [0, -1, 0] => Color::Yellow,
                [0, 0, 1] => Color::Green,
                [0, 0, -1] => Color::Blue,
                [1, 0, 0] => Color::Red,
                _ => Color::Orange,
            };
            s.color == expected
        })
    }
}

/// Rotate a vector by 90 degrees around `axis`. `clockwise` means clockwise
/// when looking from the positive end of the axis towards the origin for
/// U/R/F; callers pass the already-adjusted direction per face.
fn rotate(v: [i8; 3], axis: usize, clockwise: bool) -> [i8; 3] {
    let (a, b) = match axis {
        0 => (1, 2), // around x: y -> z
        1 => (2, 0), // around y: z -> x
        _ => (0, 1), // around z: x -> y
    };
    let mut out = v;
    if clockwise {
        // -90 degrees about the positive axis.
        out[a] = v[b];
        out[b] = -v[a];
    } else {
        out[a] = -v[b];
        out[b] = v[a];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scramble_has_no_repeated_face_or_axis_triples() {
        let mut rng = Rng::seeded(42);
        for _ in 0..200 {
            let moves = scramble_moves(&mut rng, 20);
            assert_eq!(moves.len(), 20);
            for w in moves.windows(2) {
                assert_ne!(w[0].chars().next(), w[1].chars().next());
            }
            for w in moves.windows(3) {
                let axes: Vec<usize> = w
                    .iter()
                    .map(|m| axis_of(m.chars().next().unwrap()))
                    .collect();
                assert!(!(axes[0] == axes[1] && axes[1] == axes[2]));
            }
        }
    }

    #[test]
    fn inverse_scramble_solves_the_cube() {
        let mut rng = Rng::seeded(7);
        for _ in 0..50 {
            let moves = scramble_moves(&mut rng, 20);
            let mut cube = Cube::solved();
            cube.apply(&moves.join(" "));
            assert!(!cube.is_solved());
            for mv in moves.iter().rev() {
                let inverse = if let Some(base) = mv.strip_suffix('\'') {
                    base.to_string()
                } else if mv.ends_with('2') {
                    mv.clone()
                } else {
                    format!("{mv}'")
                };
                cube.apply_move(&inverse);
            }
            assert!(cube.is_solved());
        }
    }

    #[test]
    fn sexy_move_six_times_is_identity() {
        let mut cube = Cube::solved();
        for _ in 0..6 {
            cube.apply("R U R' U'");
        }
        assert!(cube.is_solved());
    }
}
