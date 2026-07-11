//! Parsing of the text `.bls` format into a [`Save`].

use std::io::BufRead;

use crate::brick::{Brick, Event, Named};
use crate::color::Color;
use crate::cp1252::decode_byte;
use crate::error::{Error, Result};
use crate::escape::collapse;
use crate::save::Save;

const MAGIC_PREFIX: &str = "This is a Blockland save file";
const MAX_DESCRIPTION_LINES: usize = 1000;

/// Read a whole save from a buffered source.
pub fn read<R: BufRead>(reader: R) -> Result<Save> {
    let mut lines = Cp1252Lines::new(reader);

    // Line 1: the "you'll screw it up" banner. Tolerate anything, but a genuine
    // save always starts with the banner, so use it as a sanity check.
    let banner = lines.require("expected save banner")?;
    if !banner.starts_with(MAGIC_PREFIX) {
        return Err(Error::format("missing Blockland save banner on first line"));
    }

    // Description: a line count followed by that many lines.
    let count_line = lines.require("expected description line count")?;
    let description_lines: usize = count_line.trim().parse().unwrap_or(0);
    if description_lines > MAX_DESCRIPTION_LINES {
        return Err(Error::format("description is unreasonably long"));
    }
    let mut description = String::new();
    for i in 0..description_lines {
        if i > 0 {
            description.push('\n');
        }
        let raw = lines.require("expected description line")?;
        description.push_str(&collapse(&raw));
    }

    // Colorset: exactly 64 "r g b a" lines.
    let mut colors = [Color::BLACK; 64];
    for color in colors.iter_mut() {
        let line = lines.require("expected color line")?;
        let mut f = line.split_whitespace();
        *color = Color {
            r: parse_f32(f.next()),
            g: parse_f32(f.next()),
            b: parse_f32(f.next()),
            a: parse_f32(f.next()),
        };
    }

    // Everything after is the brick section.
    let mut bricks: Vec<Brick> = Vec::new();
    for line in lines {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("+-") {
            if let Some(brick) = bricks.last_mut() {
                parse_extra(brick, rest);
            }
            // A stray extra before any brick is ignored, matching the game.
        } else if line.starts_with("Linecount ") {
            // Claimed brick count; we recompute it on write, so skip it.
            continue;
        } else {
            bricks.push(parse_base(&line)?);
        }
    }

    Ok(Save { description, colors, bricks })
}

/// Parse a base brick line (everything up to the first `+-` extra).
fn parse_base(line: &str) -> Result<Brick> {
    let quote = line
        .find('"')
        .ok_or_else(|| Error::format(format!("brick line missing '\"': {line:?}")))?;
    let name = line[..quote].to_string();

    let mut chars = line[quote + 1..].chars();
    if chars.next() != Some(' ') {
        return Err(Error::format(format!("expected space after brick name: {line:?}")));
    }
    let mut f = Fields(chars);

    let position = (parse_f32(Some(&f.word())), parse_f32(Some(&f.word())), parse_f32(Some(&f.word())));
    let angle = parse_i32(&f.word()) as u8;
    let is_baseplate = parse_bool(&f.word());
    let color_index = parse_i32(&f.word()) as u8;
    let print = f.word();
    let color_fx = parse_i32(&f.word()) as u8;
    let shape_fx = parse_i32(&f.word()) as u8;
    let raycasting = parse_bool(&f.word());
    let collision = parse_bool(&f.word());
    let rendering = parse_bool(&f.word());

    Ok(Brick {
        name,
        position,
        angle,
        is_baseplate,
        color_index,
        print: if print.is_empty() { None } else { Some(print) },
        color_fx,
        shape_fx,
        raycasting,
        collision,
        rendering,
        owner: None,
        extras: None,
    })
}

