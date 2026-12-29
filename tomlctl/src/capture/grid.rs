//! Reading a terminal grid: a text file of one line per row, holding the
//! characters drawn. Rows and columns are counted from 1 in what is reported,
//! and a column is a cell, so a wide character takes two.

use std::collections::BTreeMap;

use super::{Entry, Report};

/// Judge one state's grid. `declared` is the columns and rows it was captured
/// at, absent when nothing says.
pub(super) fn check(name: &str, text: &str, declared: Option<(f64, f64)>, report: &mut Report) {
    let rows: Vec<Vec<char>> = text.lines().map(cells).collect();
    if let Some(declared) = declared {
        check_size(name, &rows, declared, report);
    }
    check_borders(name, &rows, report);
    check_number_columns(name, &rows, report);
}

fn check_size(name: &str, rows: &[Vec<char>], (width, height): (f64, f64), report: &mut Report) {
    if rows.len() as f64 != height {
        // Nothing is said of single rows: a capture of the wrong height is
        // taken again before its screen is judged.
        let detail = format!("grid has {} rows, declared {height}", rows.len());
        report.faults.push(Entry::new(name, "size", "", detail));
        return;
    }
    let off: Vec<(usize, usize)> = rows
        .iter()
        .map(Vec::len)
        .enumerate()
        .filter(|&(_, len)| len as f64 != width)
        .collect();
    if off.is_empty() {
        return;
    }
    if off.len() == rows.len() {
        let narrowest = off.iter().map(|&(_, len)| len).min().unwrap_or(0);
        let widest = off.iter().map(|&(_, len)| len).max().unwrap_or(0);
        let detail = if narrowest == widest {
            format!("every row is {widest} cells wide, declared {width}")
        } else {
            format!("every row is off: {narrowest} to {widest} cells wide, declared {width}")
        };
        report.faults.push(Entry::new(name, "size", "", detail));
        return;
    }
    for (row, len) in off {
        let locator = format!("row {}", row + 1);
        let detail = format!("{len} cells wide, declared {width}");
        report
            .breaks
            .push(Entry::new(name, "row-width", &locator, detail));
    }
}

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

/// The sides of its cell a box-drawing character reaches, or `None` for any
/// other character. A diagonal reaches none.
fn arms(c: char) -> Option<u8> {
    Some(match c {
        '─' | '━' | '┄' | '┅' | '┈' | '┉' | '╌' | '╍' | '═' | '╼' | '╾' => {
            LEFT | RIGHT
        }
        '│' | '┃' | '┆' | '┇' | '┊' | '┋' | '╎' | '╏' | '║' | '╽' | '╿' => {
            UP | DOWN
        }
        '┌'..='┏' | '╒'..='╔' | '╭' => DOWN | RIGHT,
        '┐'..='┓' | '╕'..='╗' | '╮' => DOWN | LEFT,
        '└'..='┗' | '╘'..='╚' | '╰' => UP | RIGHT,
        '┘'..='┛' | '╛'..='╝' | '╯' => UP | LEFT,
        '├'..='┣' | '╞'..='╠' => UP | DOWN | RIGHT,
        '┤'..='┫' | '╡'..='╣' => UP | DOWN | LEFT,
        '┬'..='┳' | '╤'..='╦' => DOWN | LEFT | RIGHT,
        '┴'..='┻' | '╧'..='╩' => UP | LEFT | RIGHT,
        '┼'..='╋' | '╪'..='╬' => UP | DOWN | LEFT | RIGHT,
        '╴' | '╸' => LEFT,
        '╵' | '╹' => UP,
        '╶' | '╺' => RIGHT,
        '╷' | '╻' => DOWN,
        '╱'..='╳' => 0,
        _ => return None,
    })
}

/// What a scrollbar draws over a border: its thumb, a block element, and the
/// arrows at its ends.
fn is_scrollbar(c: char) -> bool {
    matches!(c, '▀'..='▟' | '▲' | '▼' | '↑' | '↓')
}

