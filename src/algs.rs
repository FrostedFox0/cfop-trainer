//! The algorithm list: 2-look OLL, all 21 PLLs, F2L triggers.
//! Recognition tips are the cues I actually use, not textbook ones.

#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub id: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    pub alg: &'static str,
    // what to look for to recognise it
    pub recognition: &'static str,
}

pub const GROUPS: [&str; 4] = ["2-Look OLL", "PLL", "F2L Triggers", "All"];

pub const CASES: &[Case] = &[
    // ---- 2-look OLL: orient edges first, then corners ----
    Case { id: "oll-dot", group: "2-Look OLL", name: "Dot (no edges oriented)", alg: "F R U R' U' F' f R U R' U' f'", recognition: "Only the centre is yellow on top. Do the line alg, then the L alg." },
    Case { id: "oll-l", group: "2-Look OLL", name: "Small L (edges)", alg: "f R U R' U' f'", recognition: "Two oriented edges forming an L. Hold them at back + left." },
    Case { id: "oll-line", group: "2-Look OLL", name: "Line (edges)", alg: "F R U R' U' F'", recognition: "Two oriented edges in a line. Hold the line horizontally." },
    Case { id: "oll-sune", group: "2-Look OLL", name: "Sune", alg: "R U R' U R U2 R'", recognition: "One corner oriented, yellow sticker facing you on the front-left." },
    Case { id: "oll-antisune", group: "2-Look OLL", name: "Anti-Sune", alg: "R U2 R' U' R U' R'", recognition: "One corner oriented, yellow sticker facing you on the front-right." },
    Case { id: "oll-h", group: "2-Look OLL", name: "H (double headlights)", alg: "R U2 R' U' R U R' U' R U' R'", recognition: "No corners oriented, headlights on both left and right." },
    Case { id: "oll-pi", group: "2-Look OLL", name: "Pi", alg: "R U2 R2 U' R2 U' R2 U2 R", recognition: "No corners oriented, headlights at the back only." },
    Case { id: "oll-u", group: "2-Look OLL", name: "U / Headlights", alg: "R2 D R' U2 R D' R' U2 R'", recognition: "Two corners oriented at the back, headlights facing you." },
    Case { id: "oll-t", group: "2-Look OLL", name: "T / Chameleon", alg: "r U R' U' r' F R F'", recognition: "Two corners oriented on the left, headlights on the right." },
    Case { id: "oll-bowtie", group: "2-Look OLL", name: "L / Bowtie", alg: "F' r U R' U' r' F R", recognition: "Two corners oriented diagonally opposite each other." },
    // ---- PLL: all 21 ----
    Case { id: "pll-aa", group: "PLL", name: "Aa Perm", alg: "x R' U R' D2 R U' R' D2 R2 x'", recognition: "Headlights at the back, 3-cycle of corners clockwise." },
    Case { id: "pll-ab", group: "PLL", name: "Ab Perm", alg: "x R2 D2 R U R' D2 R U' R x'", recognition: "Headlights at the back, 3-cycle of corners anti-clockwise." },
    Case { id: "pll-e", group: "PLL", name: "E Perm", alg: "x' R U' R' D R U R' D' R U R' D R U' R' D' x", recognition: "No headlights anywhere, corners swap diagonally in pairs." },
    Case { id: "pll-ua", group: "PLL", name: "Ua Perm", alg: "R U' R U R U R U' R' U' R2", recognition: "Headlights + solved bar at the back, edges cycle anti-clockwise." },
    Case { id: "pll-ub", group: "PLL", name: "Ub Perm", alg: "R2 U R U R' U' R' U' R' U R'", recognition: "Headlights + solved bar at the back, edges cycle clockwise." },
    Case { id: "pll-h", group: "PLL", name: "H Perm", alg: "M2 U M2 U2 M2 U M2", recognition: "Headlights on every side, opposite edges swap." },
    Case { id: "pll-z", group: "PLL", name: "Z Perm", alg: "M2 U M2 U M' U2 M2 U2 M'", recognition: "Headlights on front/back, adjacent edges swap." },
    Case { id: "pll-ja", group: "PLL", name: "Ja Perm", alg: "x R2 F R F' R U2 r' U r U2 x'", recognition: "3-bar on the left, headlights at the back." },
    Case { id: "pll-jb", group: "PLL", name: "Jb Perm", alg: "R U R' F' R U R' U' R' F R2 U' R'", recognition: "3-bar on the right, headlights at the back. The T-perm cousin." },
    Case { id: "pll-ra", group: "PLL", name: "Ra Perm", alg: "R U' R' U' R U R D R' U' R D' R' U2 R'", recognition: "Headlights on the right, 2-bar at the front-left." },
    Case { id: "pll-rb", group: "PLL", name: "Rb Perm", alg: "R' U2 R U2 R' F R U R' U' R' F' R2", recognition: "Headlights on the left, 2-bar at the front-right." },
    Case { id: "pll-f", group: "PLL", name: "F Perm", alg: "R' U' F' R U R' U' R' F R2 U' R' U' R U R' U R", recognition: "Headlights at the back, 3-bar on the left but offset. Like a T perm with a twist." },
    Case { id: "pll-ga", group: "PLL", name: "Ga Perm", alg: "R2 U R' U R' U' R U' R2 U' D R' U R D'", recognition: "Headlights on the left, 2-bar at the front-right." },
    Case { id: "pll-gb", group: "PLL", name: "Gb Perm", alg: "R' U' R U D' R2 U R' U R U' R U' R2 D", recognition: "Headlights on the right, 2-bar at the front-left." },
    Case { id: "pll-gc", group: "PLL", name: "Gc Perm", alg: "R2 U' R U' R U R' U R2 U D' R U' R' D", recognition: "Headlights on the right, 2-bar at the back-left." },
    Case { id: "pll-gd", group: "PLL", name: "Gd Perm", alg: "R U R' U' D R2 U' R U' R' U R' U R2 D'", recognition: "Headlights on the left, 2-bar at the back-right." },
    Case { id: "pll-na", group: "PLL", name: "Na Perm", alg: "R U R' U R U R' F' R U R' U' R' F R2 U' R' U2 R U' R'", recognition: "2-bars on front and back, everything swaps. Long but fast." },
    Case { id: "pll-nb", group: "PLL", name: "Nb Perm", alg: "R' U R U' R' F' U' F R U R' F R' F' R U' R", recognition: "2-bars on left and right, mirror of Na." },
    Case { id: "pll-t", group: "PLL", name: "T Perm", alg: "R U R' U' R' F R2 U' R' U' R U R' F'", recognition: "Headlights on the left, 2-bar at the front." },
    Case { id: "pll-v", group: "PLL", name: "V Perm", alg: "R' U R' U' y R' F' R2 U' R' U R' F R F", recognition: "2-bar at the back-left, diagonal corner swap." },
    Case { id: "pll-y", group: "PLL", name: "Y Perm", alg: "F R U' R' U' R U R' F' R U R' U' R' F R F'", recognition: "2-bar at the front-left, diagonal corner swap." },
    // ---- F2L triggers ----
    Case { id: "f2l-sexy", group: "F2L Triggers", name: "Sexy Move", alg: "R U R' U'", recognition: "The most useful 4 moves in cubing. Pair setup + insert building block." },
    Case { id: "f2l-sledge", group: "F2L Triggers", name: "Sledgehammer", alg: "R' F R F'", recognition: "Flips an edge while inserting. Sexy move's partner." },
    Case { id: "f2l-right-insert", group: "F2L Triggers", name: "Right Insert", alg: "U R U' R'", recognition: "Pair made on top, slot on the right: one trigger and it's in." },
    Case { id: "f2l-left-insert", group: "F2L Triggers", name: "Left Insert", alg: "U' L' U L", recognition: "Mirror of the right insert for the left slot." },
    Case { id: "f2l-split-pair", group: "F2L Triggers", name: "Split Pair (right)", alg: "R U R' U' R U R'", recognition: "Corner and edge separated on top: hide the corner, pair them, insert." },
    Case { id: "f2l-corner-in-slot", group: "F2L Triggers", name: "Corner in Slot, Edge on Top", alg: "R U' R' U R U' R'", recognition: "Take the corner out while pairing it with the edge, then insert." },
    Case { id: "f2l-edge-in-slot", group: "F2L Triggers", name: "Edge in Slot, Corner on Top", alg: "U R U' R' U' F' U F", recognition: "Pair them up on top first, then insert into the front-right slot." },
    Case { id: "f2l-back-slot", group: "F2L Triggers", name: "Back-Right Slot Insert", alg: "U' R' U R", recognition: "Insert into the back slot without rotating. Rotationless F2L starts here." },
];

pub fn cases_in_group(group: &str) -> Vec<&'static Case> {
    if group == "All" {
        CASES.iter().collect()
    } else {
        CASES.iter().filter(|c| c.group == group).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_is_complete() {
        assert_eq!(cases_in_group("2-Look OLL").len(), 10);
        assert_eq!(cases_in_group("PLL").len(), 21);
        assert_eq!(cases_in_group("F2L Triggers").len(), 8);
        // IDs must be unique: they key the spaced-repetition stats.
        let mut ids: Vec<&str> = CASES.iter().map(|c| c.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CASES.len());
    }
}
