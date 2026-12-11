//! Arguments, environment variables, exit codes, and running other programs.
use std::env;
use std::io::Write;
use std::process::{self, Command, Stdio};

fn main() {
    let args: Vec<String> = env::args().collect();
    // Run as a child: this same program, started with an argument by its parent.
    if args.get(1).map(String::as_str) == Some("child") {
        child(&args[2..]);
        return;
    }

    let me = env::current_exe().expect("the program's own path");

    // Run a program and wait for it, capturing what it prints.
    let output = Command::new(&me)
        .args(["child", "greet", "Ada"])
        .env("GREETING", "Hello")
        .output()
        .expect("the child starts");
    println!("status: {}", output.status.success());
    println!("stdout: {:?}", String::from_utf8_lossy(&output.stdout));

    // Exit codes report failure; standard error says why.
    let output = Command::new(&me).args(["child", "fail"]).output().unwrap();
    println!("exit code: {:?}", output.status.code());
    println!("stderr: {:?}", String::from_utf8_lossy(&output.stderr));

    // Feeding the child's standard input through a pipe.
    let mut running = Command::new(&me)
        .args(["child", "shout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    running
        .stdin
        .take()
        .unwrap()
        .write_all(b"fog over the harbour\n")
        .unwrap(); // dropping the pipe here tells the child there's no more input
    let output = running.wait_with_output().unwrap();
    print!("piped: {}", String::from_utf8_lossy(&output.stdout));
}

fn child(args: &[String]) {
    match args.first().map(String::as_str) {
        Some("greet") => {
            let greeting = env::var("GREETING").unwrap_or_else(|_| String::from("Hi"));
            println!("{greeting}, {}!", args[1]);
        }
        Some("fail") => {
            eprintln!("something went wrong");
            process::exit(3);
        }
        Some("shout") => {
            let input = std::io::read_to_string(std::io::stdin()).unwrap();
            print!("{}", input.to_uppercase());
        }
        _ => process::exit(2),
    }
}