fn check_borders(name: &str, rows: &[Vec<char>], report: &mut Report) {
    let at = |row: usize, column: usize| rows.get(row).and_then(|r| r.get(column)).copied();
    let reach = |row, column| at(row, column).and_then(arms);
    let boxes = closed_boxes(rows);
    // By cell, so a character that misses two neighbours is told once.
    let mut broken: BTreeMap<(usize, usize), String> = BTreeMap::new();

    for (row, line) in rows.iter().enumerate() {
        for (column, &c) in line.iter().enumerate() {
            let Some(here) = arms(c) else { continue };
            for (next_row, next_column, towards, back) in
                [(row, column + 1, RIGHT, LEFT), (row + 1, column, DOWN, UP)]
            {
                if let Some(next) = reach(next_row, next_column)
                    && !meet(here, next, towards, back)
                    && !boxes.iter().any(|b| {
                        let (one, other) = ((row, column), (next_row, next_column));
                        b.covers(one, here, other) || b.covers(other, next, one)
                    })
                {
                    let next = rows[next_row][next_column];
                    broken
                        .entry((next_row, next_column))
                        .or_insert_with(|| format!("`{next}` does not meet the `{c}` beside it"));
                }
            }
            let (gap, below) = (row + 1, row + 2);
            if here & DOWN != 0 && reach(below, column).is_some_and(|b| b & UP != 0) {
                let what = match at(gap, column) {
                    Some(c) if arms(c).is_some() || is_scrollbar(c) => continue,
                    Some(c) if c.is_whitespace() => "a space".to_string(),
                    Some(c) => format!("`{c}`"),
                    None => "nothing".to_string(),
                };
                let detail = format!("{what} where the rows above and below hold a border");
                broken.insert((gap, column), detail);
            }
        }
    }
    for ((row, column), detail) in broken {
        let locator = format!("row {}, column {}", row + 1, column + 1);
        report
            .breaks
            .push(Entry::new(name, "border", &locator, detail));
    }
}

/// Whether two neighbours agree on the side they share: both reach it or
/// neither does. A straight line that stops at the side of one crossing it, as
/// a rule drawn from border to border does, is a line that ends there.
fn meet(here: u8, next: u8, towards: u8, back: u8) -> bool {
    const FLAT: u8 = LEFT | RIGHT;
    const UPRIGHT: u8 = UP | DOWN;
    if here == 0 || next == 0 {
        return true;
    }
    let crossing = matches!((here, next), (FLAT, UPRIGHT) | (UPRIGHT, FLAT));
    crossing || (here & towards != 0) == (next & back != 0)
}

/// A box whose four corners are joined, by its first and last row and column.
struct ClosedBox {
    top: usize,
    bottom: usize,
    left: usize,
    right: usize,
}

impl ClosedBox {
    fn holds(&self, (row, column): (usize, usize)) -> bool {
        (self.top..=self.bottom).contains(&row) && (self.left..=self.right).contains(&column)
    }

    /// Whether `edge` is this box's corner or plain side and its neighbour
    /// `other` lies outside, where the box may hide the rest of a line. A joint
    /// in a side still has to meet what is beside it.
    fn covers(&self, edge: (usize, usize), arms: u8, other: (usize, usize)) -> bool {
        arms.count_ones() <= 2 && self.holds(edge) && !self.holds(other)
    }
}

/// The boxes of a grid with nothing drawn over their borders but a title in a
/// level side or a scrollbar in an upright one.
fn closed_boxes(rows: &[Vec<char>]) -> Vec<ClosedBox> {
    const TOP_LEFT: u8 = DOWN | RIGHT;
    const TOP_RIGHT: u8 = DOWN | LEFT;
    const BOTTOM_LEFT: u8 = UP | RIGHT;
    const BOTTOM_RIGHT: u8 = UP | LEFT;
    let reach = |row: usize, column: usize| rows[row].get(column).copied().and_then(arms);
    // The first corner right of a cell, past any title, when it is the one asked for.
    let along = |row: usize, column: usize, corner: u8| {
        (column + 1..rows[row].len())
            .find(|&c| {
                matches!(
                    reach(row, c),
                    Some(TOP_LEFT | TOP_RIGHT | BOTTOM_LEFT | BOTTOM_RIGHT)
                )
            })
            .filter(|&c| reach(row, c) == Some(corner))
    };
    let upright = |row: usize, column: usize| {
        reach(row, column).is_some_and(|a| a & UP != 0 && a & DOWN != 0)
            || rows[row].get(column).copied().is_some_and(is_scrollbar)
    };
    // The cell that ends the upright side below a cell, when it is the corner asked for.
    let down = |row: usize, column: usize, corner: u8| {
        (row + 1..rows.len())
            .find(|&r| !upright(r, column))
            .filter(|&r| reach(r, column) == Some(corner))
    };

    let mut boxes = Vec::new();
    for (top, line) in rows.iter().enumerate() {
        for left in 0..line.len() {
            if reach(top, left) == Some(TOP_LEFT)
                && let Some(right) = along(top, left, TOP_RIGHT)
                && let Some(bottom) = down(top, left, BOTTOM_LEFT)
                && down(top, right, BOTTOM_RIGHT) == Some(bottom)
                && along(bottom, left, BOTTOM_RIGHT) == Some(right)
            {
                boxes.push(ClosedBox {
                    top,
                    bottom,
                    left,
                    right,
                });
            }
        }
    }
    boxes
}

