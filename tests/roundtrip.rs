use bls::Save;

const SYNTHETIC: &str = "This is a Blockland save file.  You probably shouldn't modify it cause you'll screw it up.\r\n\
1\r\n\
a test build\r\n\
1.000000 0.000000 0.000000 1.000000\r\n";

fn synthetic_bytes() -> Vec<u8> {
    // Banner + description + 64 colors + one brick with owner/print/item/event.
    let mut s = String::from(SYNTHETIC);
    for _ in 0..63 {
        s.push_str("0.500000 0.500000 0.500000 1.000000\r\n");
    }
    s.push_str("Linecount 2\r\n");
    // Print brick, owned, with an item and an event.
    s.push_str("1x1f\" 4 -8 0.6 2 0 12 bricktopnumber1 3 0 1 1 1\r\n");
    s.push_str("+-OWNER 999\r\n");
    s.push_str("+-NTOBJECTNAME _door1\r\n");
    s.push_str("+-ITEM Hammer \" 0 2 4000\r\n");
    s.push_str("+-EVENT\t0\t1\tonActivate\t0\tPlayer\t\tAddHealth\t100\t\t\t\r\n");
    s.push_str("+-WEIRDTAG some unknown payload\r\n");
    // Plain baseplate, no extras, empty print (double space).
    s.push_str("16x16 Base\" 0 0 0.1 0 1 55  0 0 1 1 1\r\n");
    s.into_bytes()
}

#[test]
fn parses_synthetic_save() {
    let save = Save::read(&synthetic_bytes()[..]).unwrap();

    assert_eq!(save.description, "a test build");
    assert_eq!(save.colors[0], bls::Color::new(1.0, 0.0, 0.0, 1.0));
    assert_eq!(save.bricks.len(), 2);

    let b = &save.bricks[0];
    assert_eq!(b.name, "1x1f");
    assert_eq!(b.position, (4.0, -8.0, 0.6));
    assert_eq!(b.angle, 2);
    assert!(!b.is_baseplate);
    assert_eq!(b.color_index, 12);
    assert_eq!(b.print.as_deref(), Some("bricktopnumber1"));
    assert_eq!(b.color_fx, 3);
    assert_eq!(b.owner, Some(999));
    assert_eq!(b.name_tag(), Some("_door1"));

    assert_eq!(b.items().len(), 1);
    assert_eq!(b.items()[0].name, "Hammer ");
    assert_eq!(b.items()[0].params, ["0", "2", "4000"]);

    assert_eq!(b.events().len(), 1);
    let e = &b.events()[0];
    assert_eq!(e.input, "onActivate");
    assert!(e.enabled);
    assert_eq!(e.target, "Player");
    assert_eq!(e.output, "AddHealth");
    assert_eq!(e.params[0], "100");

    assert_eq!(b.unknown(), ["WEIRDTAG some unknown payload"]);

    // Second brick: baseplate with no print and no extras allocated at all.
    let bp = &save.bricks[1];
    assert!(bp.is_baseplate);
    assert_eq!(bp.color_index, 55);
    assert_eq!(bp.print, None);
    assert!(bp.owner.is_none());
    assert!(bp.extras().is_none());
}

#[test]
fn synthetic_round_trips() {
    let a = Save::read(&synthetic_bytes()[..]).unwrap();
    let mut buf = Vec::new();
    a.write(&mut buf).unwrap();
    let b = Save::read(&buf[..]).unwrap();
    assert_eq!(a, b, "re-reading written output must reproduce the model");
}

#[test]
fn prints_helper_collects_print_names() {
    let save = Save::read(&synthetic_bytes()[..]).unwrap();
    let prints: Vec<&str> = save.prints().collect();
    assert_eq!(prints, ["bricktopnumber1"]);
}
