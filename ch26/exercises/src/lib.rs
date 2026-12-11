//! Chapter 26 exercises: solutions, checked by the tests at the bottom. The tests also
//! pass under Miri: `cargo +nightly miri test -p ch26-exercises`.
use std::mem::MaybeUninit;
use std::ops::{Deref, DerefMut};
use std::ptr::{self, NonNull};

// Exercise 1: swapping the ends.

/// Swaps the first and last values of a slice. Does nothing to slices shorter than two.
pub fn swap_ends<T>(values: &mut [T]) {
    if values.len() < 2 {
        return;
    }
    let first = values.as_mut_ptr();
    // SAFETY: the slice has at least two values, so `first` and `first + len - 1` are
    // both inside it, and different places.
    unsafe { ptr::swap(first, first.add(values.len() - 1)) };
}

// Exercise 2: adding up through a pointer.

/// Adds up `len` values starting at `start`.
///
/// # Safety
///
/// `start` must point to `len` initialised `i32`s, all inside one allocation, which
/// nothing changes while this runs.
pub unsafe fn sum_raw(start: *const i32, len: usize) -> i32 {
    let mut total = 0;
    for i in 0..len {
        // SAFETY: the caller promises `start + i` is valid for `i < len`.
        total += unsafe { *start.add(i) };
    }
    total
}

/// A safe wrapper: a slice always meets `sum_raw`'s requirements.
pub fn sum(values: &[i32]) -> i32 {
    // SAFETY: a slice's pointer and length describe initialised values in one
    // allocation, and the shared borrow stops them changing.
    unsafe { sum_raw(values.as_ptr(), values.len()) }
}

// Exercise 3: the first and the last, both mutable.

/// Mutable references to the first and last values, or `None` if there are fewer than
/// two.
pub fn first_last_mut<T>(values: &mut [T]) -> Option<(&mut T, &mut T)> {
    let len = values.len();
    if len < 2 {
        return None;
    }
    let start = values.as_mut_ptr();
    // SAFETY: both places are inside the slice and different, since `len >= 2`, and
    // both references borrow from `values`.
    unsafe { Some((&mut *start, &mut *start.add(len - 1))) }
}

// Exercise 4: an array without a placeholder.

/// An array whose element `i` is `make(i)`, built without filling it with a placeholder
/// first.
pub fn array_from_fn<T, const N: usize>(mut make: impl FnMut(usize) -> T) -> [T; N] {
    let mut slots: [MaybeUninit<T>; N] = [const { MaybeUninit::uninit() }; N];
    for (i, slot) in slots.iter_mut().enumerate() {
        slot.write(make(i));
    }
    // SAFETY: every slot was written above, and `[MaybeUninit<T>; N]` has the same
    // layout as `[T; N]`. Reading moves the values out; `slots` never drops them.
    // (If `make` panics, the values written so far are leaked, which is safe.)
    unsafe { (&raw const slots).cast::<[T; N]>().read() }
}

// Exercise 5: a box of your own.

/// A value on the heap, owned through a raw pointer.
pub struct MyBox<T> {
    pointer: NonNull<T>,
}

impl<T> MyBox<T> {
    pub fn new(value: T) -> MyBox<T> {
        let pointer = Box::into_raw(Box::new(value));
        MyBox {
            // SAFETY: `Box::into_raw` never returns null.
            pointer: unsafe { NonNull::new_unchecked(pointer) },
        }
    }

    /// Gives the value back, freeing the heap memory.
    pub fn into_inner(self) -> T {
        let pointer = self.pointer.as_ptr();
        // Stop `Drop` from freeing the memory a second time.
        std::mem::forget(self);
        // SAFETY: `pointer` came from `Box::into_raw` and is rebuilt exactly once.
        *unsafe { Box::from_raw(pointer) }
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the pointer is valid for as long as the `MyBox` exists.
        unsafe { self.pointer.as_ref() }
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: as for `deref`, and `&mut self` means no other borrow exists.
        unsafe { self.pointer.as_mut() }
    }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        // SAFETY: the pointer came from `Box::into_raw`, and is freed exactly once.
        drop(unsafe { Box::from_raw(self.pointer.as_ptr()) });
    }
}

// Exercise 6: a ring buffer.

/// The newest `N` values pushed, oldest first. Pushing to a full buffer pushes out the
/// oldest value.
pub struct Ring<T, const N: usize> {
    slots: [MaybeUninit<T>; N],
    // The oldest value's slot, and how many slots are in use, starting there and
    // wrapping round.
    head: usize,
    len: usize,
}

