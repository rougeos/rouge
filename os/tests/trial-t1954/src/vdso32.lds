SECTIONS { . = SIZEOF_HEADERS; .hash : { *(.hash) } :text .gnu.hash : { *(.gnu.hash) } .dynsym : { *(.dynsym) } .dynstr : { *(.dynstr) } .gnu.version : { *(.gnu.version) } .gnu.version_d : { *(.gnu.version_d) } .dynamic : { *(.dynamic) } :text :dyn . = ALIGN(64); .text : { *(.text) } :text /DISCARD/ : { *(.note.*) *(.comment) *(.data) *(.bss) *(.got*) *(.plt*) } }
ENTRY(__kernel_vsyscall)
PHDRS { text PT_LOAD FLAGS(5) FILEHDR PHDRS; dyn PT_DYNAMIC FLAGS(4); }
VERSION { LINUX_2.5 { global: __kernel_vsyscall; __kernel_sigreturn; __kernel_rt_sigreturn; local: *; }; }
