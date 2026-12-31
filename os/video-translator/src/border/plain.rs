//! Structures of numbers, read from bytes and written as bytes.
use std::cell::UnsafeCell;
use std::mem::{size_of, MaybeUninit};
use std::sync::{Mutex, MutexGuard};

/// A structure for which any bytes are a valid value.
///
/// # Safety
/// Only numbers and arrays of numbers, in C's layout.
pub unsafe trait Readable: Copy + 'static {}

/// A structure that also has no byte between its fields, so all of it may be handed on.
///
/// # Safety
/// As `Readable`, and the fields' sizes add up to the structure's.
pub unsafe trait Writable: Readable {}

/// The structure at the start of `bytes`; `None` if they are too few.
pub fn read<T: Readable>(bytes: &[u8]) -> Option<T> {
    // SAFETY: the length is checked, the read needs no alignment, and any bytes are a valid `T`.
    (bytes.len() >= size_of::<T>()).then(|| unsafe { bytes.as_ptr().cast::<T>().read_unaligned() })
}

pub fn zeroed<T: Readable>() -> T {
    // SAFETY: any bytes are a valid `T`, zeros too.
    unsafe { MaybeUninit::zeroed().assume_init() }
}

pub fn bytes<T: Writable>(value: &T) -> &[u8] {
    // SAFETY: a `Writable` has no byte that was never written.
    unsafe { std::slice::from_raw_parts((value as *const T).cast(), size_of::<T>()) }
}

/// The bytes of several structures in a row, as the kernel's array controls want them.
pub fn all_bytes<T: Writable>(values: &[T]) -> Vec<u8> {
    values.iter().flat_map(bytes).copied().collect()
}

/// Declares structures that are only read (libva's: they have gaps between fields).
macro_rules! readable {
    ($($(#[$about:meta])* pub struct $name:ident { $($(#[$note:meta])* pub $field:ident: $kind:ty),* $(,)? })*) => { $(
        $(#[$about])* #[repr(C)] #[derive(Clone, Copy)]
        pub struct $name { $($(#[$note])* pub $field: $kind),* }
        const _: () = {
            const fn field<T: $crate::border::plain::Field>() {}
            $(field::<$kind>();)*
        };
        // SAFETY: the fields are numbers, arrays of them, or structures declared here (the lines above).
        unsafe impl $crate::border::plain::Readable for $name {}
        impl $crate::border::plain::Field for $name {}
    )* };
}

/// Declares structures that are also written; one with a gap does not compile.
macro_rules! writable {
    ($($(#[$about:meta])* pub struct $name:ident { $($(#[$note:meta])* pub $field:ident: $kind:ty),* $(,)? })*) => { $(
        $crate::border::plain::readable! { $(#[$about])* pub struct $name { $($(#[$note])* pub $field: $kind),* } }
        const _: () = {
            const fn whole<T: $crate::border::plain::Whole>() {}
            $(whole::<$kind>();)*
            assert!(std::mem::size_of::<$name>() == 0 $(+ std::mem::size_of::<$kind>())*);
        };
        // SAFETY: no field has a gap inside it, and there is none between them (the lines above).
        unsafe impl $crate::border::plain::Writable for $name {}
        impl $crate::border::plain::Whole for $name {}
        impl Default for $name { fn default() -> Self { $crate::border::plain::zeroed() } }
    )* };
}
pub(crate) use {readable, writable};

/// What a declared structure may hold.
pub trait Field {}
/// What a written structure may hold: a field with no gap inside it.
pub trait Whole: Field {}
macro_rules! numbers { ($($kind:ty),*) => { $(
    impl Field for $kind {}
    impl Whole for $kind {}
    // SAFETY: a number.
    unsafe impl Readable for $kind {}
    // SAFETY: a number.
    unsafe impl Writable for $kind {}
)* } }
numbers!(u8, i8, u16, i16, u32, i32, u64, i64);
impl<T: Field, const N: usize> Field for [T; N] {}
impl<T: Whole, const N: usize> Whole for [T; N] {}
// SAFETY: an array has no gaps but those of its elements.
unsafe impl<T: Readable, const N: usize> Readable for [T; N] {}
// SAFETY: as above.
unsafe impl<T: Writable, const N: usize> Writable for [T; N] {}

/// Bytes that the player writes through a pointer we gave it, while we hold them.
pub struct Shared {
    bytes: Box<[UnsafeCell<u8>]>,
    /// Held while we copy in or out ourselves: a player may ask for both at once, on two threads.
    ours: Mutex<()>,
}

// SAFETY: the bytes are only ever copied in and out, under the lock; the player promises, as VA-API
// asks, not to write through its pointer while it asks us to read.
unsafe impl Send for Shared {}
// SAFETY: as above.
unsafe impl Sync for Shared {}

impl Shared {
    /// `None` if there is no memory for it.
    pub fn new(size: usize) -> Option<Shared> {
        let mut cells = Vec::new();
        cells.try_reserve_exact(size).ok()?;
        cells.resize_with(size, || UnsafeCell::new(0));
        Some(Shared {
            bytes: cells.into_boxed_slice(),
            ours: Mutex::default(),
        })
    }
    pub fn len(&self) -> usize {
        self.bytes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
    /// For the player.
    pub fn pointer(&self) -> *mut u8 {
        // Through the cells: they are what allows a write behind a shared reference.
        UnsafeCell::raw_get(self.bytes.as_ptr())
    }
    fn lock(&self) -> MutexGuard<'_, ()> {
        self.ours.lock().unwrap_or_else(|it| it.into_inner())
    }
    pub fn copy_out(&self) -> Vec<u8> {
        let mut out = vec![0; self.len()];
        let _ours = self.lock();
        // SAFETY: both have `len` bytes, all of them written, and `out` is new memory.
        unsafe { std::ptr::copy_nonoverlapping(self.pointer(), out.as_mut_ptr(), out.len()) };
        out
    }
    /// Copies `size` bytes in at `at`; false, and nothing copied, if they do not fit.
    ///
    /// # Safety
    /// `from` has as many bytes, none of them in here, and nobody writes them meanwhile.
    #[must_use]
    pub unsafe fn copy_in(&self, at: usize, from: *const u8, size: usize) -> bool {
        let fits = at.checked_add(size).is_some_and(|end| end <= self.len());
        if fits && size > 0 {
            let _ours = self.lock();
            // SAFETY: inside the box, and the caller's promise.
            unsafe { std::ptr::copy_nonoverlapping(from, self.pointer().add(at), size) }
        }
        fits
    }
}