/// How many numbers must share a right edge to make a column.
const COLUMN: usize = 3;

/// A number's row, and its first and last cell.
struct Number {
    row: usize,
    left: usize,
    right: usize,
}

fn check_number_columns(name: &str, rows: &[Vec<char>], report: &mut Report) {
    let mut block = Vec::new();
    for (row, line) in rows.iter().enumerate() {
        if is_divider(line) {
            check_block(name, &block, report);
            block.clear();
        } else {
            numbers(row, line, &mut block);
        }
    }
    check_block(name, &block, report);
}

/// A row that ends one table and starts another: empty but for lines, or
/// drawn from corner to corner, with or without a title in it.
fn is_divider(line: &[char]) -> bool {
    let mut drawn = line.iter().filter(|c| !c.is_whitespace()).map(|&c| arms(c));
    let flat = |a: Option<Option<u8>>| a.flatten().is_some_and(|a| a & (LEFT | RIGHT) != 0);
    drawn.clone().all(|a| a.is_some()) || (flat(drawn.next()) && flat(drawn.next_back()))
}

fn numbers(row: usize, line: &[char], into: &mut Vec<Number>) {
    let apart = |c: &char| c.is_whitespace() || arms(*c).is_some() || is_scrollbar(*c);
    let mut left = 0;
    for word in line.split(apart) {
        if is_number(word) {
            let right = left + word.len() - 1;
            into.push(Number { row, left, right });
        }
        left += word.len() + 1;
    }
}

fn is_number(word: &[char]) -> bool {
    let word = match word {
        ['+' | '-' | '−', rest @ ..] => rest,
        _ => word,
    };
    let word = match word {
        [rest @ .., '%'] => rest,
        _ => word,
    };
    let digit = |c: Option<&char>| c.is_some_and(char::is_ascii_digit);
    digit(word.first())
        && digit(word.last())
        && word
            .iter()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
}

/// Tell each number that ends one or two cells off a column of its block.
fn check_block(name: &str, block: &[Number], report: &mut Report) {
    let mut edges: BTreeMap<usize, Vec<&Number>> = BTreeMap::new();
    for number in block {
        edges.entry(number.right).or_default().push(number);
    }
    let column = |edge: Option<usize>| {
        edge.and_then(|e| edges.get(&e))
            .filter(|c| c.len() >= COLUMN)
    };
    for number in block {
        if column(Some(number.right)).is_some() {
            continue;
        }
        let right = number.right;
        let near = [
            (1, "right", right.checked_sub(1)),
            (1, "left", right.checked_add(1)),
            (2, "right", right.checked_sub(2)),
            (2, "left", right.checked_add(2)),
        ];
        let off = near.into_iter().find(|&(_, _, edge)| {
            column(edge).is_some_and(|members| {
                // A row that already has its number there holds this one in
                // another column. Members that all start where this number does
                // may as well be aligned on the left, as 9, 10, 11 and 12 are.
                members.iter().all(|m| m.row != number.row)
                    && members.iter().any(|m| m.left != number.left)
            })
        });
        if let Some((by, side, _)) = off {
            let cells = if by == 1 { "cell" } else { "cells" };
            report.evidence.push(Entry::new(
                name,
                "number-column",
                &format!("row {}", number.row + 1),
                format!("ends {by} {cells} {side} of its column"),
            ));
        }
    }
}

/// The row's cells, a wide character repeated in its second cell and a mark
/// that draws over the character before it left out.
fn cells(line: &str) -> Vec<char> {
    const JOINER: char = '\u{200D}';
    const EMOJI_STYLE: char = '\u{FE0F}';
    let mut cells = Vec::with_capacity(line.len());
    let mut last_width = 0;
    let mut joined = false;
    for c in line.chars() {
        let after_joiner = std::mem::replace(&mut joined, c == JOINER);
        if within(ZERO_WIDTH, c) {
            if c == EMOJI_STYLE
                && last_width == 1
                && let Some(&base) = cells.last()
            {
                cells.push(base);
                last_width = 2;
            }
            continue;
        }
        let skin_tone = matches!(c, '\u{1F3FB}'..='\u{1F3FF}');
        if last_width == 2 && (after_joiner || skin_tone) {
            continue;
        }
        last_width = if within(WIDE, c) { 2 } else { 1 };
        cells.extend(std::iter::repeat_n(c, last_width));
    }
    cells
}

fn within(ranges: &[(u32, u32)], c: char) -> bool {
    let c = u32::from(c);
    let after = ranges.partition_point(|&(first, _)| first <= c);
    after > 0 && c <= ranges[after - 1].1
}

