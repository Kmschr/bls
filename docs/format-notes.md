# Format notes

`.bls` is line-based text, but enough quirks that a naive splitter gets it wrong.
The ones that actually bite:

## Encoding and lines

- **Windows-1252**, not UTF-8. Mostly ASCII, but descriptions and datablock
  names carry high bytes (accents, curly quotes). Decoding as UTF-8 mangles them.
- **CRLF** endings. Strip both bytes, not just `\n`.
- First line is a fixed banner. Real saves always start with it, so it doubles as
  a cheap format check.

## Layout

```
<banner>
<description line count>
<description lines...>       backslash-escaped
<64 color lines>            "r g b a", 0.0..1.0
Linecount <n>
<brick><extras><brick><extras>...
```

`Linecount` is a hint, not gospel. It can sit in odd spots and be wrong. Count
the bricks you actually read.

## The base brick line

```
1x1" -129.25 -65.75 0.3 0 1 0  0 0 1 1 1
```

After the name and its closing `"`:
`x y z  angle  isBaseplate  colorIndex  print  colorFX  shapeFX  raycasting  collision  rendering`.

Two traps:

- **Empty print is a double space** (the `0  0` above: color index, empty print,
  colorFX). Split-on-whitespace collapses it and shifts every later field by one.
  Consume exactly one space per field instead.
- **Floats are minimal**: `0.3`, `16`, `-114.5`. No trailing `.0`, no fixed
  width.

Prints live on this line, so there's no separate print record. Non-empty print
field = print brick.

## The `+-` extras

Each brick can be trailed by any number of `+-` lines:

| tag | payload |
|-----|---------|
| `+-OWNER` | BL_ID |
| `+-NTOBJECTNAME` | name tag used as an event target |
| `+-ITEM` | `name" p0 p1 p2` |
| `+-LIGHT` | `name"` |
| `+-EMITTER` | `name" dir` |
| `+-VEHICLE` | `name" p0` |
| `+-EVENT` | tab-separated, 11 fields |

Gotchas:

- **Order doesn't matter.** The game dispatches by keyword. Owned bricks tend to
  put `OWNER` first, but don't rely on it.
- **`OWNER` is nearly universal in server saves and absent in local ones.** In
  the sample it's all-or-nothing per file: server builds stamp an owner on ~100%
  of bricks, single-player saves on 0%. Every other extra sits well under 10% of
  bricks, so owner is worth treating as a common field and the rest as rare.
- **Names end at the first `"`, trailing space included**: `Hammer " 0 2 4000`
  has the name `"Hammer "`.
- **`ITEM` params look like `[colorIndex, ?, respawnMs]`** but the middle field
  isn't nailed down, so raw strings beat a guessed schema.
- **Unknown tags happen.** Keep them verbatim or you can't round-trip losslessly.

## The EVENT record

Always 11 tab-separated fields after the tag:

```
+-EVENT \t index \t enabled \t input \t delay \t target \t namedTarget \t output \t p0 \t p1 \t p2 \t p3
```

- `input` fires it, `output` is the action, `delay` in ms.
- `target` is who gets hit: `Self`, `Client`, `Player`, `Bot`, or `-1` when the
  real target is `namedTarget`.
- Four param slots always, even empty, so width is constant. Empty fields are
  meaningful (half-configured events) so keep them.
