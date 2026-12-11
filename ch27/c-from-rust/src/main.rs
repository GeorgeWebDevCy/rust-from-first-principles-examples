//! Calling a C library from Rust: declarations, `#[repr(C)]` types, strings,
//! callbacks, and safe wrappers around them all.
use std::ffi::{CStr, CString, c_int, c_void};

/// The C struct `Reading`, laid out as C lays it out.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Reading {
    height: f64,
    hour: c_int,
}

// The C functions, as Rust sees them. The block is `unsafe` because Rust can't check
// that these declarations match the C code; `safe fn` marks the ones that are safe to
// call with any arguments.
unsafe extern "C" {
    safe fn tide_add(a: c_int, b: c_int) -> c_int;
    fn tide_average(readings: *const Reading, len: usize) -> f64;
    fn tide_highest(readings: *const Reading, len: usize, out: *mut Reading) -> c_int;
    fn tide_count_vowels(text: *const std::ffi::c_char) -> usize;
    fn tide_for_each(
        readings: *const Reading,
        len: usize,
        visit: extern "C" fn(reading: *const Reading, data: *mut c_void),
        data: *mut c_void,
    );
    // From the C standard library, which every C compiler links in.
    safe fn abs(x: c_int) -> c_int;
}

/// The average height, or 0 for no readings.
fn average(readings: &[Reading]) -> f64 {
    // SAFETY: the pointer and length describe the slice's readings, which C only reads.
    unsafe { tide_average(readings.as_ptr(), readings.len()) }
}

/// The highest reading, if there are any.
fn highest(readings: &[Reading]) -> Option<Reading> {
    let mut out = Reading::default();
    // SAFETY: as for `average`; `out` is a valid place for C to write one `Reading`.
    let found = unsafe { tide_highest(readings.as_ptr(), readings.len(), &mut out) };
    (found != 0).then_some(out)
}

/// How many vowels `text` holds. C strings end at a NUL byte, so `text` can't contain
/// one.
fn count_vowels(text: &str) -> Result<usize, std::ffi::NulError> {
    let c_text = CString::new(text)?;
    // SAFETY: `c_text` is NUL-terminated and lives until the call returns.
    Ok(unsafe { tide_count_vowels(c_text.as_ptr()) })
}

/// Collects the hours of the readings, through a C function that calls back into Rust.
fn hours(readings: &[Reading]) -> Vec<c_int> {
    extern "C" fn visit(reading: *const Reading, data: *mut c_void) {
        // SAFETY: C passes a pointer to one of the readings, and `data` is the
        // `Vec` passed below, which nothing else uses during the call.
        let (reading, hours) = unsafe { (&*reading, &mut *data.cast::<Vec<c_int>>()) };
        hours.push(reading.hour);
    }
    let mut hours: Vec<c_int> = Vec::new();
    // SAFETY: as for `average`; `visit` matches the C signature, and `data` points to
    // `hours`, which outlives the call.
    unsafe {
        tide_for_each(
            readings.as_ptr(),
            readings.len(),
            visit,
            (&raw mut hours).cast(),
        );
    }
    hours
}

fn main() {
    println!("tide_add(2, 40) = {}", tide_add(2, 40));
    println!("abs(-7) = {}", abs(-7));

    let readings = [
        Reading {
            height: 4.5,
            hour: 6,
        },
        Reading {
            height: 1.25,
            hour: 12,
        },
        Reading {
            height: 4.75,
            hour: 18,
        },
    ];
    println!("average: {:.2} m", average(&readings));
    println!("highest: {:?}", highest(&readings));
    println!("highest of none: {:?}", highest(&[]));
    println!("hours: {:?}", hours(&readings));

    println!(
        "vowels in \"harbour lights\": {:?}",
        count_vowels("harbour lights")
    );
    println!(
        "with a NUL inside: {:?}",
        count_vowels("fog\0gulls").is_err()
    );

    // A C string coming the other way: borrowed bytes, checked for UTF-8.
    let from_c: &CStr = c"made in C";
    println!(
        "{:?} is {} bytes, plus the NUL",
        from_c.to_str(),
        from_c.count_bytes()
    );
    println!("size of Reading: {} bytes", size_of::<Reading>());
}
