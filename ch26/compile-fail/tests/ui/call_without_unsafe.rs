// An `unsafe fn` can only be called inside `unsafe`.
/// # Safety
///
/// `values` must not be empty.
unsafe fn first_unchecked(values: &[i32]) -> i32 {
    unsafe { *values.get_unchecked(0) }
}

fn main() {
    println!("{}", first_unchecked(&[7, 3]));
}