/// Dispatch a `+-` extra line (prefix already stripped) onto its brick.
fn parse_extra(brick: &mut Brick, rest: &str) {
    let (keyword, payload) = match rest.find([' ', '\t']) {
        Some(i) => (&rest[..i], &rest[i + 1..]),
        None => (rest, ""),
    };

    // Owner is near-universal, so set it inline without allocating extras.
    if keyword == "OWNER" {
        match payload.trim().parse::<u64>() {
            Ok(id) => brick.owner = Some(id),
            Err(_) => brick.extras_mut().unknown.push(rest.to_string()),
        }
        return;
    }

    let extras = brick.extras_mut();
    match keyword {
        "NTOBJECTNAME" => extras.name_tag = Some(payload.to_string()),
        "ITEM" => extras.items.push(parse_named(payload)),
        "LIGHT" => extras.lights.push(parse_named(payload)),
        "EMITTER" => extras.emitters.push(parse_named(payload)),
        "VEHICLE" => extras.vehicles.push(parse_named(payload)),
        "EVENT" => extras.events.push(parse_event(payload)),
        _ => extras.unknown.push(rest.to_string()),
    }
}

/// Parse a `<name>" <params...>` payload shared by ITEM/LIGHT/EMITTER/VEHICLE.
fn parse_named(payload: &str) -> Named {
    match payload.find('"') {
        Some(q) => {
            let name = payload[..q].to_string();
            let params = payload[q + 1..].split_whitespace().map(String::from).collect();
            Named { name, params }
        }
        None => Named { name: payload.trim().to_string(), params: Vec::new() },
    }
}

/// Parse a tab-separated EVENT payload.
fn parse_event(payload: &str) -> Event {
    let f: Vec<&str> = payload.split('\t').collect();
    let get = |i: usize| f.get(i).copied().unwrap_or("");
    Event {
        index: get(0).parse().unwrap_or(0),
        enabled: parse_bool(get(1)),
        input: get(2).to_string(),
        delay: parse_i32(get(3)),
        target: get(4).to_string(),
        named_target: get(5).to_string(),
        output: get(6).to_string(),
        params: f.get(7..).unwrap_or(&[]).iter().map(|s| s.to_string()).collect(),
    }
}

/// Splits a string into space-terminated words, consuming one trailing space per
/// word. This preserves empty fields written as double spaces (e.g. an absent
/// print name), which `split_whitespace` would collapse away.
struct Fields<'a>(std::str::Chars<'a>);

impl Fields<'_> {
    fn word(&mut self) -> String {
        let mut s = String::new();
        for c in &mut self.0 {
            if c == ' ' {
                break;
            }
            s.push(c);
        }
        s
    }
}

fn parse_f32(s: Option<&str>) -> f32 {
    s.and_then(|s| s.parse().ok()).unwrap_or(0.0)
}

fn parse_i32(s: &str) -> i32 {
    s.parse().unwrap_or(0)
}

fn parse_bool(s: &str) -> bool {
    parse_i32(s) != 0
}

/// Reads CP1252 bytes line by line, stripping a trailing `\r\n` or `\n` and
/// decoding each byte to a `char`.
struct Cp1252Lines<R> {
    reader: R,
    buf: Vec<u8>,
}

impl<R: BufRead> Cp1252Lines<R> {
    fn new(reader: R) -> Self {
        Cp1252Lines { reader, buf: Vec::new() }
    }

    fn require(&mut self, what: &str) -> Result<String> {
        self.next().unwrap_or_else(|| Err(Error::format(what.to_string())))
    }
}

impl<R: BufRead> Iterator for Cp1252Lines<R> {
    type Item = Result<String>;

    fn next(&mut self) -> Option<Self::Item> {
        self.buf.clear();
        match self.reader.read_until(b'\n', &mut self.buf) {
            Ok(0) => None,
            Ok(_) => {
                if self.buf.last() == Some(&b'\n') {
                    self.buf.pop();
                    if self.buf.last() == Some(&b'\r') {
                        self.buf.pop();
                    }
                }
                Some(Ok(self.buf.iter().map(|&b| decode_byte(b)).collect()))
            }
            Err(e) => Some(Err(Error::Io(e))),
        }
    }
}
