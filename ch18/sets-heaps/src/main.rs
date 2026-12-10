//! Sets and priority queues: `HashSet`, `BTreeSet` and `BinaryHeap`.
use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap, HashSet};

/// A job with a priority. The derived `Ord` compares `priority` first.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Job {
    priority: u8,
    name: &'static str,
}

fn main() {
    // `insert` reports whether the value was new.
    let mut seen = HashSet::new();
    let mut first_time = Vec::new();
    for word in ["fog", "ships", "fog", "gulls", "ships", "harbour"] {
        if seen.insert(word) {
            first_time.push(word);
        }
    }
    println!("in order of first appearance: {first_time:?}");

    // Set operations, here on ordered sets so the output is sorted.
    let team_one: BTreeSet<&str> = ["Ada", "Alan", "Grace", "Edsger"].into();
    let team_two: BTreeSet<&str> = ["Grace", "Edsger", "Barbara"].into();
    println!(
        "in both: {:?}",
        team_one.intersection(&team_two).collect::<Vec<_>>()
    );
    println!(
        "either: {:?}",
        team_one.union(&team_two).collect::<Vec<_>>()
    );
    println!(
        "only in team one: {:?}",
        team_one.difference(&team_two).collect::<Vec<_>>()
    );
    println!("first alphabetically: {:?}", team_one.first());

    // A `BinaryHeap` always gives back its largest item first.
    let mut jobs = BinaryHeap::new();
    jobs.push(Job {
        priority: 2,
        name: "send report",
    });
    jobs.push(Job {
        priority: 9,
        name: "fix outage",
    });
    jobs.push(Job {
        priority: 5,
        name: "review code",
    });
    println!("next job: {:?}", jobs.peek().map(|job| job.name));
    while let Some(job) = jobs.pop() {
        print!("{} ({}); ", job.name, job.priority);
    }
    println!();

    // Wrapping items in `Reverse` turns it into a min-heap.
    let mut deadlines = BinaryHeap::new();
    for day in [14, 3, 30, 7] {
        deadlines.push(Reverse(day));
    }
    let Reverse(soonest) = deadlines.pop().unwrap();
    println!("soonest deadline: day {soonest}");

    // Top k: keep a min-heap of the k largest seen so far.
    let scores = [41, 87, 13, 95, 62, 78, 99, 5];
    let k = 3;
    let mut best = BinaryHeap::with_capacity(k + 1);
    for score in scores {
        best.push(Reverse(score));
        if best.len() > k {
            best.pop(); // drop the smallest of the k + 1
        }
    }
    let top: Vec<i32> = best
        .into_sorted_vec()
        .into_iter()
        .map(|Reverse(s)| s)
        .collect();
    println!("top {k}: {top:?}");
}
