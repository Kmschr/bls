//! Serialization of a [`Save`] back into the text `.bls` format.

use std::io::Write;

use crate::brick::{Brick, Event, Named};
use crate::cp1252::encode_str;
use crate::error::Result;
use crate::escape::expand;
use crate::save::Save;

const BANNER: &str =
    "This is a Blockland save file.  You probably shouldn't modify it cause you'll screw it up.";
const NEWLINE: &str = "\r\n";

/// Write a save to `writer` in the game's on-disk format (CP1252, CRLF).
pub fn write<W: Write>(save: &Save, writer: &mut W) -> Result<()> {
    let mut out: Vec<u8> = Vec::new();

    line(&mut out, BANNER);

    // Description: line count, then each (escaped) line.
    let desc_lines: Vec<&str> = if save.description.is_empty() {
        Vec::new()
    } else {
        save.description.split('\n').collect()
    };
    line(&mut out, &desc_lines.len().to_string());
    for l in &desc_lines {
        line(&mut out, &expand(l));
    }

    // Colorset: 64 lines of "r g b a".
    for c in &save.colors {
        line(
            &mut out,
            &format!("{} {} {} {}", fnum(c.r), fnum(c.g), fnum(c.b), fnum(c.a)),
        );
    }

    // Brick count, then bricks with their extras.
    line(&mut out, &format!("Linecount {}", save.bricks.len()));
    for brick in &save.bricks {
        write_brick(&mut out, brick);
    }

    writer.write_all(&out)?;
    Ok(())
}

fn write_brick(out: &mut Vec<u8>, brick: &Brick) {
    let (x, y, z) = brick.position;
    let base = format!(
        "{name}\" {x} {y} {z} {angle} {baseplate} {color} {print} {cfx} {sfx} {ray} {coll} {rend}",
        name = brick.name,
        x = fnum(x),
        y = fnum(y),
        z = fnum(z),
        angle = brick.angle,
        baseplate = brick.is_baseplate as u8,
        color = brick.color_index,
        print = brick.print.as_deref().unwrap_or(""),
        cfx = brick.color_fx,
        sfx = brick.shape_fx,
        ray = brick.raycasting as u8,
        coll = brick.collision as u8,
        rend = brick.rendering as u8,
    );
    line(out, &base);

    // Extra `+-` lines. The game's loader dispatches these by keyword regardless
    // of order, so we emit them in a stable canonical order.
    if let Some(owner) = brick.owner {
        line(out, &format!("+-OWNER {owner}"));
    }
    let Some(extras) = brick.extras() else { return };
    if let Some(name_tag) = &extras.name_tag {
        line(out, &format!("+-NTOBJECTNAME {name_tag}"));
    }
    for item in &extras.items {
        write_named(out, "ITEM", item);
    }
    for light in &extras.lights {
        write_named(out, "LIGHT", light);
    }
    for emitter in &extras.emitters {
        write_named(out, "EMITTER", emitter);
    }
    for vehicle in &extras.vehicles {
        write_named(out, "VEHICLE", vehicle);
    }
    for event in &extras.events {
        write_event(out, event);
    }
    for raw in &extras.unknown {
        line(out, &format!("+-{raw}"));
    }
}

fn write_named(out: &mut Vec<u8>, keyword: &str, named: &Named) {
    let mut s = format!("+-{keyword} {}\"", named.name);
    for param in &named.params {
        s.push(' ');
        s.push_str(param);
    }
    line(out, &s);
}

fn write_event(out: &mut Vec<u8>, event: &Event) {
    // Always emit four params so the record is the width the game expects.
    let mut params = event.params.clone();
    params.resize(4, String::new());
    let record = format!(
        "+-EVENT\t{index}\t{enabled}\t{input}\t{delay}\t{target}\t{named}\t{output}\t{p0}\t{p1}\t{p2}\t{p3}",
        index = event.index,
        enabled = event.enabled as u8,
        input = event.input,
        delay = event.delay,
        target = event.target,
        named = event.named_target,
        output = event.output,
        p0 = params[0],
        p1 = params[1],
        p2 = params[2],
        p3 = params[3],
    );
    line(out, &record);
}

fn line(out: &mut Vec<u8>, text: &str) {
    encode_str(text, out);
    out.extend_from_slice(NEWLINE.as_bytes());
}

/// Format a float the way Blockland does: shortest decimal, no forced `.0`.
fn fnum(v: f32) -> String {
    v.to_string()
}
