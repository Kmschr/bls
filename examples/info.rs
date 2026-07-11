//! Dump a summary of a .bls save.
//!
//! Usage: cargo run --example info -- <path-to-save.bls>

use std::collections::BTreeMap;

fn main() {
    let path = match std::env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: info <path-to-save.bls>");
            std::process::exit(2);
        }
    };

    let save = match bls::Save::from_path(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("failed to read {path}: {e}");
            std::process::exit(1);
        }
    };

    println!("description : {:?}", save.description);
    println!("bricks      : {}", save.bricks.len());

    let events: usize = save.bricks.iter().map(|b| b.events().len()).sum();
    let items: usize = save.bricks.iter().map(|b| b.items().len()).sum();
    let lights: usize = save.bricks.iter().map(|b| b.lights().len()).sum();
    let emitters: usize = save.bricks.iter().map(|b| b.emitters().len()).sum();
    let vehicles: usize = save.bricks.iter().map(|b| b.vehicles().len()).sum();
    println!("events      : {events}");
    println!("items       : {items}");
    println!("lights      : {lights}");
    println!("emitters    : {emitters}");
    println!("vehicles    : {vehicles}");

    let mut prints: BTreeMap<&str, usize> = BTreeMap::new();
    for p in save.prints() {
        *prints.entry(p).or_default() += 1;
    }
    println!("print kinds : {} ({} total)", prints.len(), prints.values().sum::<usize>());
    for (name, count) in prints.iter().take(10) {
        println!("  {count:>6}  {name}");
    }
}
