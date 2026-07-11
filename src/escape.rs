//! Blockland's backslash escape scheme, used only by the save description.
//!
//! The game stores the description with `\x##` byte escapes, `\c#` color-code
//! escapes and the usual `\r \n \t \\`. [`collapse`] turns the on-disk form into
//! real characters; [`expand`] is its best-effort inverse for writing.

use crate::cp1252::BYTE_TO_CHAR;

/// Decode an escaped description string into real characters.
pub fn collapse(src: &str) -> String {
    let mut dst = String::with_capacity(src.len());
    let mut chars = src.chars();
    // Not a `for` loop: `collapse_one` needs to advance `chars` mid-iteration.
    #[allow(clippy::while_let_on_iterator)]
    while let Some(c) = chars.next() {
        if c == '\\' {
            collapse_one(&mut dst, &mut chars);
        } else {
            dst.push(c);
        }
    }
    dst
}

fn collapse_one(dst: &mut String, chars: &mut impl Iterator<Item = char>) {
    match chars.next() {
        Some('x') => {
            let hex1 = chars.next();
            let hex2 = chars.next();
            match (hex1, hex2) {
                (Some(a), Some(b)) => {
                    let src: String = [a, b].iter().collect();
                    match u8::from_str_radix(&src, 16) {
                        Ok(byte) => dst.push(BYTE_TO_CHAR[usize::from(byte)]),
                        Err(_) => {
                            dst.push_str("\\x");
                            dst.push(a);
                            dst.push(b);
                        }
                    }
                }
                (Some(a), None) => {
                    dst.push_str("\\x");
                    dst.push(a);
                }
                _ => dst.push_str("\\x"),
            }
        }
        Some('c') => match chars.next() {
            Some('r') => dst.push('\u{0f}'),
            Some('p') => dst.push('\u{10}'),
            Some('o') => dst.push('\u{11}'),
            Some('0') => {
                if dst.is_empty() {
                    dst.push('\u{02}');
                }
                dst.push('\u{01}');
            }
            Some('1') => dst.push('\u{03}'),
            Some('2') => dst.push('\u{04}'),
            Some('3') => dst.push('\u{05}'),
            Some('4') => dst.push('\u{06}'),
            Some('5') => dst.push('\u{07}'),
            Some('6') => dst.push('\u{0b}'),
            Some('7') => dst.push('\u{0c}'),
            Some('8') => dst.push('\u{0e}'),
            Some(other) => {
                dst.push_str("\\c");
                dst.push(other);
            }
            None => dst.push_str("\\c"),
        },
        Some('r') => dst.push('\r'),
        Some('n') => dst.push('\n'),
        Some('t') => dst.push('\t'),
        Some(other) => dst.push(other),
        None => dst.push('\\'),
    }
}

/// Best-effort inverse of [`collapse`], for a single description line.
///
/// Newlines are handled by line-splitting at a higher level, so they are not
/// escaped here.
pub fn expand(src: &str) -> String {
    let mut dst = String::with_capacity(src.len());
    for c in src.chars() {
        match c {
            '\\' => dst.push_str("\\\\"),
            '\r' => dst.push_str("\\r"),
            '\t' => dst.push_str("\\t"),
            '\u{0f}' => dst.push_str("\\cr"),
            '\u{10}' => dst.push_str("\\cp"),
            '\u{11}' => dst.push_str("\\co"),
            '\u{01}' => dst.push_str("\\c0"),
            '\u{03}' => dst.push_str("\\c1"),
            '\u{04}' => dst.push_str("\\c2"),
            '\u{05}' => dst.push_str("\\c3"),
            '\u{06}' => dst.push_str("\\c4"),
            '\u{07}' => dst.push_str("\\c5"),
            '\u{0b}' => dst.push_str("\\c6"),
            '\u{0c}' => dst.push_str("\\c7"),
            '\u{0e}' => dst.push_str("\\c8"),
            _ => dst.push(c),
        }
    }
    dst
}
