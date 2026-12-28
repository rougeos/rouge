/* Trial: 32-bit x86 Linux programs in a 64-bit process, every request made through the 64-bit door. */
#ifndef X_H
#define X_H
#define REGION   0x40000UL           /* per thread: state, signal stack, C stack; aligned to its size */
#define ERESTART 512
#define NULL ((void*)0)
/* offsets used by entry.S */
#define O_EAX 0
#define O_EBX 4
#define O_ECX 8
#define O_EDX 12
#define O_ESI 16
#define O_EDI 20
#define O_EBP 24
#define O_ESP 28
#define O_EIP 32
#define O_CS  36
#define O_EFL 40
#define O_PENDING 44
#define O_RESTART 48
#define O_FULL 52
#ifndef __ASSEMBLER__
typedef unsigned char u8; typedef unsigned short u16; typedef unsigned int u32; typedef unsigned long u64;
typedef int s32; typedef long s64; typedef unsigned long size_t;
struct regs { u32 eax, ebx, ecx, edx, esi, edi, ebp, esp, eip, cs, eflags; };
struct ksiginfo { s32 signo, err, code, pad; union { u64 q[14]; u32 w[28]; } u; };
struct state {
  struct regs r;
  s32 pending;                      /* a signal that came while the translator worked */
  u32 restart_eip;                  /* where the guest asks again */
  s32 full;                         /* leave by iretq with the flags, not by the short way */
  u32 tls;                          /* base of %gs */
  u32 alt_sp, alt_size, alt_flags;  /* the guest's own signal stack */
  u32 seg[3], fsb;                  /* the three segments a thread may ask for; base of %fs */
  u32 clear_tid;
  u32 robust;
  struct ksiginfo pinfo; u64 pmask, pmask2; u32 psa[4];
  struct gsa *sat;                  /* the guest's handlers: shared by threads, not by a vfork child */
  u64 count;                        /* requests answered */
  u64 traps;
};
register struct state *S __asm__("r15");
#endif
#endif
