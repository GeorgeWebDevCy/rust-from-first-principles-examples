//! `HashMap` and `BTreeMap`: the entry API, keys of your own, and ordered maps.
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};

/// A key type: maps need `Eq + Hash` (HashMap) or `Ord` (BTreeMap).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Cell {
    row: u8,
    column: u8,
}

fn main() {
    // The entry API: look a key up once, then insert or update.
    let text = "the fog and the ships and the gulls";
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    let mut sorted: Vec<(&str, usize)> = counts.iter().map(|(w, c)| (*w, *c)).collect();
    sorted.sort_unstable();
    println!("{sorted:?}");

    // `and_modify` changes an existing value; `or_insert_with` builds a missing one.
    let mut lines: HashMap<&str, Vec<usize>> = HashMap::new();
    for (number, line) in ["fog", "ships", "fog", "fog"].iter().enumerate() {
        lines
            .entry(line)
            .and_modify(|seen| seen.push(number + 1))
            .or_insert_with(|| vec![number + 1]);
    }
    println!("fog on lines {:?}", lines["fog"]);

    // Matching on the entry, for anything more involved.
    let mut stock: HashMap<&str, u32> = HashMap::from([("rope", 2), ("lamp", 1)]);
    for item in ["lamp", "rope", "flag"] {
        match stock.entry(item) {
            Entry::Occupied(mut entry) if *entry.get() > 1 => *entry.get_mut() -= 1,
            Entry::Occupied(entry) => {
                let (name, _) = entry.remove_entry();
                println!("sold the last {name}");
            }
            Entry::Vacant(entry) => println!("no {} in stock", entry.key()),
        }
    }
    println!(
        "stock now: rope {:?}, lamp {:?}",
        stock.get("rope"),
        stock.get("lamp")
    );

    // Two values changed at once: `get_disjoint_mut` checks that the keys differ.
    let mut balances: HashMap<&str, i64> = HashMap::from([("ada", 50), ("grace", 20)]);
    if let [Some(from), Some(to)] = balances.get_disjoint_mut(["ada", "grace"]) {
        *from -= 10;
        *to += 10;
    }
    println!("ada {}, grace {}", balances["ada"], balances["grace"]);

    // Keys of your own type.
    let mut board: HashMap<Cell, char> = HashMap::new();
    board.insert(Cell { row: 1, column: 2 }, 'X');
    board.insert(Cell { row: 0, column: 0 }, 'O');
    println!(
        "cell (1, 2) holds {:?}",
        board.get(&Cell { row: 1, column: 2 })
    );

    // A `BTreeMap` keeps its keys in order, so it can answer range questions.
    let mut temperatures: BTreeMap<u32, f64> = BTreeMap::new();
    for (hour, reading) in [(9, 14.5), (6, 11.0), (12, 17.25), (15, 16.0), (18, 13.5)] {
        temperatures.insert(hour, reading);
    }
    println!("in hour order: {temperatures:?}");
    let afternoon: Vec<(&u32, &f64)> = temperatures.range(12..=17).collect();
    println!("12:00 to 17:00: {afternoon:?}");
    println!(
        "first {:?}, last {:?}",
        temperatures.first_key_value(),
        temperatures.last_key_value()
    );
    let cells: BTreeMap<Cell, char> = board.into_iter().collect();
    println!("cells in order: {:?}", cells.keys().collect::<Vec<_>>());
}
