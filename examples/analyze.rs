//! Aggregate statistics across a directory tree of .bls saves.
//!
//! Usage: cargo run --release --example analyze -- <dir> [top_n]
//!
//! Walks `<dir>` recursively, parses every `.bls`, and prints the most common
//! events, items, lights, vehicles, emitters and prints across the whole set.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use bls::Save;

#[derive(Default)]
struct Counter(HashMap<String, u64>);

impl Counter {
    fn add(&mut self, key: impl Into<String>) {
        *self.0.entry(key.into()).or_default() += 1;
    }

    /// Top `n` keys by count, descending, ties broken alphabetically.
    fn top(&self, n: usize) -> Vec<(&str, u64)> {
        let mut v: Vec<_> = self.0.iter().map(|(k, &c)| (k.as_str(), c)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        v.truncate(n);
        v
    }

    fn total(&self) -> u64 {
        self.0.values().sum()
    }

    fn unique(&self) -> usize {
        self.0.len()
    }
}

fn print_table(title: &str, counter: &Counter, n: usize) {
    println!("\n## {title}  ({} unique, {} total)", counter.unique(), counter.total());
    let total = counter.total().max(1);
    for (key, count) in counter.top(n) {
        let pct = 100.0 * count as f64 / total as f64;
        println!("{count:>8}  {pct:>5.1}%  {key}");
    }
}

fn find_saves(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            find_saves(&path, out);
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("bls")) {
            out.push(path);
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| {
        eprintln!("usage: analyze <dir> [top_n]");
        std::process::exit(2);
    });
    let top_n: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(25);

    let mut saves = Vec::new();
    find_saves(Path::new(&dir), &mut saves);
    saves.sort();

    let mut event_inputs = Counter::default();
    let mut event_outputs = Counter::default();
    let mut event_pairs = Counter::default();
    let mut event_targets = Counter::default();
    let mut event_delays = Counter::default();
    let mut items = Counter::default();
    let mut lights = Counter::default();
    let mut vehicles = Counter::default();
    let mut emitters = Counter::default();
    let mut prints = Counter::default();

    let mut ok = 0u32;
    let mut failed = 0u32;
    let mut total_bricks = 0u64;
    let mut bricks_with_events = 0u64;

    for path in &saves {
        let save = match Save::from_path(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("SKIP {}: {e}", path.display());
                failed += 1;
                continue;
            }
        };
        ok += 1;
        total_bricks += save.bricks.len() as u64;

        for brick in &save.bricks {
            if !brick.events().is_empty() {
                bricks_with_events += 1;
            }
            for e in brick.events() {
                event_inputs.add(&e.input);
                event_outputs.add(&e.output);
                event_pairs.add(format!("{} -> {}", e.input, e.output));
                event_targets.add(if e.target.is_empty() { "(empty)" } else { &e.target });
                event_delays.add(e.delay.to_string());
            }
            for i in brick.items() {
                items.add(i.name.trim());
            }
            for l in brick.lights() {
                lights.add(l.name.trim());
            }
            for v in brick.vehicles() {
                vehicles.add(v.name.trim());
            }
            for m in brick.emitters() {
                emitters.add(m.name.trim());
            }
            if let Some(p) = &brick.print {
                prints.add(p);
            }
        }
    }

    println!("# Blockland save corpus analysis");
    println!("\nsaves parsed : {ok} ok, {failed} failed");
    println!("total bricks : {total_bricks}");
    println!("bricks w/ events: {bricks_with_events}");

    print_table("Event inputs", &event_inputs, top_n);
    print_table("Event outputs", &event_outputs, top_n);
    print_table("Event input -> output pairs", &event_pairs, top_n);
    print_table("Event targets", &event_targets, top_n);
    print_table("Event delays (ms)", &event_delays, top_n);
    print_table("Items", &items, top_n);
    print_table("Lights", &lights, top_n);
    print_table("Vehicles", &vehicles, top_n);
    print_table("Emitters", &emitters, top_n);
    print_table("Prints", &prints, top_n);
}
