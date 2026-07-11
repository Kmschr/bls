# Content analysis

Items, lights, vehicles, emitters, prints. These say a lot about what builds are
*for*.

## Items (8,181, 367 unique)

| count | share | item |
|------:|------:|------|
| 3,700 | 45.2% | NONE |
| 664 | 8.1% | Hammer |
| 380 | 4.6% | Gun |
| 246 | 3.0% | Sword |
| 220 | 2.7% | Key Blue |
| 157 | 1.9% | Skis |
| 153 | 1.9% | Spear |
| 142 | 1.7% | Rocket L. |
| 131 | 1.6% | Key Yellow |
| 90 | 1.1% | Key Red |

**45% are `NONE`**: empty item mounts, placed and left unassigned. Any "items in
this save" report has to decide whether those count. After that it's the starter
kit (Hammer, Gun, Sword, Wrench) plus two tells: **colored keys** (locked-door RP
and dungeons, keys only exist because someone built a lock) and **sports balls**
(dedicated arenas).

## Lights (12,525, 173 unique)

| count | share | light |
|------:|------:|-------|
| 2,794 | 22.3% | Player's Light |
| 1,532 | 12.2% | Orange Light |
| 629 | 5.0% | Orange Amb. Dimmer |
| 346 | 2.8% | Yellow Light |
| 290 | 2.3% | Red Light |
| 153 | 1.2% | Candle Light |
| 120 | 1.0% | Red X-Mas Light |

Overwhelmingly **warm and dim**: Player's Light, Orange, and a wall of
`Amb.`/`Dim`/`Dimmer` variants. Lighting is for mood, not brightness. Orange +
Candle is medieval interiors; `X-Mas Light` entries mark the seasonal
block-party builds.

## Vehicles (2,014, 182 unique)

| count | share | vehicle |
|------:|------:|---------|
| 460 | 22.8% | Horse |
| 258 | 12.8% | Rowboat |
| 137 | 6.8% | Standard Bot |
| 98 | 4.9% | Jeep |
| 85 | 4.2% | Tank Turret |
| 71 | 3.5% | Stunt Plane |
| 42 | 2.1% | Pirate Cannon |

Rare (2k across 22M bricks) and heavily themed. **Horse 23%** and **Rowboat 13%**
are the medieval and pirate/canal RP builds showing through. `Standard Bot` isn't
a vehicle you drive, it's an AI spawn point placed like one. Tank Turret, Pirate
Cannon and Stunt Plane are minigame set pieces.

## Emitters (26,260, 191 unique)

| count | share | emitter |
|------:|------:|---------|
| 2,631 | 10.0% | Water A |
| 2,452 | 9.3% | Fog A |
| 1,707 | 6.5% | Fog B |
| 1,684 | 6.4% | Pong Explosion |
| 1,465 | 5.6% | Grass |
| 1,322 | 5.0% | Player Teleport B |
| 1,199 | 4.6% | Fire A |
| 946 | 3.6% | Pong Trail |

Mostly **ambient atmosphere**: Water, Fog, Grass, Fire, Candle. The outliers are
content-specific and usually one elaborate build inflating the count. `Pong
Explosion` + `Pong Trail` are ~2,600 emitters from arcade Pong machines.

## Prints (2,469,351, 621 unique)

| count | share | print |
|------:|------:|-------|
| 1,294,590 | 52.4% | Letters/-space |
| 304,406 | 12.3% | ModTer/snow |
| 197,237 | 8.0% | 2x2f/blank |
| 108,765 | 4.4% | ModTer/Grass |
| 106,709 | 4.3% | 1x2f/blank |
| 81,046 | 3.3% | ModTer/Gravel_Bed |
| 46,898 | 1.9% | Letters/A |

Millions, not thousands, because print is a per-brick field, not an attached
object. Three uses:

- **Text** (`Letters/*`): `Letters/-space` alone is 52%, because a sign is mostly
  the blank gaps between letters. The actual letters (A, E, O, S...) follow
  English letter frequency, which is a nice check that the parser reads them
  right.
- **Terrain** (`ModTer/*`): snow, Grass, Gravel_Bed, rock, printed onto flats.
  Marks a landscape build.
- **Blank faces** (`2x2f/blank`, `1x2f/blank`): clean flat surface in the brick's
  color, for smooth detailing.

To find signs, filter `Letters/*` and drop `-space`. For terrain, filter
`ModTer/*`.
