//! Channels: threads that send each other values instead of sharing them.
use std::sync::mpsc;
use std::thread;

fn main() {
    // Several producers, one consumer.
    let (sender, receiver) = mpsc::channel();
    for (i, file) in ["a.txt", "b.txt", "c.txt"].into_iter().enumerate() {
        let sender = sender.clone();
        thread::spawn(move || {
            let words = (i + 1) * 100; // standing in for real work
            sender.send((file, words)).unwrap();
        });
    }
    drop(sender); // otherwise the loop below would wait for this sender forever
    let mut results: Vec<(&str, usize)> = receiver.iter().collect();
    results.sort(); // they arrive in whatever order the threads finish
    println!("{results:?}");

    // A bounded channel: `send` waits while the channel is full.
    let (sender, receiver) = mpsc::sync_channel(2);
    let producer = thread::spawn(move || {
        for n in 1..=5 {
            sender.send(n).unwrap();
        }
        "producer done"
    });
    let received: Vec<i32> = receiver.iter().collect();
    println!("{received:?}, {}", producer.join().unwrap());

    // A pipeline: each stage is a thread, connected to the next by a channel.
    let (lines_in, lines_out) = mpsc::channel::<String>();
    let (counts_in, counts_out) = mpsc::channel::<(String, usize)>();
    let counter = thread::spawn(move || {
        for line in lines_out {
            let words = line.split_whitespace().count();
            counts_in.send((line, words)).unwrap();
        }
    });
    for line in ["fog over the harbour", "ships at sea", "a storm rolls in"] {
        lines_in.send(line.to_string()).unwrap();
    }
    drop(lines_in);
    for (line, words) in counts_out {
        println!("{words} words: {line}");
    }
    counter.join().unwrap();

    // Sending fails once the receiver is gone, and receiving once every sender is.
    let (sender, receiver) = mpsc::channel::<u32>();
    drop(receiver);
    println!("send with no receiver: {:?}", sender.send(1));
    let (sender, receiver) = mpsc::channel::<u32>();
    drop(sender);
    println!("recv with no sender: {:?}", receiver.recv());
}
