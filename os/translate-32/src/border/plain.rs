//! Values that may be copied to and from the program and the kernel byte by byte, and the tables that
//! describe the kernel's structures.
use core::mem::size_of;

/// Every pattern of bits is a value of the type, and it has no gaps: a gap would carry bytes of ours out.
///
/// # Safety
/// Both must hold. `layouts!` checks them for structures.
pub unsafe trait Plain: Copy + 'static {
    fn zero() -> Self {
        // SAFETY: every pattern of bits is a value.
        unsafe { core::mem::zeroed() }
    }
}

macro_rules! plain {
    ($($t:ty),*) => { $(
        // SAFETY: numbers.
        unsafe impl Plain for $t {}
    )* };
}
plain!(u8, i8, u16, i16, u32, i32, u64, i64);

// SAFETY: an array has no gaps between its elements.
unsafe impl<T: Plain, const N: usize> Plain for [T; N] {}

/// A 64-bit number as 32-bit x86 lays it out: on a multiple of four bytes, not eight.
#[derive(Clone, Copy)]
#[repr(C, packed(4))]
pub struct U64(u64);

// SAFETY: a number.
unsafe impl Plain for U64 {}

impl U64 {
    pub fn get(self) -> u64 {
        self.0
    }
}

impl From<u64> for U64 {
    fn from(value: u64) -> U64 {
        U64(value)
    }
}

/// Where the kernel's own description of a structure lies.
#[derive(Clone, Copy, Debug)]
pub enum Described {
    /// In a header that programs may include, or several, in this order.
    Header(&'static str),
    /// Only in the kernel's source: the file.
    Source(&'static str),
}

/// One structure as the translator has it, for the check against the kernel (tests/layouts.rs).
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub rust: &'static str,
    /// Its type in C.
    pub c: &'static str,
    pub described: Described,
    /// 32 or 64: how C is compiled for the check.
    pub bits: u8,
    pub size: usize,
    /// Name in C, offset, size.
    pub fields: &'static [(&'static str, usize, usize)],
}

/// The bytes of a value, to be written out.
pub fn bytes_of<T: Plain>(value: &T) -> &[u8] {
    // SAFETY: a plain value has no gaps, so each byte is set.
    unsafe { core::slice::from_raw_parts((value as *const T).cast(), size_of::<T>()) }
}

/// The value that begins these bytes; the rest of it is zero when they are too few.
pub fn from_bytes<T: Plain>(bytes: &[u8]) -> T {
    let mut value = T::zero();
    let n = bytes.len().min(size_of::<T>());
    // SAFETY: a plain value may hold any bytes; `n` fits both.
    unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), (&mut value as *mut T).cast(), n) };
    value
}

/// Structures of ours that are copied whole. One with a gap does not compile.
#[macro_export]
macro_rules! plain_structures {
    ($($(#[$meta:meta])* struct $name:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty,)* })*) => { $(
        $(#[$meta])*
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct $name { $($(#[$field_meta])* pub $field: $type,)* }

        // SAFETY: each field is plain, and together they are as large as the whole: no gaps.
        #[allow(unsafe_code)]
        unsafe impl $crate::border::plain::Plain for $name {}
        const _: () = {
            const fn plain<T: $crate::border::plain::Plain>() {}
            $(plain::<$type>();)*
            assert!(core::mem::size_of::<$name>() == 0 $(+ core::mem::size_of::<$type>())*);
        };
    )* };
}

/// Structures of the kernel. Each field names its C field, several of them that lie side by side, or `""`
/// for a gap that C has no name for; of one that ends with `..` only the place is known. Compiled against
/// the kernel's headers (tests/layouts.rs).
///
/// ```ignore
/// layouts! {
///     /// What `stat64` answers.
///     struct Stat64For32: 32 "struct stat64" in Header("asm/stat.h") {
///         size: U64 = "st_size",
///     }
/// }
/// ```
#[macro_export]
macro_rules! layouts {
    ($($(#[$meta:meta])* struct $name:ident: $bits:literal $c:literal in $kind:ident($file:literal) {
        $($field:ident: $type:ty = $c_field:literal,)*
    })*) => {
        $crate::plain_structures! {
            $($(#[$meta])* struct $name { $($field: $type,)* })*
        }

        /// This file's structures, for tests/layouts.rs.
        pub const LAYOUTS: &[$crate::border::plain::Layout] = &[$(
            $crate::border::plain::Layout {
                rust: stringify!($name),
                c: $c,
                described: $crate::border::plain::Described::$kind($file),
                bits: $bits,
                size: core::mem::size_of::<$name>(),
                fields: &[$((
                    $c_field,
                    core::mem::offset_of!($name, $field),
                    core::mem::size_of::<$type>(),
                ),)*],
            },
        )*];
    };
}
