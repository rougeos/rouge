//! A sign-in name on the plain sign-in screen (T2326; lock.rs, `name`).
//!
//! The compositor draws no text, and this is no start of it: the full name, in the
//! system's letters, comes with the program that draws the locked screen. This is
//! what is seen without that program. A sign-in name has 38 characters to choose
//! from (greet.rs, `is_name`), and these are they, in dots, with two marks that say
//! that there is somebody before or after.

/// Characters, and for each nine rows of five dots, with a column between two. The
/// line that they stand on is under the seventh.
type Block = (&'static str, [&'static str; ROWS]);

const ROWS: usize = 9;
/// From one character to the next.
const STEP: usize = 6;
/// A dot's side, in points.
const DOT: f64 = 2.0;
/// The height of a name, in points.
pub const HEIGHT: f64 = ROWS as f64 * DOT;

#[rustfmt::skip]
const BLOCKS: [Block; 3] = [
    ("abcdefghijklm", [
        "..... #.... ..... ....# ..... ..##. ..... #.... ..#.. ...#. #.... .##.. .....",
        "..... #.... ..... ....# ..... .#... ..... #.... ..... ..... #.... ..#.. .....",
        ".###. ####. .#### .#### .###. ####. .#### ####. .##.. ..##. #..#. ..#.. ####.",
        "....# #...# #.... #...# #...# .#... #...# #...# ..#.. ...#. #.#.. ..#.. #.#.#",
        ".#### #...# #.... #...# ##### .#... #...# #...# ..#.. ...#. ##... ..#.. #.#.#",
        "#...# #...# #.... #...# #.... .#... #...# #...# ..#.. ...#. #.#.. ..#.. #.#.#",
        ".#### ####. .#### .#### .#### .#... .#### #...# .###. ...#. #..#. .###. #.#.#",
        "..... ..... ..... ..... ..... ..... ....# ..... ..... ...#. ..... ..... .....",
        "..... ..... ..... ..... ..... ..... .###. ..... ..... .##.. ..... ..... .....",
    ]),
    ("nopqrstuvwxyz", [
        "..... ..... ..... ..... ..... ..... .#... ..... ..... ..... ..... ..... .....",
        "..... ..... ..... ..... ..... ..... .#... ..... ..... ..... ..... ..... .....",
        "####. .###. ####. .#### #.##. .#### ####. #...# #...# #.#.# #...# #...# #####",
        "#...# #...# #...# #...# ##..# #.... .#... #...# #...# #.#.# .#.#. #...# ...#.",
        "#...# #...# #...# #...# #.... .###. .#... #...# #...# #.#.# ..#.. #...# ..#..",
        "#...# #...# #...# #...# #.... ....# .#... #...# .#.#. #.#.# .#.#. #...# .#...",
        "#...# .###. ####. .#### #.... ####. ..##. .#### ..#.. .#.#. #...# .#### #####",
        "..... ..... #.... ....# ..... ..... ..... ..... ..... ..... ..... ....# .....",
        "..... ..... #.... ....# ..... ..... ..... ..... ..... ..... ..... .###. .....",
    ]),
    ("0123456789_-<>", [
        ".###. ..#.. .###. ####. ...#. ##### .###. ##### .###. .###. ..... ..... ..... .....",
        "#...# .##.. #...# ....# ..##. #.... #.... ....# #...# #...# ..... ..... ...#. .#...",
        "#..## ..#.. ....# ....# .#.#. ####. #.... ...#. #...# #...# ..... ..... ..#.. ..#..",
        "#.#.# ..#.. ...#. .###. #..#. ....# ####. ..#.. .###. .#### ..... ..... .#... ...#.",
        "##..# ..#.. ..#.. ....# ##### ....# #...# ..#.. #...# ....# ..... .###. #.... ....#",
        "#...# ..#.. .#... ....# ...#. #...# #...# ..#.. #...# ....# ..... ..... .#... ...#.",
        ".###. .###. ##### ####. ...#. .###. .###. ..#.. .###. .###. ##### ..... ..#.. ..#..",
        "..... ..... ..... ..... ..... ..... ..... ..... ..... ..... ..... ..... ...#. .#...",
        "..... ..... ..... ..... ..... ..... ..... ..... ..... ..... ..... ..... ..... .....",
    ]),
];

/// How wide `text` is, in points.
pub fn width(text: &str) -> f64 {
    (text.len() * STEP).saturating_sub(1) as f64 * DOT
}

/// Whether there is a dot of `text` at `x`, `y`, in points from its corner. What is
/// none of the characters is a space.
pub fn is_dot(text: &str, x: f64, y: f64) -> bool {
    let (column, row) = ((x / DOT) as usize, (y / DOT) as usize);
    let Some(c) = text.as_bytes().get(column / STEP) else { return false };
    BLOCKS.iter().any(|(of, rows)| {
        let at = of.bytes().position(|b| b == *c).map(|n| n * STEP + column % STEP);
        at.and_then(|at| rows.get(row)?.as_bytes().get(at)).is_some_and(|b| *b == b'#')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(text: &str) -> Vec<String> {
        let columns = (width(text) / DOT) as usize;
        let at = |n: usize| (n as f64 + 0.5) * DOT;
        (0..ROWS).map(|y| (0..columns).map(|x| if is_dot(text, at(x), at(y)) { '#' } else { '.' }).collect()).collect()
    }

    #[test]
    fn a_name_is_drawn_as_its_letters() {
        // (What is none of the characters is a space.)
        let rows = [
            "...#......................#..",
            ".........................##..",
            "..##........####..........#..",
            "...#........#...#.........#..",
            "...#........#...#.........#..",
            "...#........#...#.........#..",
            "...#..#####.####.........###.",
            "...#........#................",
            ".##.........#................",
        ];
        assert_eq!(drawn("j_p 1"), rows);
        assert_eq!((width(""), width("a"), drawn("").concat()), (0.0, 10.0, String::new()));
    }

    #[test]
    fn every_character_of_a_name_is_there_once() {
        let all: String = BLOCKS.iter().map(|(of, _)| *of).collect();
        assert_eq!(all.len(), 40);
        for c in ('a'..='z').chain('0'..='9').chain(['_', '-', '<', '>']) {
            assert_eq!(all.matches(c).count(), 1, "{c}");
        }
        for (of, rows) in &BLOCKS {
            for row in rows {
                assert_eq!(row.len(), of.len() * STEP - 1, "{of}: {row}");
            }
        }
        let mut each: Vec<_> = all.chars().map(|c| drawn(&c.to_string())).collect();
        assert!(each.iter().all(|rows| rows.iter().any(|r| r.contains('#'))));
        each.sort();
        each.dedup();
        assert_eq!(each.len(), all.len(), "no two look the same");
    }
}
