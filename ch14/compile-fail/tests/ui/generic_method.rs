use std::fmt::Display;

trait Logger {
    fn write(&mut self, line: &str);

    fn log<T: Display>(&mut self, value: T) {
        self.write(&value.to_string());
    }
}

fn record(logger: &mut dyn Logger) {
    logger.write("fog lifts");
}

fn main() {}
