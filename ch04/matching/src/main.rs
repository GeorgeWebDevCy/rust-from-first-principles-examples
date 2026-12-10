fn main() {
    for code in [200, 204, 301, 404, 418, 503, 99] {
        let kind = match code {
            200 => "OK",
            100..=199 => "informational",
            201..=299 => "success",
            300..=399 => "redirect",
            404 => "not found",
            400..=499 => "client error",
            500..=599 => "server error",
            _ => "not a status code",
        };
        println!("{code}: {kind}");
    }

    for point in [(0, 0), (3, 0), (0, -2), (4, 4), (2, -2), (1, 5)] {
        let place = match point {
            (0, 0) => String::from("the origin"),
            (x, 0) => format!("on the x axis at {x}"),
            (0, y) => format!("on the y axis at {y}"),
            (x, y) if x == y => format!("on the diagonal y = x at {x}"),
            (x, y) if x == -y => format!("on the diagonal y = -x at {x}"),
            _ => String::from("somewhere else"),
        };
        println!("{point:?}: {place}");
    }

    for n in [3, 12, 100, 150] {
        let size = match n {
            digit @ 0..=9 => format!("{digit} is a single digit"),
            10 | 100 | 1000 => format!("{n} is a power of ten"),
            n if n < 100 => format!("{n} has two digits"),
            _ => format!("{n} is big"),
        };
        println!("{size}");
    }
}
