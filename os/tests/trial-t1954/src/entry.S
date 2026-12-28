#include "x.h"
#define TOP (REGION-64)
.text
.globl _start
_start:
  mov %rsp,%rdi
  and $-16,%rsp
  call start_c
  hlt

/* From the guest's vsyscall page, already in 64-bit mode. r15 = state (32-bit code cannot touch it). */
.globl entry_vdso
entry_vdso:
  mov %eax,O_EAX(%r15)
  mov %ebx,O_EBX(%r15)
  mov %ecx,O_ECX(%r15)
  mov %edx,O_EDX(%r15)
  mov %esi,O_ESI(%r15)
  mov %edi,O_EDI(%r15)
  mov %ebp,O_EBP(%r15)
  mov %esp,O_ESP(%r15)
  mov vs_ret(%rip),%eax
  mov %eax,O_EIP(%r15)
  mov vs_start(%rip),%eax
  mov %eax,O_RESTART(%r15)
  movl $0x202,O_EFL(%r15)
  movl $0,O_FULL(%r15)
.globl entry_common
entry_common:
  lea TOP(%r15),%rsp
  cld
  call dispatch                      /* leaves the whole guest state in r */
.globl leave
leave:
  lea TOP(%r15),%rsp
.globl exit_begin
exit_begin:                          /* from here to exit_end a signal sees the guest's state in r */
  cmpl $0,O_PENDING(%r15)
  jne 9f
  cmpl $0,O_FULL(%r15)
  jne 2f
  mov O_EBX(%r15),%ebx
  mov O_ECX(%r15),%ecx
  mov O_EDX(%r15),%edx
  mov O_ESI(%r15),%esi
  mov O_EDI(%r15),%edi
  mov O_EBP(%r15),%ebp
  mov O_EAX(%r15),%eax
  mov O_ESP(%r15),%esp
  ljmpl *O_EIP(%r15)                 /* eip, cs lie side by side */
2:mov O_EBX(%r15),%ebx
  mov O_ECX(%r15),%ecx
  mov O_EDX(%r15),%edx
  mov O_ESI(%r15),%esi
  mov O_EDI(%r15),%edi
  mov O_EBP(%r15),%ebp
  pushq $0x2b
  mov O_ESP(%r15),%eax
  push %rax
  mov O_EFL(%r15),%eax
  push %rax
  pushq $0x23
  mov O_EIP(%r15),%eax
  push %rax
  mov O_EAX(%r15),%eax
  iretq
.globl exit_end
exit_end:
9:call deliver_pending
  jmp leave

/* long gsys(nr,a,b,c,d,e,f): a request on the guest's behalf that a signal can break off */
.globl gsys
gsys:
  mov %rdi,%rax
  mov %rsi,%rdi
  mov %rdx,%rsi
  mov %rcx,%rdx
  mov %r8,%r10
  mov %r9,%r8
  mov 8(%rsp),%r9
.globl gsys_check
gsys_check:
  cmpl $0,O_PENDING(%r15)
  jne gsys_intr
.globl gsys_insn
gsys_insn:
  syscall
  ret
.globl gsys_intr
gsys_intr:
  mov $-ERESTART,%rax
  ret

/* long raw(nr,a,b,c,d,e,f): the translator's own */
.globl raw
raw:
  mov %rdi,%rax
  mov %rsi,%rdi
  mov %rdx,%rsi
  mov %rcx,%rdx
  mov %r8,%r10
  mov %r9,%r8
  mov 8(%rsp),%r9
  syscall
  ret

/* long ucopy(dst,src,n): 0, or -14 when the guest's address is bad */
.globl ucopy
ucopy:
  mov %rdx,%rcx
.globl ucopy_insn
ucopy_insn:
  rep movsb
  xor %eax,%eax
  ret
.globl ucopy_bad
ucopy_bad:
  mov $-14,%rax
  ret

/* signal entry: the state lies at the foot of the region that holds the signal stack */
.globl sig_entry
sig_entry:
  mov %rsp,%r15
  and $-REGION,%r15
  sub $8,%rsp
  call host_signal
  add $8,%rsp
  ret
.globl sig_restorer
sig_restorer:
  mov $15,%eax
  syscall

/* long clone_raw(flags, newstate, ptid, ctid): the child goes on in its own state */
.globl clone_raw
clone_raw:
  push %r12
  mov %rsi,%r12
  lea TOP(%rsi),%rsi
  mov %rcx,%r10
  xor %r8d,%r8d
  mov $56,%eax
  syscall
  test %rax,%rax
  jz 1f
  pop %r12
  ret
1:mov %r12,%r15
  call child_c
  jmp leave

/* free_and_exit(region, code) */
.globl free_and_exit
free_and_exit:
  mov %rsi,%r12
  mov $REGION,%rsi
  mov $11,%eax
  syscall
  mov %r12,%rdi
  mov $60,%eax
  syscall
  ud2                                /* the kernel compares the address behind the instruction */
.globl text_end
text_end:
.section .note.GNU-stack,"",@progbits
.section .rodata
.globl vdso_image, vdso_image_end
vdso_image: .incbin "vdso32.so"
vdso_image_end:
