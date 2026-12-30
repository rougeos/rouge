//! The kernel's error numbers that the translator itself gives or looks for. They are the same for
//! 32-bit and 64-bit programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Errno(pub i32);

pub const EPERM: Errno = Errno(1);
pub const EACCES: Errno = Errno(13);
pub const ENOENT: Errno = Errno(2);
pub const ESRCH: Errno = Errno(3);
pub const EINTR: Errno = Errno(4);
pub const E2BIG: Errno = Errno(7);
pub const EBADF: Errno = Errno(9);
pub const EAGAIN: Errno = Errno(11);
pub const ENOMEM: Errno = Errno(12);
pub const EFAULT: Errno = Errno(14);
pub const EEXIST: Errno = Errno(17);
pub const EINVAL: Errno = Errno(22);
pub const ENOTTY: Errno = Errno(25);
pub const ETXTBSY: Errno = Errno(26);
pub const ESPIPE: Errno = Errno(29);
pub const ENOSYS: Errno = Errno(38);
pub const EOVERFLOW: Errno = Errno(75);
pub const EMSGSIZE: Errno = Errno(90);
pub const ENOPROTOOPT: Errno = Errno(92);
pub const ENOBUFS: Errno = Errno(105);

/// Never told to the program: a signal came before the request was made. The program's handler runs
/// first, then it asks again.
pub const ASK_AGAIN: Errno = Errno(512);

/// What a request answers: a number, or an error.
pub type Answer = Result<i64, Errno>;
