# Blockland save notes

Field notes on how `.bls` saves actually behave, from parsing a pile of real
ones while building this library. Less "the format on paper", more "the stuff
that bit me".

- [format-notes.md](format-notes.md): quirks that break naive parsers.
- [events.md](events.md): what people wire up, and the patterns that repeat.
- [content.md](content.md): common items, lights, vehicles, emitters, prints.

## The sample

223 saves. The set skews toward builds worth keeping: City RPGs, medieval RPs,
block parties, arcades, minigames. Freebuilds are underrepresented, so numbers
lean "server build" not "someone messing around".

| metric | value |
|--------|------:|
| total bricks | 22,224,939 |
| bricks with events | 212,368 |
| events | 1,114,874 |
| item spawns | 8,181 |
| lights | 12,525 |
| emitters | 26,260 |
| vehicles | 2,014 |
| print faces | 2,469,351 |

Every table below is copied straight from the `analyze` example:

```
cargo run --release --example analyze -- /path/to/Builds/Blockland 30
```
