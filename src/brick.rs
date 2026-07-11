//! The brick model and the extra data (`+-` lines) that can hang off a brick.

/// A single placed brick, including any attached extra data.
///
/// The base fields are public. The optional extra data (`+-` lines) lives in a
/// separately-allocated [`BrickExtras`] behind a pointer, because in real saves
/// well under 1% of bricks carry any. Read it through the accessor methods
/// ([`Brick::events`], [`Brick::owner`], ...), which return empty when absent;
/// build it through [`Brick::extras_mut`], which allocates on first use.
#[derive(Debug, Clone, PartialEq)]
pub struct Brick {
    /// The `uiName` of the brick's `fxDTSBrickData` datablock, e.g. `"1x1"` or
    /// `"16x16 Base"`.
    pub name: String,
    /// World position `(x, y, z)`.
    pub position: (f32, f32, f32),
    /// Rotation, `0..=3` (each step is 90°).
    pub angle: u8,
    /// Whether the datablock is a baseplate.
    pub is_baseplate: bool,
    /// Index into the save's 64-color set, `0..=63`.
    pub color_index: u8,
    /// Print texture name (e.g. a decal or number face). `None` means no print.
    pub print: Option<String>,
    /// Color effect (glow, rainbow, ...).
    pub color_fx: u8,
    /// Shape effect (undulo, water, ...).
    pub shape_fx: u8,
    /// Whether the brick can be raycast against.
    pub raycasting: bool,
    /// Whether objects collide with the brick.
    pub collision: bool,
    /// Whether the brick is rendered.
    pub rendering: bool,
    /// Owner BL_ID (`+-OWNER`), or `None` if unowned. Kept inline because server
    /// saves stamp an owner on nearly every brick.
    pub owner: Option<u64>,

    pub(crate) extras: Option<Box<BrickExtras>>,
}

/// Extra data attached to a brick via `+-` lines, minus the near-universal
/// owner. Allocated only when a brick actually has some, so the common brick
/// (base data plus an owner) stays small and heap-free.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BrickExtras {
    /// Named-brick tag used as an event target (`+-NTOBJECTNAME`).
    pub name_tag: Option<String>,
    /// Item spawns mounted on the brick (`+-ITEM`).
    pub items: Vec<Item>,
    /// Lights attached to the brick (`+-LIGHT`).
    pub lights: Vec<Light>,
    /// Particle emitters attached to the brick (`+-EMITTER`).
    pub emitters: Vec<Emitter>,
    /// Vehicle spawns attached to the brick (`+-VEHICLE`).
    pub vehicles: Vec<Vehicle>,
    /// Input/output events wired to the brick (`+-EVENT`).
    pub events: Vec<Event>,
    /// Any `+-` extra lines this library did not recognize, stored verbatim
    /// (without the `+-` prefix) so they survive a read/write round-trip.
    pub unknown: Vec<String>,
}

impl Brick {
    /// Create a bare brick at the origin with sensible defaults and no extras.
    pub fn new(name: impl Into<String>) -> Self {
        Brick {
            name: name.into(),
            position: (0.0, 0.0, 0.0),
            angle: 0,
            is_baseplate: false,
            color_index: 0,
            print: None,
            color_fx: 0,
            shape_fx: 0,
            raycasting: true,
            collision: true,
            rendering: true,
            owner: None,
            extras: None,
        }
    }

    /// The brick's extra data, if any is attached.
    pub fn extras(&self) -> Option<&BrickExtras> {
        self.extras.as_deref()
    }

    /// Mutable extra data, allocating an empty [`BrickExtras`] on first use.
    pub fn extras_mut(&mut self) -> &mut BrickExtras {
        self.extras.get_or_insert_with(|| Box::new(BrickExtras::default()))
    }

    /// Named-brick tag (`+-NTOBJECTNAME`), or `None`.
    pub fn name_tag(&self) -> Option<&str> {
        self.extras.as_ref().and_then(|x| x.name_tag.as_deref())
    }

    /// Item spawns on the brick. Empty if none.
    pub fn items(&self) -> &[Item] {
        self.extras.as_ref().map_or(&[], |x| &x.items)
    }

    /// Lights on the brick. Empty if none.
    pub fn lights(&self) -> &[Light] {
        self.extras.as_ref().map_or(&[], |x| &x.lights)
    }

    /// Emitters on the brick. Empty if none.
    pub fn emitters(&self) -> &[Emitter] {
        self.extras.as_ref().map_or(&[], |x| &x.emitters)
    }

    /// Vehicle spawns on the brick. Empty if none.
    pub fn vehicles(&self) -> &[Vehicle] {
        self.extras.as_ref().map_or(&[], |x| &x.vehicles)
    }

    /// Events wired to the brick. Empty if none.
    pub fn events(&self) -> &[Event] {
        self.extras.as_ref().map_or(&[], |x| &x.events)
    }

    /// Unrecognized `+-` lines kept verbatim. Empty if none.
    pub fn unknown(&self) -> &[String] {
        self.extras.as_ref().map_or(&[], |x| &x.unknown)
    }
}

/// A datablock-referencing extra whose payload is a name plus loosely-typed
/// parameters (`ITEM`, `LIGHT`, `EMITTER`, `VEHICLE` all share this shape).
///
/// The `name` is the datablock `uiName`; `params` are the remaining
/// whitespace-separated fields, kept as raw strings because their meaning varies
/// per datablock kind and is not fully documented.
#[derive(Debug, Clone, PartialEq)]
pub struct Named {
    pub name: String,
    pub params: Vec<String>,
}

impl Named {
    pub fn new(name: impl Into<String>) -> Self {
        Named { name: name.into(), params: Vec::new() }
    }
}

/// An item spawn (`+-ITEM`). Params are typically `[colorIndex, ?, respawnMs]`.
pub type Item = Named;
/// A light (`+-LIGHT`).
pub type Light = Named;
/// A particle emitter (`+-EMITTER`).
pub type Emitter = Named;
/// A vehicle spawn (`+-VEHICLE`).
pub type Vehicle = Named;

/// A single input→output event wired onto a brick (`+-EVENT`).
///
/// On disk this is a tab-separated record. An event fires when `input` happens,
/// then after `delay` milliseconds invokes `output` on `target` (or on the
/// named brick `named_target`), passing `params`.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Position of this event in the brick's event list.
    pub index: u32,
    /// Whether the event is enabled.
    pub enabled: bool,
    /// Input trigger, e.g. `"onActivate"`, `"onPlayerTouch"`.
    pub input: String,
    /// Delay before the output fires, in milliseconds.
    pub delay: i32,
    /// Output target selector, e.g. `"Self"`, `"Player"`, `"Client"`, or `"-1"`
    /// when targeting a named brick (see `named_target`).
    pub target: String,
    /// Name tag of the targeted brick when `target` is a named-brick reference.
    /// Empty otherwise.
    pub named_target: String,
    /// Output action, e.g. `"addItem"`, `"disappear"`, `"ChangeDataBlock"`.
    pub output: String,
    /// Output parameters (Blockland stores up to four).
    pub params: Vec<String>,
}

impl Event {
    pub fn new(input: impl Into<String>, output: impl Into<String>) -> Self {
        Event {
            index: 0,
            enabled: true,
            input: input.into(),
            delay: 0,
            target: String::new(),
            named_target: String::new(),
            output: output.into(),
            params: Vec::new(),
        }
    }
}
