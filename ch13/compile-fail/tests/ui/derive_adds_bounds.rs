use std::marker::PhantomData;

struct Miles;

#[derive(Clone, Copy)]
struct Length<U> {
    value: f64,
    unit: PhantomData<U>,
}

fn main() {
    let run: Length<Miles> = Length {
        value: 3.0,
        unit: PhantomData,
    };
    let copy = run;
    println!("{} {}", run.value, copy.value);
}
