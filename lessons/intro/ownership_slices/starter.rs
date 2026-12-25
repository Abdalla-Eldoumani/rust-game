/// Return a slice of `arr` from `start` (inclusive) to `end` (exclusive).
/// Ensure indices are in range; otherwise return an empty slice.
pub fn subslice<'a>(arr: &'a [i32], _start: usize, _end: usize) -> &'a [i32] {
    // TODO: check the range, then borrow that part of arr
    &arr[..0]
}
