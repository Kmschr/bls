# bls

Read and write [Blockland](https://blockland.us) `.bls` save files.

Parses a whole save into an owned model: description, the 64-color set, and a list of bricks. Each brick holds its base attributes plus any attached extra data: owner, name tag, item spawns, lights, emitters, vehicles, and events. Unrecognized `+-` lines are kept verbatim so read then write round-trips losslessly.

Blockland stores saves as Windows-1252 text with CRLF line endings. `bls` deals with that for you and hands back normal Rust `String`s.

## Usage

```rust
use bls::Save;

let save = Save::from_path("House.bls")?;

for brick in &save.bricks {
    println!("{} at {:?}", brick.name, brick.position);

    if let Some(print) = &brick.print {
        println!("  print: {print}");
    }
    for item in &brick.items {
        println!("  item: {}", item.name);
    }
    for event in &brick.events {
        println!("  event: {} -> {}", event.input, event.output);
    }
}

// Edit and write back.
let mut save = save;
save.bricks.push(bls::Brick::new("1x1"));
save.to_path("House_edited.bls")?;
# Ok::<(), bls::Error>(())
```

Run the bundled example against a save:

```
cargo run --example info -- path/to/Save.bls
```

## Model

- `Save { description, colors: [Color; 64], bricks: Vec<Brick> }`
- `Brick`: public base fields (`name`, `position`, `angle`, `is_baseplate`, `color_index`, `print`, `color_fx`, `shape_fx`, `raycasting`, `collision`, `rendering`, `owner`). The rarer `+-` extras (`name_tag`, `items`, `lights`, `emitters`, `vehicles`, `events`, `unknown`) live in a boxed `BrickExtras`, read via accessor methods (`brick.events()`, `brick.items()`, ...) that return empty when absent, and built via `brick.extras_mut()`.
- `Event { index, enabled, input, delay, target, named_target, output, params }`
- `Item`, `Light`, `Emitter`, `Vehicle` are aliases of `Named { name, params }`: the datablock name plus its raw parameter fields.

## Notes

- Extras are boxed because in real saves well under 10% of bricks carry any, so a bare brick stays small (`Option<Box<BrickExtras>>`, `None` for the common case). Owner is kept inline since server saves stamp one on nearly every brick.
- Prints sit on `Brick::print` (`None` when absent). `Save::prints()` iterates every print name in the save.
- ITEM/LIGHT/EMITTER/VEHICLE parameters stay as raw strings. Their per-datablock meaning isn't fully documented.
- Writing emits the game's format (CP1252, CRLF, `Linecount`). Output is semantically identical to the input but not byte-for-byte: floats and trailing spaces get normalized.

## Docs

[`docs/`](docs/) has field notes on how `.bls` saves behave in the wild, from analyzing 223 real builds: [format quirks](docs/format-notes.md), [event patterns](docs/events.md), and [common items/lights/vehicles/prints](docs/content.md). Regenerate the stats with `cargo run --release --example analyze -- <dir>`.

## License

MIT
