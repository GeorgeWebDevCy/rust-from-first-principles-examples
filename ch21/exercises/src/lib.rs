//! Chapter 21 exercises: solutions, checked by the tests at the bottom.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::rc::{Rc, Weak};

// Exercise 1: a linked list.

/// A singly linked list of numbers.
#[derive(Debug)]
pub enum List {
    Empty,
    Item(i64, Box<List>),
}

impl List {
    /// The list with `value` added at the front.
    pub fn push(self, value: i64) -> List {
        List::Item(value, Box::new(self))
    }

    pub fn len(&self) -> usize {
        let mut count = 0;
        let mut current = self;
        while let List::Item(_, rest) = current {
            count += 1;
            current = rest;
        }
        count
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, List::Empty)
    }

    pub fn sum(&self) -> i64 {
        match self {
            List::Empty => 0,
            List::Item(value, rest) => value + rest.sum(),
        }
    }
}

// Exercise 2: printing expressions.

/// An arithmetic expression.
pub enum Expr {
    Number(f64),
    Add(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
}

impl Expr {
    pub fn evaluate(&self) -> f64 {
        match self {
            Expr::Number(n) => *n,
            Expr::Add(a, b) => a.evaluate() + b.evaluate(),
            Expr::Multiply(a, b) => a.evaluate() * b.evaluate(),
        }
    }
}

/// Prints with the fewest brackets: only an addition inside a multiplication needs
/// them.
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Number(n) => write!(f, "{n}"),
            Expr::Add(a, b) => write!(f, "{a} + {b}"),
            Expr::Multiply(a, b) => {
                for (i, side) in [a, b].into_iter().enumerate() {
                    if i == 1 {
                        write!(f, " * ")?;
                    }
                    match **side {
                        Expr::Add(..) => write!(f, "({side})")?,
                        _ => write!(f, "{side}")?,
                    }
                }
                Ok(())
            }
        }
    }
}

// Exercise 3: a shared log.

/// A logger that adds lines to a log it shares with other loggers.
#[derive(Clone)]
pub struct Logger {
    source: String,
    lines: Rc<RefCell<Vec<String>>>,
}

impl Logger {
    /// A logger for `source`, writing to a new, empty log.
    pub fn new(source: &str) -> Logger {
        Logger {
            source: source.to_string(),
            lines: Rc::new(RefCell::new(Vec::new())),
        }
    }

    /// Another logger, for `source`, writing to the same log.
    pub fn for_source(&self, source: &str) -> Logger {
        Logger {
            source: source.to_string(),
            lines: Rc::clone(&self.lines),
        }
    }

    pub fn log(&self, message: &str) {
        self.lines
            .borrow_mut()
            .push(format!("[{}] {message}", self.source));
    }

    /// Every line logged so far, by any logger sharing this log.
    pub fn lines(&self) -> Vec<String> {
        self.lines.borrow().clone()
    }
}

// Exercise 4: remembering answers.

/// Counts the ways to climb `n` steps taking one or two at a time, remembering
/// every answer it has worked out, behind `&self`.
#[derive(Default)]
pub struct Stairs {
    known: RefCell<HashMap<u64, u64>>,
    computed: Cell<u32>,
}

impl Stairs {
    pub fn ways(&self, n: u64) -> u64 {
        if n <= 1 {
            return 1;
        }
        if let Some(&ways) = self.known.borrow().get(&n) {
            return ways;
        }
        // The borrow above has ended: the recursive calls may borrow mutably.
        let ways = self.ways(n - 1) + self.ways(n - 2);
        self.computed.set(self.computed.get() + 1);
        self.known.borrow_mut().insert(n, ways);
        ways
    }

    /// How many answers were worked out rather than remembered.
    pub fn computed(&self) -> u32 {
        self.computed.get()
    }
}

// Exercise 5: a family tree.

/// A person, with a weak link to their parent and strong links to their children.
pub struct Person {
    pub name: String,
    parent: RefCell<Weak<Person>>,
    children: RefCell<Vec<Rc<Person>>>,
}

