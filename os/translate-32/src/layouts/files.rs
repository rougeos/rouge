//! Files and file systems.
use crate::border::plain::U64;
use crate::layouts;

layouts! {
    struct Stat64: 64 "struct stat" in Header("asm/stat.h") {
        device: u64 = "st_dev",
        inode: u64 = "st_ino",
        links: u64 = "st_nlink",
        mode: u32 = "st_mode",
        user: u32 = "st_uid",
        group: u32 = "st_gid",
        gap: u32 = "__pad0",
        special_device: u64 = "st_rdev",
        size: i64 = "st_size",
        block_size: i64 = "st_blksize",
        blocks: i64 = "st_blocks",
        read_at: u64 = "st_atime",
        read_at_ns: u64 = "st_atime_nsec",
        changed_at: u64 = "st_mtime",
        changed_at_ns: u64 = "st_mtime_nsec",
        status_at: u64 = "st_ctime",
        status_at_ns: u64 = "st_ctime_nsec",
        unused: [i64; 3] = "__unused",
    }

    /// The first form, of `stat`, `lstat` and `fstat`.
    struct ShortStat32: 32 "struct stat" in Header("asm/stat.h") {
        device: u32 = "st_dev",
        inode: u32 = "st_ino",
        mode: u16 = "st_mode",
        links: u16 = "st_nlink",
        user: u16 = "st_uid",
        group: u16 = "st_gid",
        special_device: u32 = "st_rdev",
        size: u32 = "st_size",
        block_size: u32 = "st_blksize",
        blocks: u32 = "st_blocks",
        read_at: u32 = "st_atime",
        read_at_ns: u32 = "st_atime_nsec",
        changed_at: u32 = "st_mtime",
        changed_at_ns: u32 = "st_mtime_nsec",
        status_at: u32 = "st_ctime",
        status_at_ns: u32 = "st_ctime_nsec",
        unused: [u32; 2] = "",
    }

    /// The later form, of `stat64` and its kin.
    struct LongStat32: 32 "struct stat64" in Header("asm/stat.h") {
        device: U64 = "st_dev",
        gap: [u8; 4] = "__pad0",
        short_inode: u32 = "__st_ino",
        mode: u32 = "st_mode",
        links: u32 = "st_nlink",
        user: u32 = "st_uid",
        group: u32 = "st_gid",
        special_device: U64 = "st_rdev",
        gap_after: [u8; 4] = "__pad3",
        size: U64 = "st_size",
        block_size: u32 = "st_blksize",
        blocks: U64 = "st_blocks",
        read_at: u32 = "st_atime",
        read_at_ns: u32 = "st_atime_nsec",
        changed_at: u32 = "st_mtime",
        changed_at_ns: u32 = "st_mtime_nsec",
        status_at: u32 = "st_ctime",
        status_at_ns: u32 = "st_ctime_nsec",
        inode: U64 = "st_ino",
    }

    struct Statfs64: 64 "struct statfs" in Header("asm/statfs.h") {
        kind: i64 = "f_type",
        block_size: i64 = "f_bsize",
        blocks: u64 = "f_blocks",
        free: u64 = "f_bfree",
        available: u64 = "f_bavail",
        files: u64 = "f_files",
        free_files: u64 = "f_ffree",
        id: [u32; 2] = "f_fsid",
        name_length: i64 = "f_namelen",
        fragment_size: i64 = "f_frsize",
        flags: i64 = "f_flags",
        spare: [i64; 4] = "f_spare",
    }

    struct ShortStatfs32: 32 "struct statfs" in Header("asm/statfs.h") {
        kind: u32 = "f_type",
        block_size: u32 = "f_bsize",
        blocks: u32 = "f_blocks",
        free: u32 = "f_bfree",
        available: u32 = "f_bavail",
        files: u32 = "f_files",
        free_files: u32 = "f_ffree",
        id: [u32; 2] = "f_fsid",
        name_length: u32 = "f_namelen",
        fragment_size: u32 = "f_frsize",
        flags: u32 = "f_flags",
        spare: [u32; 4] = "f_spare",
    }

    struct LongStatfs32: 32 "struct statfs64" in Header("asm/statfs.h") {
        kind: u32 = "f_type",
        block_size: u32 = "f_bsize",
        blocks: U64 = "f_blocks",
        free: U64 = "f_bfree",
        available: U64 = "f_bavail",
        files: U64 = "f_files",
        free_files: U64 = "f_ffree",
        id: [u32; 2] = "f_fsid",
        name_length: u32 = "f_namelen",
        fragment_size: u32 = "f_frsize",
        flags: u32 = "f_flags",
        spare: [u32; 4] = "f_spare",
    }

    struct FileLock64: 64 "struct flock" in Header("linux/fcntl.h") {
        kind: u16 = "l_type",
        whence: u16 = "l_whence",
        gap: u32 = "",
        start: i64 = "l_start",
        length: i64 = "l_len",
        process: i32 = "l_pid",
        gap_after: u32 = "",
    }

    struct ShortFileLock32: 32 "struct flock" in Header("linux/fcntl.h") {
        kind: u16 = "l_type",
        whence: u16 = "l_whence",
        start: i32 = "l_start",
        length: i32 = "l_len",
        process: i32 = "l_pid",
    }

    struct LongFileLock32: 32 "struct flock64" in Header("linux/fcntl.h") {
        kind: u16 = "l_type",
        whence: u16 = "l_whence",
        start: U64 = "l_start",
        length: U64 = "l_len",
        process: i32 = "l_pid",
    }

    /// One piece of a request that reads or writes several.
    struct Piece64: 64 "struct iovec" in Header("linux/uio.h") {
        start: u64 = "iov_base",
        length: u64 = "iov_len",
    }

    struct Piece32: 32 "struct iovec" in Header("linux/uio.h") {
        start: u32 = "iov_base",
        length: u32 = "iov_len",
    }

    /// The head of an entry of a folder as `getdents64` gives it, to both.
    struct EntryHead: 64 "struct linux_dirent64" in Source("include/linux/dirent.h") {
        inode: u64 = "d_ino",
        next: i64 = "d_off",
        length: u16 = "d_reclen",
        kind: u8 = "d_type",
        name: [u8; 5] = "",
    }

    /// The head of an entry as `getdents` gives it to a 32-bit program; the name follows.
    struct ShortEntryHead32: 64 "struct compat_linux_dirent" in Source("fs/readdir.c") {
        inode: u32 = "d_ino",
        next: u32 = "d_off",
        length: u16 = "d_reclen",
        name: [u8; 2] = "",
    }
}
