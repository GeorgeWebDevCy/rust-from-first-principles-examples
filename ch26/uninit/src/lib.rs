//! A vector with a fixed capacity, kept inline instead of on the heap: a safe API over
//! `MaybeUninit`, whose tests run under Miri as well as normally.
use std::mem::MaybeUninit;

/// Up to `N` values of type `T`, stored inline.
pub struct StackVec<T, const N: usize> {
    // Only the first `len` items are initialised.
    items: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> StackVec<T, N> {
    pub fn new() -> Self {
        StackVec {
            // An array of uninitialised slots needs no `unsafe`: nothing is read.
            items: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Adds `value` at the end, or gives it back if the vector is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == N {
            return Err(value);
        }
        self.items[self.len].write(value);
        self.len += 1;
        Ok(())
    }

    /// Removes and returns the last value.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: the slot at the old `len - 1` was initialised, and lowering `len`
        // first means it won't be read or dropped again.
        Some(unsafe { self.items[self.len].assume_init_read() })
    }

    pub fn as_slice(&self) -> &[T] {
        // SAFETY: the first `len` slots are initialised, and `MaybeUninit<T>` has the
        // same layout as `T`.
        unsafe { std::slice::from_raw_parts(self.items.as_ptr().cast::<T>(), self.len) }
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        // SAFETY: as for `as_slice`, and `&mut self` means no other borrow exists.
        unsafe { std::slice::from_raw_parts_mut(self.items.as_mut_ptr().cast::<T>(), self.len) }
    }
}

impl<T, const N: usize> Default for StackVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const N: usize> Drop for StackVec<T, N> {
    fn drop(&mut self) {
        // SAFETY: drops exactly the initialised values, once each. `MaybeUninit`
        // never drops its contents by itself.
        unsafe { std::ptr::drop_in_place(self.as_mut_slice()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn push_and_pop_in_order() {
        let mut stack: StackVec<String, 3> = StackVec::new();
        assert!(stack.is_empty());
        stack.push(String::from("fog")).unwrap();
        stack.push(String::from("harbour")).unwrap();
        assert_eq!(stack.as_slice(), ["fog", "harbour"]);
        assert_eq!(stack.pop().as_deref(), Some("harbour"));
        assert_eq!(stack.len(), 1);
    }

    #[test]
    fn a_full_vector_gives_the_value_back() {
        let mut stack: StackVec<u8, 2> = StackVec::new();
        stack.push(1).unwrap();
        stack.push(2).unwrap();
        assert_eq!(stack.push(3), Err(3));
        stack.as_mut_slice()[0] = 10;
        assert_eq!(stack.as_slice(), [10, 2]);
    }

    #[test]
    fn values_are_dropped_exactly_once() {
        let counter = Rc::new(());
        {
            let mut stack: StackVec<Rc<()>, 4> = StackVec::new();
            for _ in 0..3 {
                stack.push(Rc::clone(&counter)).unwrap();
            }
            drop(stack.pop());
            assert_eq!(Rc::strong_count(&counter), 3);
        }
        assert_eq!(Rc::strong_count(&counter), 1);
    }
}
