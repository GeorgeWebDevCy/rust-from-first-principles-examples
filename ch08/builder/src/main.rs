#[derive(Debug, Default)]
struct SearchOptions {
    limit: usize,
    case_sensitive: bool,
    whole_words: bool,
}

struct SearchOptionsBuilder {
    options: SearchOptions,
}

impl SearchOptions {
    fn builder() -> SearchOptionsBuilder {
        SearchOptionsBuilder {
            options: SearchOptions {
                limit: 10,
                ..SearchOptions::default()
            },
        }
    }
}

impl SearchOptionsBuilder {
    fn limit(mut self, limit: usize) -> Self {
        self.options.limit = limit;
        self
    }

    fn case_sensitive(mut self, yes: bool) -> Self {
        self.options.case_sensitive = yes;
        self
    }

    fn whole_words(mut self, yes: bool) -> Self {
        self.options.whole_words = yes;
        self
    }

    fn build(self) -> SearchOptions {
        self.options
    }
}

fn main() {
    println!("{:?}", SearchOptions::default());
    println!("{:?}", SearchOptions::builder().build());
    let options = SearchOptions::builder()
        .limit(3)
        .case_sensitive(true)
        .whole_words(true)
        .build();
    println!("{options:?}");
}
