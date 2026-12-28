set -e
CC=${CC:-gcc}
$CC -m32 -c vdso32.S -o vdso32.o
ld -m elf_i386 -shared -T vdso32.lds --hash-style=both -soname linux-gate.so.1 -o vdso32.so vdso32.o
for s in __kernel_vsyscall __kernel_sigreturn __kernel_rt_sigreturn v_low v_target v_ret v_far; do echo "#define A_$s 0x$(nm vdso32.so | sed -n "s/ [Tt] $s\$//p")"; done > vdso32.h
$CC -O2 -Wall -Wno-unused -Wno-maybe-uninitialized -Wno-misleading-indentation -Wno-implicit-fallthrough -ffixed-r15 -mgeneral-regs-only -mfsgsbase -mno-red-zone -mxsave -fPIE -ffreestanding -fno-stack-protector -fcf-protection=none -fno-asynchronous-unwind-tables -fno-builtin -c main.c -o main.o
$CC -c entry.S -o entry.o
$CC -static -nostdlib -no-pie -Wl,-Ttext-segment=0x100000000000 -Wl,--build-id=none -Wl,-z,noexecstack -o xlat main.o entry.o
size xlat
