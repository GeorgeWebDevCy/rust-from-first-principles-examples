//! Chapter 8 exercise solutions, with their tests.
use std::collections::HashMap;

/// Exercise 1: a temperature, stored in one unit and shown in either.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temperature {
    celsius: f64,
}

impl Temperature {
    pub fn from_celsius(celsius: f64) -> Self {
        Self { celsius }
    }

    pub fn from_fahrenheit(fahrenheit: f64) -> Self {
        Self {
            celsius: (fahrenheit - 32.0) * 5.0 / 9.0,
        }
    }

    pub fn celsius(&self) -> f64 {
        self.celsius
    }

    pub fn fahrenheit(&self) -> f64 {
        self.celsius * 9.0 / 5.0 + 32.0
    }

    pub fn is_freezing(&self) -> bool {
        self.celsius <= 0.0
    }
}

/// Exercise 2: lengths that can't be mixed up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metres(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feet(pub f64);

impl Metres {
    pub fn to_feet(self) -> Feet {
        Feet(self.0 / 0.3048)
    }
}

impl Feet {
    pub fn to_metres(self) -> Metres {
        Metres(self.0 * 0.3048)
    }
}

/// Exercise 2: only accepts metres.
pub fn climb(height: Metres) -> String {
    format!("climbed {:.1} m", height.0)
}

/// Exercise 3: counts words.
#[derive(Debug, Default)]
pub struct WordCounter {
    counts: HashMap<String, usize>,
}

impl WordCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, word: &str) {
        *self.counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }

    pub fn count(&self, word: &str) -> usize {
        self.counts.get(&word.to_lowercase()).copied().unwrap_or(0)
    }

    /// The most common word; ties go to the alphabetically first word.
    pub fn most_common(&self) -> Option<(&str, usize)> {
        let mut best: Option<(&str, usize)> = None;
        for (word, &count) in &self.counts {
            let better = match best {
                None => true,
                Some((best_word, best_count)) => {
                    count > best_count || (count == best_count && word.as_str() < best_word)
                }
            };
            if better {
                best = Some((word, count));
            }
        }
        best
    }
}

/// Exercise 4: an email, built step by step.
#[derive(Debug, PartialEq)]
pub struct Email {
    pub to: String,
    pub subject: String,
    pub body: String,
    pub cc: Vec<String>,
}

pub struct EmailBuilder {
    email: Email,
}

impl Email {
    pub fn builder(to: &str) -> EmailBuilder {
        EmailBuilder {
            email: Email {
                to: to.to_string(),
                subject: String::new(),
                body: String::new(),
                cc: Vec::new(),
            },
        }
    }
}

impl EmailBuilder {
    pub fn subject(mut self, subject: &str) -> Self {
        self.email.subject = subject.to_string();
        self
    }

    pub fn body(mut self, body: &str) -> Self {
        self.email.body = body.to_string();
        self
    }

    pub fn cc(mut self, address: &str) -> Self {
        self.email.cc.push(address.to_string());
        self
    }

    pub fn build(self) -> Email {
        self.email
    }
}

/// Exercise 5: a whole percentage, always from 0 to 100.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percentage(u8);

impl Percentage {
    pub fn new(value: u8) -> Option<Self> {
        if value <= 100 {
            Some(Self(value))
        } else {
            None
        }
    }

    pub fn value(&self) -> u8 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_1_temperature() {
        let body = Temperature::from_fahrenheit(98.6);
        assert!((body.celsius() - 37.0).abs() < 1e-9);
        assert!((Temperature::from_celsius(100.0).fahrenheit() - 212.0).abs() < 1e-9);
        assert!(Temperature::from_celsius(0.0).is_freezing());
        assert!(!body.is_freezing());
    }

    #[test]
    fn exercise_2_newtypes() {
        let height = Feet(1000.0).to_metres();
        assert_eq!(climb(height), "climbed 304.8 m");
        assert!((Metres(1.0).to_feet().0 - 3.28084).abs() < 1e-5);
    }

    #[test]
    fn exercise_3_counter() {
        let mut counter = WordCounter::new();
        for word in ["fog", "Ships", "fog", "ships", "gulls"] {
            counter.add(word);
        }
        assert_eq!(counter.count("SHIPS"), 2);
        assert_eq!(counter.count("whale"), 0);
        assert_eq!(counter.most_common(), Some(("fog", 2)));
        assert_eq!(WordCounter::new().most_common(), None);
    }

    #[test]
    fn exercise_4_builder() {
        let email = Email::builder("ada@example.com")
            .subject("Lumen")
            .cc("grace@example.com")
            .cc("linus@example.com")
            .body("The index works.")
            .build();
        assert_eq!(email.to, "ada@example.com");
        assert_eq!(email.cc.len(), 2);
        assert_eq!(Email::builder("x").build().subject, "");
    }

    #[test]
    fn exercise_5_percentage() {
        assert_eq!(Percentage::new(42).map(|p| p.value()), Some(42));
        assert_eq!(Percentage::new(100).map(|p| p.value()), Some(100));
        assert_eq!(Percentage::new(101), None);
    }
}
