/* What stands in for the kernel's 32-bit vDSO: a real shared object, so that C libraries find their way in. */
.code32
.text
.globl __kernel_vsyscall, __kernel_sigreturn, __kernel_rt_sigreturn, v_low, v_target, v_ret, v_far
.type __kernel_vsyscall,@function
.type __kernel_sigreturn,@function
.type __kernel_rt_sigreturn,@function
__kernel_vsyscall:
  .byte 0xea
v_far: .long 0                       /* address of v_low, filled in when it is mapped */
  .word 0x33
v_ret: ret
.size __kernel_vsyscall,.-__kernel_vsyscall
  .balign 16
  nop
__kernel_sigreturn:                  /* unwinders know these bytes */
  pop %eax
  mov $119,%eax
  int $0x80
.size __kernel_sigreturn,.-__kernel_sigreturn
  .balign 16
  nop
__kernel_rt_sigreturn:
  mov $173,%eax
  int $0x80
.size __kernel_rt_sigreturn,.-__kernel_rt_sigreturn
  .balign 16
v_low: .byte 0xff,0x25,0,0,0,0       /* 64-bit code: jmp *v_target(%rip) */
v_target: .quad 0
.section .note.GNU-stack,"",@progbits
