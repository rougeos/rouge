//! Shared memory, semaphores and queues of messages (System V and POSIX).
use crate::layouts;

layouts! {
    struct Permissions64: 64 "struct ipc64_perm" in Header("asm/ipcbuf.h") {
        key: u32 = "key",
        user: u32 = "uid",
        group: u32 = "gid",
        creator: u32 = "cuid",
        creator_group: u32 = "cgid",
        mode: u32 = "mode",
        sequence: u16 = "seq",
        gap: [u16; 3] = "",
        unused: [u64; 2] = "__unused1 __unused2",
    }

    struct Permissions32: 32 "struct ipc64_perm" in Header("asm/ipcbuf.h") {
        key: u32 = "key",
        user: u32 = "uid",
        group: u32 = "gid",
        creator: u32 = "cuid",
        creator_group: u32 = "cgid",
        mode: u16 = "mode",
        gap: u16 = "",
        sequence: u16 = "seq",
        gap_after: u16 = "",
        unused: [u32; 2] = "__unused1 __unused2",
    }

    struct SharedMemory64: 64 "struct shmid64_ds" in Header("asm/shmbuf.h") {
        permissions: Permissions64 = "shm_perm",
        size: u64 = "shm_segsz",
        attached_at: i64 = "shm_atime",
        detached_at: i64 = "shm_dtime",
        changed_at: i64 = "shm_ctime",
        creator: i32 = "shm_cpid",
        last_user: i32 = "shm_lpid",
        attached: u64 = "shm_nattch",
        unused: [u64; 2] = "__unused4 __unused5",
    }

    struct SharedMemory32: 32 "struct shmid64_ds" in Header("asm/shmbuf.h") {
        permissions: Permissions32 = "shm_perm",
        size: u32 = "shm_segsz",
        attached_at: [u32; 2] = "shm_atime shm_atime_high",
        detached_at: [u32; 2] = "shm_dtime shm_dtime_high",
        changed_at: [u32; 2] = "shm_ctime shm_ctime_high",
        creator: i32 = "shm_cpid",
        last_user: i32 = "shm_lpid",
        attached: u32 = "shm_nattch",
        unused: [u32; 2] = "__unused4 __unused5",
    }

    struct SharedMemoryLimits64: 64 "struct shminfo64" in Header("asm/shmbuf.h") {
        all: [u64; 9] = "shmmax shmmin shmmni shmseg shmall __unused1 __unused2 __unused3 __unused4",
    }

    struct SharedMemoryLimits32: 32 "struct shminfo64" in Header("asm/shmbuf.h") {
        all: [u32; 9] = "shmmax shmmin shmmni shmseg shmall __unused1 __unused2 __unused3 __unused4",
    }

    struct SharedMemoryUse64: 64 "struct shm_info" in Header("linux/shm.h") {
        segments: i32 = "used_ids",
        gap: u32 = "",
        pages: [u64; 5] = "shm_tot shm_rss shm_swp swap_attempts swap_successes",
    }

    struct SharedMemoryUse32: 32 "struct shm_info" in Header("linux/shm.h") {
        segments: i32 = "used_ids",
        pages: [u32; 5] = "shm_tot shm_rss shm_swp swap_attempts swap_successes",
    }

    struct Semaphores64: 64 "struct semid64_ds" in Header("asm/sembuf.h") {
        permissions: Permissions64 = "sem_perm",
        used_at: i64 = "sem_otime",
        unused: u64 = "__unused1",
        changed_at: i64 = "sem_ctime",
        unused_after: u64 = "__unused2",
        count: u64 = "sem_nsems",
        unused_last: [u64; 2] = "__unused3 __unused4",
    }

    struct Semaphores32: 32 "struct semid64_ds" in Header("asm/sembuf.h") {
        permissions: Permissions32 = "sem_perm",
        used_at: [u32; 2] = "sem_otime sem_otime_high",
        changed_at: [u32; 2] = "sem_ctime sem_ctime_high",
        count: u32 = "sem_nsems",
        unused: [u32; 2] = "__unused3 __unused4",
    }

    struct Queue64: 64 "struct msqid64_ds" in Header("asm/msgbuf.h") {
        permissions: Permissions64 = "msg_perm",
        sent_at: i64 = "msg_stime",
        received_at: i64 = "msg_rtime",
        changed_at: i64 = "msg_ctime",
        bytes: u64 = "msg_cbytes",
        messages: u64 = "msg_qnum",
        most_bytes: u64 = "msg_qbytes",
        last_sender: i32 = "msg_lspid",
        last_receiver: i32 = "msg_lrpid",
        unused: [u64; 2] = "__unused4 __unused5",
    }

    struct Queue32: 32 "struct msqid64_ds" in Header("asm/msgbuf.h") {
        permissions: Permissions32 = "msg_perm",
        sent_at: [u32; 2] = "msg_stime msg_stime_high",
        received_at: [u32; 2] = "msg_rtime msg_rtime_high",
        changed_at: [u32; 2] = "msg_ctime msg_ctime_high",
        bytes: u32 = "msg_cbytes",
        messages: u32 = "msg_qnum",
        most_bytes: u32 = "msg_qbytes",
        last_sender: i32 = "msg_lspid",
        last_receiver: i32 = "msg_lrpid",
        unused: [u32; 2] = "__unused4 __unused5",
    }

    struct QueueLimits64: 64 "struct mq_attr" in Header("linux/mqueue.h") {
        all: [i64; 8] = "mq_flags mq_maxmsg mq_msgsize mq_curmsgs __reserved",
    }

    struct QueueLimits32: 32 "struct mq_attr" in Header("linux/mqueue.h") {
        all: [i32; 8] = "mq_flags mq_maxmsg mq_msgsize mq_curmsgs __reserved",
    }
}