/// Marks of the common scripts, joiners and variation selectors. Sorted, as
/// `within` needs.
const ZERO_WIDTH: &[(u32, u32)] = &[
    (0x0300, 0x036F),
    (0x0483, 0x0489),
    (0x0591, 0x05BD),
    (0x0610, 0x061A),
    (0x064B, 0x065F),
    (0x0670, 0x0670),
    (0x0900, 0x0902),
    (0x093C, 0x093C),
    (0x0941, 0x0948),
    (0x094D, 0x094D),
    (0x0E31, 0x0E31),
    (0x0E34, 0x0E3A),
    (0x0E47, 0x0E4E),
    (0x1160, 0x11FF),
    (0x1AB0, 0x1AFF),
    (0x1DC0, 0x1DFF),
    (0x200B, 0x200F),
    (0x2060, 0x2060),
    (0x20D0, 0x20FF),
    (0x3099, 0x309A),
    (0xFE00, 0xFE0F),
    (0xFE20, 0xFE2F),
    (0xFEFF, 0xFEFF),
    (0xE0100, 0xE01EF),
];

/// East Asian Wide and Fullwidth of Unicode 16, which hold every character
/// that is an emoji by default but the flag letters, whose pairs come to two
/// cells anyway. Unassigned gaps are merged over. Sorted, as `within` needs.
const WIDE: &[(u32, u32)] = &[
    (0x1100, 0x115F),
    (0x231A, 0x231B),
    (0x2329, 0x232A),
    (0x23E9, 0x23EC),
    (0x23F0, 0x23F0),
    (0x23F3, 0x23F3),
    (0x25FD, 0x25FE),
    (0x2614, 0x2615),
    (0x2630, 0x2637),
    (0x2648, 0x2653),
    (0x267F, 0x267F),
    (0x268A, 0x268F),
    (0x2693, 0x2693),
    (0x26A1, 0x26A1),
    (0x26AA, 0x26AB),
    (0x26BD, 0x26BE),
    (0x26C4, 0x26C5),
    (0x26CE, 0x26CE),
    (0x26D4, 0x26D4),
    (0x26EA, 0x26EA),
    (0x26F2, 0x26F3),
    (0x26F5, 0x26F5),
    (0x26FA, 0x26FA),
    (0x26FD, 0x26FD),
    (0x2705, 0x2705),
    (0x270A, 0x270B),
    (0x2728, 0x2728),
    (0x274C, 0x274C),
    (0x274E, 0x274E),
    (0x2753, 0x2755),
    (0x2757, 0x2757),
    (0x2795, 0x2797),
    (0x27B0, 0x27B0),
    (0x27BF, 0x27BF),
    (0x2B1B, 0x2B1C),
    (0x2B50, 0x2B50),
    (0x2B55, 0x2B55),
    (0x2E80, 0x303E),
    (0x3041, 0x3247),
    (0x3250, 0xA4C6),
    (0xA960, 0xA97C),
    (0xAC00, 0xD7A3),
    (0xF900, 0xFAFF),
    (0xFE10, 0xFE19),
    (0xFE30, 0xFE6B),
    (0xFF01, 0xFF60),
    (0xFFE0, 0xFFE6),
    (0x16FE0, 0x1B2FB),
    (0x1D300, 0x1D376),
    (0x1F004, 0x1F004),
    (0x1F0CF, 0x1F0CF),
    (0x1F18E, 0x1F18E),
    (0x1F191, 0x1F19A),
    (0x1F200, 0x1F320),
    (0x1F32D, 0x1F335),
    (0x1F337, 0x1F37C),
    (0x1F37E, 0x1F393),
    (0x1F3A0, 0x1F3CA),
    (0x1F3CF, 0x1F3D3),
    (0x1F3E0, 0x1F3F0),
    (0x1F3F4, 0x1F3F4),
    (0x1F3F8, 0x1F43E),
    (0x1F440, 0x1F440),
    (0x1F442, 0x1F4FC),
    (0x1F4FF, 0x1F53D),
    (0x1F54B, 0x1F54E),
    (0x1F550, 0x1F567),
    (0x1F57A, 0x1F57A),
    (0x1F595, 0x1F596),
    (0x1F5A4, 0x1F5A4),
    (0x1F5FB, 0x1F64F),
    (0x1F680, 0x1F6C5),
    (0x1F6CC, 0x1F6CC),
    (0x1F6D0, 0x1F6D2),
    (0x1F6D5, 0x1F6DF),
    (0x1F6EB, 0x1F6EC),
    (0x1F6F4, 0x1F6FC),
    (0x1F7E0, 0x1F7F0),
    (0x1F90C, 0x1F93A),
    (0x1F93C, 0x1F945),
    (0x1F947, 0x1F9FF),
    (0x1FA70, 0x1FAF8),
    (0x20000, 0x3FFFD),
];
