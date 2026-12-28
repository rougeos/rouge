//! A program's file.
use crate::layouts;

layouts! {
    struct FileHead32: 32 "struct elf32_hdr" in Header("linux/elf.h") {
        mark: [u8; 16] = "e_ident",
        kind: u16 = "e_type",
        machine: u16 = "e_machine",
        version: u32 = "e_version",
        entry: u32 = "e_entry",
        segments_at: u32 = "e_phoff",
        sections_at: u32 = "e_shoff",
        flags: u32 = "e_flags",
        head_size: u16 = "e_ehsize",
        segment_size: u16 = "e_phentsize",
        segment_count: u16 = "e_phnum",
        section_size: u16 = "e_shentsize",
        section_count: u16 = "e_shnum",
        section_names: u16 = "e_shstrndx",
    }

    struct FileSegment32: 32 "struct elf32_phdr" in Header("linux/elf.h") {
        kind: u32 = "p_type",
        in_file: u32 = "p_offset",
        address: u32 = "p_vaddr",
        unused: u32 = "p_paddr",
        file_size: u32 = "p_filesz",
        memory_size: u32 = "p_memsz",
        flags: u32 = "p_flags",
        alignment: u32 = "p_align",
    }

    struct Symbol32: 32 "struct elf32_sym" in Header("linux/elf.h") {
        name: u32 = "st_name",
        value: u32 = "st_value",
        size: u32 = "st_size",
        info: u8 = "st_info",
        other: u8 = "st_other",
        section: u16 = "st_shndx",
    }

    struct Dynamic32: 32 "Elf32_Dyn" in Header("linux/elf.h") {
        tag: u32 = "d_tag",
        value: u32 = "d_un",
    }

    struct FileHead64: 64 "struct elf64_hdr" in Header("linux/elf.h") {
        mark: [u8; 16] = "e_ident",
        kind: u16 = "e_type",
        machine: u16 = "e_machine",
        version: u32 = "e_version",
        entry: u64 = "e_entry",
        segments_at: u64 = "e_phoff",
        sections_at: u64 = "e_shoff",
        flags: u32 = "e_flags",
        head_size: u16 = "e_ehsize",
        segment_size: u16 = "e_phentsize",
        segment_count: u16 = "e_phnum",
        section_size: u16 = "e_shentsize",
        section_count: u16 = "e_shnum",
        section_names: u16 = "e_shstrndx",
    }

    struct FileSegment64: 64 "struct elf64_phdr" in Header("linux/elf.h") {
        kind: u32 = "p_type",
        flags: u32 = "p_flags",
        in_file: u64 = "p_offset",
        address: u64 = "p_vaddr",
        unused: u64 = "p_paddr",
        file_size: u64 = "p_filesz",
        memory_size: u64 = "p_memsz",
        alignment: u64 = "p_align",
    }

    struct Symbol64: 64 "struct elf64_sym" in Header("linux/elf.h") {
        name: u32 = "st_name",
        info: u8 = "st_info",
        other: u8 = "st_other",
        section: u16 = "st_shndx",
        value: u64 = "st_value",
        size: u64 = "st_size",
    }

    struct Dynamic64: 64 "Elf64_Dyn" in Header("linux/elf.h") {
        tag: u64 = "d_tag",
        value: u64 = "d_un",
    }
}
