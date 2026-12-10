//! Chapter 9 exercises, with tests.

// Exercise 1: coins.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Coin {
    Cent,
    Nickel,
    Dime,
    Quarter,
}

impl Coin {
    pub fn cents(self) -> u32 {
        match self {
            Coin::Cent => 1,
            Coin::Nickel => 5,
            Coin::Dime => 10,
            Coin::Quarter => 25,
        }
    }
}

pub fn total(coins: &[Coin]) -> u32 {
    let mut sum = 0;
    for coin in coins {
        sum += coin.cents();
    }
    sum
}

// Exercise 2: ranges, guards and bindings.
pub fn classify(temperature: i32) -> String {
    match temperature {
        i32::MIN..=-1 => String::from("freezing"),
        0 => String::from("exactly zero"),
        t @ 1..=15 if t % 5 == 0 => format!("cool, a round {t}"),
        1..=15 => String::from("cool"),
        16..=25 => String::from("mild"),
        hot => format!("hot ({hot} degrees)"),
    }
}

// Exercise 3: slice patterns.
pub fn middle(values: &[i32]) -> Option<i32> {
    match values {
        [] | [_, _] => None,
        [only] => Some(*only),
        [_, inner @ .., _] => middle(inner),
    }
}

// Exercise 4: a state machine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Light {
    Red,
    Green,
    Amber,
    Flashing,
}

impl Light {
    pub fn next(self, fault: bool) -> Light {
        match (self, fault) {
            (_, true) => Light::Flashing,
            (Light::Red, false) => Light::Green,
            (Light::Green, false) => Light::Amber,
            (Light::Amber, false) | (Light::Flashing, false) => Light::Red,
        }
    }

    pub fn seconds(self) -> Option<u32> {
        match self {
            Light::Red => Some(30),
            Light::Green => Some(25),
            Light::Amber => Some(5),
            Light::Flashing => None,
        }
    }
}

// Exercise 5: parsing commands with let-else.
#[derive(Debug, PartialEq)]
pub enum Command {
    Go { steps: u32 },
    Say(String),
    Quit,
}

pub fn parse_command(line: &str) -> Option<Command> {
    let mut words = line.split_whitespace();
    let verb = words.next()?;
    match verb {
        "go" => {
            let Ok(steps) = words.next()?.parse::<u32>() else {
                return None;
            };
            Some(Command::Go { steps })
        }
        "say" => {
            let rest: Vec<&str> = words.collect();
            if rest.is_empty() {
                None
            } else {
                Some(Command::Say(rest.join(" ")))
            }
        }
        "quit" => Some(Command::Quit),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_1() {
        assert_eq!(
            total(&[Coin::Quarter, Coin::Dime, Coin::Cent, Coin::Cent]),
            37
        );
        assert_eq!(total(&[]), 0);
    }

    #[test]
    fn exercise_2() {
        assert_eq!(classify(-4), "freezing");
        assert_eq!(classify(0), "exactly zero");
        assert_eq!(classify(10), "cool, a round 10");
        assert_eq!(classify(12), "cool");
        assert_eq!(classify(20), "mild");
        assert_eq!(classify(31), "hot (31 degrees)");
    }

    #[test]
    fn exercise_3() {
        assert_eq!(middle(&[]), None);
        assert_eq!(middle(&[7]), Some(7));
        assert_eq!(middle(&[1, 2]), None);
        assert_eq!(middle(&[1, 2, 3, 4, 5]), Some(3));
        assert_eq!(middle(&[1, 2, 3, 4]), None);
    }

    #[test]
    fn exercise_4() {
        let mut light = Light::Red;
        let mut seen = Vec::new();
        for fault in [false, false, false, true, false] {
            light = light.next(fault);
            seen.push(light);
        }
        assert_eq!(
            seen,
            [
                Light::Green,
                Light::Amber,
                Light::Red,
                Light::Flashing,
                Light::Red
            ]
        );
        assert_eq!(Light::Flashing.seconds(), None);
        assert_eq!(Light::Amber.seconds(), Some(5));
    }

    #[test]
    fn exercise_5() {
        assert_eq!(parse_command("go 3"), Some(Command::Go { steps: 3 }));
        assert_eq!(parse_command("go"), None);
        assert_eq!(parse_command("go far"), None);
        assert_eq!(
            parse_command("say  hello   there"),
            Some(Command::Say(String::from("hello there")))
        );
        assert_eq!(parse_command("say"), None);
        assert_eq!(parse_command("quit"), Some(Command::Quit));
        assert_eq!(parse_command("   "), None);
        assert_eq!(parse_command("dance"), None);
    }
}
