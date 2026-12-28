//! Sockets.
use crate::layouts;

layouts! {
    struct Message64: 64 "struct user_msghdr" in Source("include/linux/socket.h") {
        name: u64 = "msg_name",
        name_length: u32 = "msg_namelen",
        gap: u32 = "",
        pieces: u64 = "msg_iov",
        piece_count: u64 = "msg_iovlen",
        control: u64 = "msg_control",
        control_length: u64 = "msg_controllen",
        flags: u32 = "msg_flags",
        gap_after: u32 = "",
    }

    struct Message32: 64 "struct compat_msghdr" in Source("include/net/compat.h") {
        name: u32 = "msg_name",
        name_length: u32 = "msg_namelen",
        pieces: u32 = "msg_iov",
        piece_count: u32 = "msg_iovlen",
        control: u32 = "msg_control",
        control_length: u32 = "msg_controllen",
        flags: u32 = "msg_flags",
    }

    /// The head of one item that travels beside a message, such as open files.
    struct ControlHead64: 64 "struct cmsghdr" in Source("include/linux/socket.h") {
        length: u64 = "cmsg_len",
        level: i32 = "cmsg_level",
        kind: i32 = "cmsg_type",
    }

    struct ControlHead32: 64 "struct compat_cmsghdr" in Source("include/net/compat.h") {
        length: u32 = "cmsg_len",
        level: i32 = "cmsg_level",
        kind: i32 = "cmsg_type",
    }

    struct PacketFilter64: 64 "struct sock_fprog" in Header("linux/filter.h") {
        length: u16 = "len",
        gap: [u16; 3] = "",
        steps: u64 = "filter",
    }

    struct PacketFilter32: 32 "struct sock_fprog" in Header("linux/filter.h") {
        length: u16 = "len",
        gap: u16 = "",
        steps: u32 = "filter",
    }

    /// Joining a group of receivers, with one address or two.
    struct Group64: 64 "struct group_source_req" in Header("linux/in.h") {
        interface: u32 = "gsr_interface",
        gap: u32 = "",
        addresses: [[u8; 128]; 2] = "gsr_group gsr_source",
    }

    struct Group32: 32 "struct group_source_req" in Header("linux/in.h") {
        interface: u32 = "gsr_interface",
        addresses: [[u8; 128]; 2] = "gsr_group gsr_source",
    }

    struct Interface64: 64 "struct ifreq" in Header("linux/if.h") {
        name: [u8; 16] = "ifr_ifrn",
        value: [u64; 3] = "ifr_ifru",
    }

    struct Interface32: 32 "struct ifreq" in Header("linux/if.h") {
        name: [u8; 16] = "ifr_ifrn",
        value: [u32; 4] = "ifr_ifru",
    }

    struct InterfaceList64: 64 "struct ifconf" in Header("linux/if.h") {
        length: i32 = "ifc_len",
        gap: u32 = "",
        entries: u64 = "ifc_ifcu",
    }

    struct InterfaceList32: 32 "struct ifconf" in Header("linux/if.h") {
        length: i32 = "ifc_len",
        entries: u32 = "ifc_ifcu",
    }
}