impl Person {
    pub fn new(name: &str) -> Rc<Person> {
        Rc::new(Person {
            name: name.to_string(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    pub fn add_child(parent: &Rc<Person>, child: &Rc<Person>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(Rc::clone(child));
    }

    /// The names of this person's ancestors, nearest first.
    pub fn ancestors(&self) -> Vec<String> {
        let mut names = Vec::new();
        let mut next = self.parent.borrow().upgrade();
        while let Some(person) = next {
            names.push(person.name.clone());
            next = person.parent.borrow().upgrade();
        }
        names
    }

    /// The number of people below this one in the tree.
    pub fn descendants(&self) -> usize {
        self.children
            .borrow()
            .iter()
            .map(|child| 1 + child.descendants())
            .sum()
    }
}

// Exercise 6: an order for tasks.

/// Tasks and the tasks each one must wait for, stored by index.
#[derive(Default)]
pub struct Tasks {
    names: Vec<String>,
    waits_for: Vec<Vec<usize>>,
}

impl Tasks {
    pub fn add(&mut self, name: &str) -> usize {
        self.names.push(name.to_string());
        self.waits_for.push(Vec::new());
        self.names.len() - 1
    }

    /// Records that `task` can't start until `before` is done.
    pub fn after(&mut self, task: usize, before: usize) {
        self.waits_for[task].push(before);
    }

    /// An order in which every task comes after the ones it waits for, or the name
    /// of a task in a cycle if there's no such order.
    pub fn order(&self) -> Result<Vec<&str>, &str> {
        #[derive(Clone, Copy, PartialEq)]
        enum Mark {
            New,
            Visiting,
            Done,
        }
        fn visit<'a>(
            tasks: &'a Tasks,
            task: usize,
            marks: &mut [Mark],
            order: &mut Vec<&'a str>,
        ) -> Result<(), &'a str> {
            match marks[task] {
                Mark::Done => return Ok(()),
                Mark::Visiting => return Err(&tasks.names[task]),
                Mark::New => {}
            }
            marks[task] = Mark::Visiting;
            for &before in &tasks.waits_for[task] {
                visit(tasks, before, marks, order)?;
            }
            marks[task] = Mark::Done;
            order.push(&tasks.names[task]);
            Ok(())
        }

        let mut marks = vec![Mark::New; self.names.len()];
        let mut order = Vec::new();
        for task in 0..self.names.len() {
            visit(self, task, &mut marks, &mut order)?;
        }
        Ok(order)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_count_and_add() {
        let list = List::Empty.push(3).push(2).push(1);
        assert_eq!((list.len(), list.sum()), (3, 6));
        assert!(List::Empty.is_empty());
        assert!(!list.is_empty());
    }

    #[test]
    fn expressions_print_with_brackets_where_needed() {
        let sum = Expr::Add(Box::new(Expr::Number(2.0)), Box::new(Expr::Number(3.0)));
        let product = Expr::Multiply(Box::new(sum), Box::new(Expr::Number(4.0)));
        assert_eq!(product.to_string(), "(2 + 3) * 4");
        assert_eq!(product.evaluate(), 20.0);
        let plain = Expr::Add(
            Box::new(Expr::Multiply(
                Box::new(Expr::Number(2.0)),
                Box::new(Expr::Number(3.0)),
            )),
            Box::new(Expr::Number(4.0)),
        );
        assert_eq!(plain.to_string(), "2 * 3 + 4");
    }

    #[test]
    fn loggers_share_a_log() {
        let app = Logger::new("app");
        let db = app.for_source("db");
        app.log("starting");
        db.log("connected");
        assert_eq!(db.lines(), ["[app] starting", "[db] connected"]);
        assert_eq!(Logger::new("other").lines().len(), 0);
    }

    #[test]
    fn stairs_remember_answers() {
        let stairs = Stairs::default();
        assert_eq!(stairs.ways(5), 8);
        assert_eq!(stairs.computed(), 4);
        assert_eq!(stairs.ways(80), 37_889_062_373_143_906);
        assert_eq!(stairs.computed(), 79);
        assert_eq!(stairs.ways(80), 37_889_062_373_143_906);
        assert_eq!(stairs.computed(), 79);
    }

    #[test]
    fn family_trees_go_both_ways() {
        let ada = Person::new("Ada");
        let byron = Person::new("Byron");
        let ralph = Person::new("Ralph");
        Person::add_child(&ada, &byron);
        Person::add_child(&byron, &ralph);
        assert_eq!(ralph.ancestors(), ["Byron", "Ada"]);
        assert_eq!(ada.descendants(), 2);
        drop(ada);
        assert!(
            byron.ancestors().is_empty(),
            "a dropped parent can't be reached"
        );
    }

    #[test]
    fn tasks_are_ordered() {
        let mut tasks = Tasks::default();
        let build = tasks.add("build");
        let test = tasks.add("test");
        let release = tasks.add("release");
        tasks.after(release, test);
        tasks.after(test, build);
        assert_eq!(tasks.order(), Ok(vec!["build", "test", "release"]));
        tasks.after(build, release);
        assert!(tasks.order().is_err());
    }
}
