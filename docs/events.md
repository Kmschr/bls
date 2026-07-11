# Event analysis

Events are concentrated: under 1% of bricks carry any, but they do all the
interactive work. 1.1M of them, so the patterns are solid.

## Triggers (inputs)

| count | share | input |
|------:|------:|-------|
| 356,150 | 31.9% | onActivate |
| 211,442 | 19.0% | onRelay |
| 133,608 | 12.0% | onVariableTrue |
| 112,300 | 10.1% | onProjectileHit |
| 81,572 | 7.3% | onVariableFalse |
| 44,498 | 4.0% | onPlayerTouch |
| 18,354 | 1.6% | onBlownUp |
| 17,678 | 1.6% | onContentCreated |

Four buckets:

- **Clicks** (`onActivate`, 32%): someone wrenches the brick. Biggest by far.
  Buttons, doors, signs, dispensers.
- **Relays** (`onRelay`, 19%): fired by another event, not a player. The glue
  that chains single bricks into sequences.
- **Variables** (`onVariableTrue` + `onVariableFalse`, ~19%): the VCE addon. This
  much traffic means a lot of "interesting" saves are really little state
  machines.
- **Combat/physics** (`onProjectileHit` 10%, `onPlayerTouch` 4%, `onBlownUp`):
  minigames, targets, traps, plates.

The `onContent*` family is a gamemode system, and only shows up in saves built
for one specific server mode.

## Actions (outputs)

| count | share | output |
|------:|------:|--------|
| 103,374 | 9.3% | playSound |
| 90,997 | 8.2% | setColor |
| 90,155 | 8.1% | setColorFX |
| 82,280 | 7.4% | CenterPrint |
| 61,600 | 5.5% | disappear |
| 57,814 | 5.2% | fireRelay |
| 51,822 | 4.6% | VCE_modVariable |
| 47,782 | 4.3% | setEventEnabled |
| 27,503 | 2.5% | toggleEventEnabled |

Three jobs: **feedback** (playSound, CenterPrint, ChatMessage), **cosmetics**
(setColor/FX, setShapeFX, setEmitter, setLight, disappear), and **logic**
(fireRelay, the `VCE_*` family, and enabling/toggling other events). Roughly a
third of all output volume is just changing how a brick looks, which is why
animated builds rack up huge counts. `setEventEnabled` + `toggleEventEnabled`
together (~7%) mean builders constantly flip other events on and off to build
modes and toggles.

## The patterns

| count | share | pattern |
|------:|------:|---------|
| 49,597 | 4.4% | onActivate -> CenterPrint |
| 36,170 | 3.2% | onActivate -> setColorFX |
| 34,576 | 3.1% | onRelay -> setColor |
| 30,234 | 2.7% | onActivate -> playSound |
| 29,692 | 2.7% | onActivate -> fireRelay |
| 28,113 | 2.5% | onActivate -> disappear |
| 25,910 | 2.3% | onVariableTrue -> VCE_modVariable |
| 25,074 | 2.2% | onRelay -> fireRelayNumDirection |
| 17,125 | 1.5% | onActivate -> door |
| 13,712 | 1.2% | onBlownUp -> respawn |

The recurring shapes:

- **Click for feedback** (`onActivate -> CenterPrint`/`playSound`): signs, info
  points, buttons that talk back. The most common thing anyone builds.
- **Relay chains for animation** (`onRelay -> setColor`/`fireRelayNumDirection`):
  a brick colors itself and fires the next relay, which colors the next brick.
  Color sweeps, marquees, waves. `onRelay` being 19% of all triggers is basically
  this one pattern.
- **Toggle machines** (`onActivate -> fireRelay` + `-> setEventEnabled`): doors
  and traps that remember open/closed.
- **VCE conditionals** (`onVariableTrue -> VCE_modVariable`/`VCE_ifVariable`):
  counters, currencies, locks, quest state. Whenever a save has to *remember*
  something.
- **Self-healing bricks** (`onBlownUp -> respawn`): targets that come back. The
  backbone of shooting minigames.

## Targets: bricks mostly talk to themselves

| count | share | target |
|------:|------:|--------|
| 725,084 | 65.0% | Self |
| 174,602 | 15.7% | -1 (named brick) |
| 131,681 | 11.8% | Client |
| 38,501 | 3.5% | Player |

- **65% `Self`**: recolor myself, disappear, fire my own relay.
- **15.7% `-1`**: a named-brick reference via `+-NTOBJECTNAME`. One brick
  controlling another (button opens a distant door). Real but a minority.
- **`Client` (UI) beats `Player` (avatar) 3:1**: builders reach for CenterPrint
  and ChatMessage far more than health or datablock changes.

## Delays: almost everything is instant

| count | share | delay (ms) |
|------:|------:|-----------:|
| 844,386 | 75.7% | 0 |
| 61,983 | 5.6% | 33 |
| 61,181 | 5.5% | 100 |
| 15,423 | 1.4% | 1000 |

76% fire immediately. The **33ms** spike is one frame at 30fps, the fingerprint
of frame-stepped animation loops (relay, wait 33ms, relay again). Round numbers
(100/500/1000) are sequence timing, and the long tail of oddballs (675, 351,
501...) is people tuning animations by feel.