impl<T, const N: usize> Ring<T, N> {
    pub fn new() -> Self {
        assert!(N > 0, "a ring needs room for at least one value");
        Ring {
            slots: [const { MaybeUninit::uninit() }; N],
            head: 0,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Adds `value` as the newest, returning the oldest if it had to be pushed out.
    pub fn push(&mut self, value: T) -> Option<T> {
        if self.len < N {
            self.slots[(self.head + self.len) % N].write(value);
            self.len += 1;
            None
        } else {
            // SAFETY: the buffer is full, so the slot at `head` holds the oldest value.
            // It's read out and replaced at once, so it's never read or dropped twice.
            let oldest = unsafe { self.slots[self.head].assume_init_read() };
            self.slots[self.head].write(value);
            self.head = (self.head + 1) % N;
            Some(oldest)
        }
    }

    /// Removes and returns the oldest value.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        // SAFETY: the slot at `head` is in use; moving `head` past it stops it being
        // read again.
        let oldest = unsafe { self.slots[self.head].assume_init_read() };
        self.head = (self.head + 1) % N;
        self.len -= 1;
        Some(oldest)
    }

    /// The values, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        (0..self.len).map(move |i| {
            // SAFETY: the `len` slots from `head`, wrapping round, are in use.
            unsafe { self.slots[(self.head + i) % N].assume_init_ref() }
        })
    }
}

impl<T, const N: usize> Default for Ring<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const N: usize> Drop for Ring<T, N> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn swap_ends_swaps_only_the_ends() {
        let mut values = [1, 2, 3, 4];
        swap_ends(&mut values);
        assert_eq!(values, [4, 2, 3, 1]);
        let mut one = [String::from("fog")];
        swap_ends(&mut one);
        assert_eq!(one, ["fog"]);
        swap_ends::<u8>(&mut []);
    }

    #[test]
    fn sums_through_a_pointer() {
        assert_eq!(sum(&[1, 2, 3, 4]), 10);
        assert_eq!(sum(&[]), 0);
        let values = [5, 6, 7];
        // SAFETY: two values from the start of a three-value array.
        assert_eq!(unsafe { sum_raw(values.as_ptr(), 2) }, 11);
    }

    #[test]
    fn first_and_last_can_both_change() {
        let mut values = [1, 2, 3];
        let (first, last) = first_last_mut(&mut values).unwrap();
        std::mem::swap(first, last);
        *first *= 10;
        assert_eq!(values, [30, 2, 1]);
        assert!(first_last_mut(&mut [1]).is_none());
    }

    #[test]
    fn arrays_from_a_function() {
        let squares: [u64; 5] = array_from_fn(|i| (i * i) as u64);
        assert_eq!(squares, [0, 1, 4, 9, 16]);
        let names: [String; 2] = array_from_fn(|i| format!("buoy {i}"));
        assert_eq!(names, ["buoy 0", "buoy 1"]);
    }

    #[test]
    fn my_box_owns_its_value() {
        let counter = Rc::new(());
        let mut boxed = MyBox::new((Rc::clone(&counter), 5));
        boxed.1 += 1;
        assert_eq!(boxed.1, 6);
        assert_eq!(Rc::strong_count(&counter), 2);
        drop(boxed);
        assert_eq!(Rc::strong_count(&counter), 1);
        let text = MyBox::new(String::from("tide")).into_inner();
        assert_eq!(text, "tide");
    }

    #[test]
    fn a_ring_keeps_the_newest() {
        let mut ring: Ring<String, 3> = Ring::new();
        for word in ["a", "b", "c"] {
            assert_eq!(ring.push(word.to_string()), None);
        }
        assert_eq!(ring.push(String::from("d")).as_deref(), Some("a"));
        assert_eq!(ring.iter().collect::<Vec<_>>(), ["b", "c", "d"]);
        assert_eq!(ring.pop().as_deref(), Some("b"));
        ring.push(String::from("e"));
        assert_eq!(ring.iter().collect::<Vec<_>>(), ["c", "d", "e"]);
        assert_eq!(ring.len(), 3);
    }

    #[test]
    fn a_ring_drops_each_value_once() {
        let counter = Rc::new(());
        {
            let mut ring: Ring<Rc<()>, 2> = Ring::new();
            for _ in 0..5 {
                drop(ring.push(Rc::clone(&counter)));
            }
            assert_eq!(Rc::strong_count(&counter), 3);
        }
        assert_eq!(Rc::strong_count(&counter), 1);
    }
}
