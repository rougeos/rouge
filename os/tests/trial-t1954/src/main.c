/* Trial. Not a product: no hardening, no address randomisation, about a third of the requests. */
#include "x.h"
#include "vdso32.h"
typedef long (*fn)(void);
extern long gsys(long nr, long a, long b, long c, long d, long e, long f);
extern long raw(long nr, long a, long b, long c, long d, long e, long f);
extern long ucopy(void *d, const void *s, size_t n);
extern long clone_raw(u64 flags, struct state *ns, u64 ptid, u64 ctid);
extern void free_and_exit(void *region, long code) __attribute__((noreturn));
extern char entry_vdso[], entry_common[], leave[], exit_begin[], exit_end[], gsys_check[], gsys_insn[], gsys_intr[],
  ucopy_insn[], ucopy_bad[], sig_entry[], sig_restorer[], text_end[], __executable_start[], __etext[];
u32 vs_start, vs_ret; static u32 vs_sigret, vs_rtsigret;
static int (*vclock)(int, void *); static int trace; static char *root32; static char exe_path[4096]; static u64 page = 4096;
#define P(x) ((void *)(u64)(u32)(x))
#define ALLSIG (~0UL)
#define BIT(s) (1UL << ((s)-1))
#define NEVER (BIT(11) | BIT(7) | BIT(31))   /* SEGV, BUS, SYS stay open: the translator needs them */
#define SIG_HOST (ALLSIG & ~NEVER)

void *memset(void *d, int c, size_t n) { u8 *p = d; while (n--) *p++ = c; return d; }
void *memcpy(void *d, const void *s, size_t n) { void *r = d; __asm__ volatile("rep movsb" : "+D"(d), "+S"(s), "+c"(n)::"memory"); return r; }
static size_t len(const char *s) { size_t n = 0; while (s[n]) n++; return n; }
static int eq(const char *a, const char *b) { while (*a && *a == *b) a++, b++; return *a == *b; }
static int starts(const char *a, const char *b) { while (*b) if (*a++ != *b++) return 0; return 1; }
static void say(const char *s) { raw(1, 2, (long)s, len(s), 0, 0, 0); }
static void hex(u64 v) { char b[20]; int i = 19; b[i] = 0; do b[--i] = "0123456789abcdef"[v & 15]; while (v >>= 4); say(b + i); }
static void dec(s64 v) { char b[24]; int i = 23, n = v < 0; u64 u = n ? -v : v; b[i] = 0; do b[--i] = '0' + u % 10; while (u /= 10); if (n) b[--i] = '-'; say(b + i); }
static void die(const char *m) { say("xlat: "); say(m); say("\n"); raw(231, 127, 0, 0, 0, 0, 0); for (;;); }
static long get(void *d, u32 g, size_t n) { return ucopy(d, P(g), n); }
static long put(u32 g, const void *s, size_t n) { return ucopy(P(g), s, n); }

/* ---- the lowest 4 GB ---- */
static u64 used[(1 << 20) / 64]; static int lk; static u32 low_top = 0xfeff0, brk0, brk_now;
static void lock(void) { while (__atomic_exchange_n(&lk, 1, __ATOMIC_ACQUIRE)) raw(24, 0, 0, 0, 0, 0, 0); }
static void unlock(void) { __atomic_store_n(&lk, 0, __ATOMIC_RELEASE); }
static void mark(u64 pg, u64 n, int on) { for (; n--; pg++) if (on) used[pg >> 6] |= 1UL << (pg & 63); else used[pg >> 6] &= ~(1UL << (pg & 63)); }
static int is_used(u64 pg) { return used[pg >> 6] >> (pg & 63) & 1; }
static u64 find_low(u64 n, u64 top) {                 /* first page of a free run below top, or 0 */
  u64 run = 0;
  for (u64 pg = top; pg-- > 16;) {
    if (!run && (pg & 63) == 63) while (pg > 80 && used[pg >> 6] == ~0UL) pg -= 64;
    if (is_used(pg)) run = 0; else if (++run == n) return pg;
  }
  return 0;
}
static long low_mmap(u64 addr, u64 length, long prot, long flags, long fd, u64 off) {
  long r; u64 n = (length + 4095) >> 12;
  if (!length) return -22;
  if (n > 0xffff0) return -12;
  flags &= ~0x40L;
  lock();
  if (flags & 0x100010) {                              /* FIXED, FIXED_NOREPLACE */
    if (addr < 65536 || addr + (n << 12) > 0x100000000UL) { unlock(); return addr < 65536 ? -1 : -12; }
    r = raw(9, addr, length, prot, flags, fd, off);
    if (r >= 0) mark(addr >> 12, n, 1);
    unlock(); return r;
  }
  u64 top = low_top, pg = addr >> 12;
  if (pg >= 16 && pg + n <= 0xfeff0) { u64 k = 0; while (k < n && !is_used(pg + k)) k++; if (k == n) goto try; }
  for (;;) {
    pg = find_low(n, top);
    if (!pg) { r = -12; break; }
try:
    r = raw(9, pg << 12, length, prot, flags | 0x100000, fd, off);
    if (r != -17) { if (r >= 0) mark(pg, n, 1); break; }
    mark(pg, 1, 1);                                    /* somebody else's: step past it */
  }
  unlock(); return r;
}
static long low_munmap(u64 a, u64 l) {
  u64 n = (l + 4095) >> 12; if (a & 4095 || !l || a + (n << 12) > 0x100000000UL) return -22;
  lock(); long r = raw(11, a, l, 0, 0, 0, 0); if (!r) mark(a >> 12, n, 0); unlock(); return r;
}
static long low_mremap(u64 a, u64 ol, u64 nl, long fl, u64 na) {
  u64 on = (ol + 4095) >> 12, nn = (nl + 4095) >> 12; long r;
  lock();
  if (fl & 2) { r = raw(25, a, ol, nl, fl, na, 0); if (r >= 0) { if (!(fl & 4)) mark(a >> 12, on, 0); mark(na >> 12, nn, 1); } unlock(); return r; }
  u64 k = on; if (a + (nn << 12) <= 0xff000000UL) while (k < nn && !is_used((a >> 12) + k)) k++;
  if (nn <= on || k == nn) {
    r = raw(25, a, ol, nl, 0, 0, 0);
    if (r >= 0) { mark(a >> 12, on, 0); mark(a >> 12, nn, 1); unlock(); return r; }
  }
  r = -12;
  if (fl & 1) { u64 pg = find_low(nn, low_top); if (pg) { r = raw(25, a, ol, nl, 3, pg << 12, 0); if (r >= 0) { mark(a >> 12, on, 0); mark(pg, nn, 1); } } }
  unlock(); return r;
}
static long low_shmat(long id, u32 addr, long fl) {
  u64 ds[16]; long r = raw(31, id, 2, (long)ds, 0, 0, 0); if (r) return r; u64 n = (ds[6] + 4095) >> 12;
  lock(); u64 pg = addr ? addr >> 12 : find_low(n, low_top); r = pg ? raw(30, id, pg << 12, fl, 0, 0, 0) : -12; if (r > 0) mark(r >> 12, n, 1); unlock(); return r;
}
static long sys_brk(u32 want) {
  if (want < brk0) return brk_now;
  u64 o = (brk_now + 4095UL) >> 12, n = (want + 4095UL) >> 12;
  if (n > o) { if (low_mmap(o << 12, (n - o) << 12, 3, 0x100022, -1, 0) < 0) return brk_now; }
  else if (n < o) low_munmap(n << 12, (o - n) << 12);
  return brk_now = want;
}

/* ---- thread state ---- */
static struct state *new_state(void) {
  u64 a = raw(9, 0, 2 * REGION, 3, 0x22, -1, 0); if ((s64)a < 0) return NULL;
  u64 b = (a + REGION - 1) & -REGION;
  if (b > a) raw(11, a, b - a, 0, 0, 0, 0);
  if (a + REGION > b) raw(11, b + REGION, a + REGION - b, 0, 0, 0, 0);
  return (void *)b;
}
static void set_gs(u32 base) { __asm__ volatile("mov %0,%%gs\n wrgsbase %1" ::"r"(0x2b), "r"((u64)base)); }
static void set_fs(u32 base) { __asm__ volatile("mov %0,%%fs\n wrfsbase %1" ::"r"(0x2b), "r"((u64)base)); }
static u64 get_fs(void) { u64 v; __asm__ volatile("rdfsbase %0" : "=r"(v)); return v; }
static u64 get_gs(void) { u64 v; __asm__ volatile("rdgsbase %0" : "=r"(v)); return v; }
static int no_sud;
static void arm(void) {                                /* what a new thread or process does not inherit */
  u64 st[3] = {(u64)S + 4096, 0, 0x10000};
  if (raw(131, (long)st, 0, 0, 0, 0, 0)) die("sigaltstack");
  /* every request not made from the translator's own code comes back as SIGSYS and is never run */
  if (!no_sud && raw(157, 59, 1, (long)__executable_start, text_end - __executable_start, 0, 0)) die("no syscall user dispatch here");
}
void child_c(void) {
  S->pending = 0; arm(); set_gs(S->tls); set_fs(S->fsb);
  raw(14, 2, (long)&S->pmask, 0, 8, 0, 0);
}

/* ---- signals ---- */
/* While a signal waits in S->pending all others are shut out; the mask asked for then goes to the waiting one. */
static void set_mask(u64 m) { if (gsys(14, 2, (long)&m, 0, 8, 0, 0) == -ERESTART) S->pmask = m; }
struct gsa { u32 handler, flags, restorer, known; u64 mask; };
static struct gsa sa0[65];
#define sa (S->sat)
struct ksa { u64 handler, flags, restorer, mask; };
struct uc64 { u64 flags, link, ss_sp, ss_flags, ss_size, r8, r9, r10, r11, r12, r13, r14, r15, di, si, bp, bx, dx, ax, cx, sp, ip, fl;
  u16 cs, gs, fs, ss; u64 err, trapno, oldmask, cr2, fp, res[8], mask; };
static void host_action(int sig, u32 gflags) {
  struct ksa k = {(u64)sig_entry, 0x0c000004 | (gflags & 0x10000003), (u64)sig_restorer, SIG_HOST};
  raw(13, sig, (long)&k, 0, 8, 0, 0);
}
static void default_death(int sig) {
  struct ksa k = {0, 0, 0, 0}; u64 m = 0;
  raw(13, sig, (long)&k, 0, 8, 0, 0); raw(14, 2, (long)&m, 0, 8, 0, 0);
  raw(234, raw(39, 0, 0, 0, 0, 0, 0), raw(186, 0, 0, 0, 0, 0, 0), sig, 0, 0, 0);
}
static void info32(u32 *o, const struct ksiginfo *i) {
  memset(o, 0, 128); o[0] = i->signo; o[1] = i->err; o[2] = i->code;
  int s = i->signo, c = i->code;
  if (c == -2) { o[3] = i->u.w[0]; o[4] = i->u.w[1]; o[5] = i->u.w[2]; }                    /* timer */
  else if (c <= 0 || c == 0x80) { o[3] = i->u.w[0]; o[4] = i->u.w[1]; o[5] = i->u.w[2]; }    /* kill, queue */
  else if (s == 17) { o[3] = i->u.w[0]; o[4] = i->u.w[1]; o[5] = i->u.w[2]; o[6] = i->u.q[2]; o[7] = i->u.q[3]; }
  else if (s == 29) { o[3] = i->u.q[0]; o[4] = i->u.w[2]; }
  else { o[3] = i->u.q[0]; o[4] = i->u.w[2]; }                                              /* fault address */
}
struct sc32 { u32 gs, fs, es, ds, di, si, bp, sp, bx, dx, cx, ax, trapno, err, ip, cs, flags, sp_at, ss, fp, oldmask, cr2; };
struct uc32 { u32 flags, link, ss_sp, ss_flags, ss_size; struct sc32 sc; u32 mask[2]; };
struct rt32 { u32 ret, sig, pinfo, puc, info[32]; struct uc32 uc; };
struct old32 { u32 ret, sig; struct sc32 sc; u8 fp_unused[624]; u32 extramask; };

static u32 save_fp(u32 sp, u64 kfp) {                  /* below sp on the guest's stack; returns its address, 0 when it does not fit */
  u32 size, lo, hi; u8 *k = P(kfp);
  k = (u8 *)kfp;
  u32 magic = kfp ? *(u32 *)(k + 464) : 0;
  __asm__ volatile("xgetbv" : "=a"(lo), "=d"(hi) : "c"(0)); lo &= 0xe7;
  if (kfp) size = magic == 0x46505853 ? *(u32 *)(k + 468) : 512; else { u32 a = 13, b, c = 0, d; __asm__ volatile("cpuid" : "+a"(a), "=b"(b), "+c"(c), "=d"(d)); size = b + 4; }
  u32 area = (sp - size) & ~63u, head = area - 112;
  static const u8 zero[64];
  if (ucopy(P(head), zero, 1)) return 0;
  if (kfp) { if (ucopy(P(area), k, size)) return 0; }
  else {
    for (u32 i = 0; i < 9; i++) if (ucopy(P(area + 448 + 64 * (i % 3)), zero, 64)) return 0;
    __asm__ volatile("xsave (%0)" ::"r"((u64)area), "a"(lo), "d"(0) : "memory");
    u32 *sw = P(area + 464); sw[0] = 0x46505853; sw[1] = size; sw[2] = lo; sw[3] = 0; sw[4] = size - 4;
    *(u32 *)P(area + size - 4) = 0x46505845;
  }
  u32 h[7] = {0}; u8 *f = P(area); u16 tag = 0; h[0] = 0xffff0000 | *(u16 *)f; h[1] = 0xffff0000 | *(u16 *)(f + 2);
  for (int i = 0; i < 8; i++) if (!(f[4] >> i & 1)) tag |= 3 << (2 * i);
  h[2] = 0xffff0000 | tag; memcpy(P(head), h, 28);
  for (int i = 0; i < 8; i++) memcpy(P(head + 28 + 10 * i), f + 32 + 16 * i, 10);
  *(u32 *)P(head + 108) = *(u16 *)(f + 2);             /* status, magic 0: the long form follows */
  return head;
}
static void load_fp(u32 head) {
  u8 *a = P(head + 112); if (!head) return;
  if (*(u32 *)(a + 464) == 0x46505853) __asm__ volatile("xrstor (%0)" ::"r"(a), "a"(*(u32 *)(a + 472) & 0xe7), "d"(0) : "memory");
  else __asm__ volatile("fxrstor (%0)" ::"r"(a) : "memory");
}
/* a handler starts with a fresh floating-point state, as the kernel gives it */
static void clean_fp(u64 k) { if (!k) return; *(u16 *)k = 0x37f; *(u32 *)(k + 24) = 0x1f80; if (*(u32 *)(k + 464) == 0x46505853) *(u64 *)(k + 512) = 0; else { memset((void *)(k + 2), 0, 22); memset((void *)(k + 32), 0, 384); } }
/* Puts the guest into its handler: changes S->r, returns the mask to hold meanwhile. */
static u64 deliver(struct gsa a, int sig, const struct ksiginfo *info, u64 old, u64 kfp, u32 err, u32 trapno, u32 cr2) {
  struct regs *r = &S->r;
  if (a.handler == 1) return old;
  if (a.handler <= 1) { default_death(sig); die("still here after a deadly signal"); }
  if (a.flags & 0x80000000) { sa[sig].handler = 0; if (!(BIT(sig) & NEVER)) { struct ksa k = {0}; raw(13, sig, (long)&k, 0, 8, 0, 0); } }
  u32 sp = r->esp; int on = S->alt_size && sp - S->alt_sp <= S->alt_size;
  if (a.flags & 0x08000000 && S->alt_size && !on) sp = S->alt_sp + S->alt_size;
  u32 fp = save_fp(sp, kfp); if (!fp) { default_death(11); }
  struct sc32 sc = {0x2b, 0, 0x2b, 0x2b, r->edi, r->esi, r->ebp, r->esp, r->ebx, r->edx, r->ecx, r->eax, trapno, err, r->eip, 0x23, r->eflags, r->esp, 0x2b, fp, old, cr2};
  u32 f;
  if (a.flags & 4) {
    f = ((fp - sizeof(struct rt32) + 4) & ~15u) - 4; struct rt32 t; memset(&t, 0, sizeof t);
    t.ret = a.flags & 0x04000000 ? a.restorer : vs_rtsigret; t.sig = sig; t.pinfo = f + 16; t.puc = f + 144; info32(t.info, info);
    t.uc.ss_sp = S->alt_sp; t.uc.ss_flags = !S->alt_size ? 2 : on; t.uc.ss_size = S->alt_size; t.uc.sc = sc; t.uc.mask[0] = old; t.uc.mask[1] = old >> 32;
    if (put(f, &t, sizeof t)) default_death(11);
    r->edx = t.pinfo; r->ecx = t.puc;
  } else {
    f = ((fp - sizeof(struct old32) + 4) & ~15u) - 4; struct old32 t; memset(&t, 0, sizeof t);
    t.ret = a.flags & 0x04000000 ? a.restorer : vs_sigret; t.sig = sig; t.sc = sc; t.extramask = old >> 32;
    if (put(f, &t, sizeof t)) default_death(11);
    r->edx = r->ecx = 0;
  }
  r->esp = f; r->eip = a.handler; r->eax = sig; r->eflags &= ~0x500u; S->full = 1;
  return (old | a.mask | (a.flags & 0x40000000 ? 0 : BIT(sig))) & ~NEVER;
}
void deliver_pending(void) {
  struct ksiginfo i = S->pinfo; int sig = S->pending; struct gsa a = {S->psa[0], S->psa[1], S->psa[2], 1, S->pmask2}; S->pending = 0;
  u64 m = deliver(a, sig, &i, S->pmask, 0, 0, 0, 0); static const u32 mx = 0x1f80;
  __asm__ volatile("fninit\n ldmxcsr %0" ::"m"(mx));
  raw(14, 2, (long)&m, 0, 8, 0, 0);
}
static void from_uc(struct uc64 *u) {
  struct regs *r = &S->r;
  r->eax = u->ax; r->ebx = u->bx; r->ecx = u->cx; r->edx = u->dx; r->esi = u->si; r->edi = u->di; r->ebp = u->bp; r->esp = u->sp; r->eip = u->ip; r->eflags = u->fl; r->cs = 0x23;
}
/* The guest loads %fs or %gs with one of the numbers set_thread_area gave out. Nothing stands there, so the
   processor refuses, and the load is done here: the flat segment, with the base beside it. */
static int seg_load(struct uc64 *u) {
  u8 b[12]; if (get(b, u->ip, 12) && get(b, u->ip, 3)) return 0;
  u64 *g[8] = {&u->ax, &u->cx, &u->dx, &u->bx, &u->sp, &u->bp, &u->si, &u->di}; int i = 0, reg; u32 sel = 0;
  while (b[i] == 0x66 || b[i] == 0x2e || b[i] == 0x3e || b[i] == 0x26) i++;
  if (b[i] == 0x8e) {
    int m = b[i + 1], mod = m >> 6, rm = m & 7; reg = m >> 3 & 7; i += 2; if (reg != 4 && reg != 5) return 0;
    if (mod == 3) sel = *g[rm];
    else { u32 a = 0; if (rm == 4) { int s = b[i++]; if ((s >> 3 & 7) != 4) a = (u32)*g[s >> 3 & 7] << (s >> 6); if ((s & 7) == 5 && !mod) { a += *(u32 *)(b + i); i += 4; } else a += *g[s & 7]; } else if (rm == 5 && !mod) { a = *(u32 *)(b + i); i += 4; } else a = *g[rm];
      if (mod == 1) a += (signed char)b[i++]; if (mod == 2) { a += *(u32 *)(b + i); i += 4; } if (get(&sel, a, 2)) return 0; }
  } else if (b[i] == 0x0f && (b[i + 1] == 0xa1 || b[i + 1] == 0xa9)) { reg = b[i + 1] == 0xa1 ? 4 : 5; i += 2; if (get(&sel, u->sp, 2)) return 0; u->sp += 4; }
  else return 0;
  u32 n = ((sel & 0xffff) >> 3) - 12; if (n > 2) return 0;
  if (reg == 5) set_gs(S->tls = S->seg[n]); else set_fs(S->fsb = S->seg[n]);
  u->ip += i; S->traps++; return 1;
}
void host_signal(int sig, struct ksiginfo *info, struct uc64 *u) {
  if (u->cs == 0x23) {
    int trapped = sig == 31 && info->code == 2;                         /* int 0x80, handed back unrun */
    if (sig == 11 && u->trapno == 13 && u->err == 0x402) { trapped = 1; u->ip += 2; }   /* a kernel without a 32-bit side */
    if (trapped) {
      from_uc(u); S->restart_eip = u->ip - 2; S->full = 1; S->traps++;
      u->cs = 0x33; u->ip = (u64)entry_common; u->r15 = (u64)S; u->fl &= ~0x500UL; return;
    }
    if (sig == 11 && u->trapno == 13 && u->err && seg_load(u)) return;
    if ((sig == 11 || sig == 7) && ((S->tls && get_gs() != S->tls) || (S->fsb && get_fs() != S->fsb))) { set_gs(S->tls); set_fs(S->fsb); return; }   /* %gs was loaded: put its base back, again */
    if ((BIT(sig) & NEVER) && sa[sig].handler <= 1) { default_death(sig); return; }
    from_uc(u);
    u64 m = deliver(sa[sig], sig, info, u->mask, u->fp, u->err, u->trapno, u->cr2); struct regs *r = &S->r;
    u->ax = r->eax; u->bx = r->ebx; u->cx = r->ecx; u->dx = r->edx; u->sp = r->esp; u->ip = r->eip; u->fl = r->eflags; u->mask = m;
    clean_fp(u->fp); return;
  }
  char *ip = (char *)u->ip;
  if (sig == 31 && info->code == 2) { u->ax = raw(u->ax, u->di, u->si, u->dx, u->r10, u->r8, u->r9); return; }   /* the 64-bit vDSO asked the kernel after all */
  if ((sig == 11 || sig == 7) && ip == ucopy_insn) { u->ip = (u64)ucopy_bad; return; }
  if (info->code > 0 && info->code != 0x80 && (BIT(sig) & (NEVER | BIT(8) | BIT(4)))) {
    say("xlat: fault in the translator, signal "); dec(sig); say(" at "); hex(u->ip); say(" address "); hex(u->cr2); say("\n"); default_death(sig); return;
  }
  if (ip >= exit_begin && ip < exit_end) {
    u64 m = deliver(sa[sig], sig, info, u->mask, u->fp, 0, 0, 0); u->ip = (u64)leave; u->mask = m; clean_fp(u->fp); return;
  }
  S->pinfo = *info; S->pmask = u->mask; S->psa[0] = sa[sig].handler; S->psa[1] = sa[sig].flags; S->psa[2] = sa[sig].restorer; S->pmask2 = sa[sig].mask; S->pending = sig; u->mask = SIG_HOST;
  if (ip >= gsys_check && ip <= gsys_insn) u->ip = (u64)gsys_intr;
}
static long sys_sigreturn(int rt) {
  struct sc32 sc; u64 m;
  if (rt) { struct uc32 uc; if (get(&uc, S->r.esp - 4 + 144, sizeof uc)) default_death(11); sc = uc.sc; m = uc.mask[0] | (u64)uc.mask[1] << 32;
    S->alt_sp = uc.ss_sp; S->alt_size = uc.ss_flags & 2 ? 0 : uc.ss_size; }
  else { struct old32 o; if (get(&o, S->r.esp - 8, sizeof o)) default_death(11); sc = o.sc; m = sc.oldmask | (u64)o.extramask << 32; }
  struct regs *r = &S->r;
  load_fp(sc.fp);
  r->eax = sc.ax; r->ebx = sc.bx; r->ecx = sc.cx; r->edx = sc.dx; r->esi = sc.si; r->edi = sc.di; r->ebp = sc.bp; r->esp = sc.sp; r->eip = sc.ip;
  r->eflags = (sc.flags & 0x40dd5) | 0x202; S->full = 1; m &= ~NEVER;
  set_mask(m);
  return sc.ax;
}
static long sys_sigaction(int sig, u32 act, u32 oact, int old) {
  if (sig < 1 || sig > 64) return -22;
  u32 a[5], o[5] = {0}; struct gsa prev = sa[sig];
  if (!prev.known) { struct ksa k; if (raw(13, sig, 0, (long)&k, 8, 0, 0)) return -22; prev.handler = k.handler == 1; prev.known = 1; if (sa[sig].known == 0) sa[sig] = prev; }
  if (act) {
    if (get(a, act, old ? 16 : 20)) return -14;
    if (sig == 9 || sig == 19) return -22;
    struct gsa n = {a[0], old ? a[2] : a[1], old ? a[3] : a[2], 1, old ? a[1] : a[3] | (u64)a[4] << 32};
    sa[sig] = n;
    if (n.handler > 1) host_action(sig, n.flags);
    else if (!(BIT(sig) & NEVER)) { struct ksa k = {n.handler, n.flags & 3, 0, 0}; raw(13, sig, (long)&k, 0, 8, 0, 0); }
  }
  if (oact) {
    if (old) { o[0] = prev.handler; o[1] = prev.mask; o[2] = prev.flags; o[3] = prev.restorer; return put(oact, o, 16); }
    o[0] = prev.handler; o[1] = prev.flags; o[2] = prev.restorer; o[3] = prev.mask; o[4] = prev.mask >> 32; return put(oact, o, 20);
  }
  return 0;
}

/* ---- processes and threads ---- */
static long sys_clone(u64 fl, u32 sp, u32 ptid, u32 tls, u32 ctid) {
  u64 all = SIG_HOST, m; struct state *ns; u32 desc[4] = {0}; long r;
  if (fl & 0x80000 && get(desc, tls, 16)) return -14;
  if (gsys(14, 0, (long)&all, (long)&m, 8, 0, 0) == -ERESTART) return -ERESTART;
  if (!(fl & 0x100)) {                                 /* a copy: the same state at the same place */
    lock(); r = raw(56, fl & ~0x80000UL, 0, ptid, ctid, 0, 0); unlock();
    if (!r) { arm(); S->pending = 0; if (sp) S->r.esp = sp; if (fl & 0x80000) S->tls = desc[1]; set_gs(S->tls); set_fs(S->fsb); }
    raw(14, 2, (long)&m, 0, 8, 0, 0); return r;
  }
  ns = new_state(); if (!ns) { raw(14, 2, (long)&m, 0, 8, 0, 0); return -12; }
  ns->r = S->r; ns->r.eax = 0; if (sp) ns->r.esp = sp; ns->full = S->full; ns->tls = fl & 0x80000 ? desc[1] : S->tls; ns->fsb = S->fsb; memcpy(ns->seg, S->seg, 12); ns->seg[0] = ns->tls; ns->pmask = m;
  ns->sat = S->sat; if (!(fl & 0x800)) { ns->sat = (void *)((u64)ns + 4096 + 65536); memcpy(ns->sat, S->sat, sizeof sa0); }
  ns->clear_tid = !!(fl & 0x4000);                     /* vfork: the parent frees the state */
  if (fl & 0x4000) { ns->alt_sp = S->alt_sp; ns->alt_size = S->alt_size; }
  r = clone_raw(fl & ~0x80000UL, ns, ptid, ctid);
  if (r < 0 || fl & 0x4000) raw(11, (long)ns, REGION, 0, 0, 0, 0);
  raw(14, 2, (long)&m, 0, 8, 0, 0);
  return r;
}
static int kind(const char *path, char *interp) {      /* 1: an i386 program; 2: a script, its interpreter in interp */
  u8 h[256]; long fd = raw(2, (long)path, 0x80000, 0, 0, 0, 0); if (fd < 0) return 0;
  long n = raw(0, fd, (long)h, 255, 0, 0, 0); raw(3, fd, 0, 0, 0, 0, 0); if (n < 20) return 0; h[n] = 0;
  if (h[0] == 0x7f && h[1] == 'E' && h[4] == 1 && h[18] == 3) return 1;
  if (h[0] == '#' && h[1] == '!') { long i = 2, k = 0; while (h[i] == ' ') i++; while (h[i] && h[i] != '\n') interp[k++] = h[i++]; interp[k] = 0; return 2; }
  return 0;
}
static long count(u32 v) { u32 p; long n = 0; if (!v) return 0; for (;; n++) { if (get(&p, v + 4 * n, 4)) return -14; if (!p) return n; } }
static long sys_execve(u32 gpath, u32 gargv, u32 genvp) {
  long ac = count(gargv), ec = count(genvp); static char *none[1]; (void)none;
  if (ac < 0 || ec < 0) return -14;
  u64 bytes = (ac + ec + 16) * 8 + 1024; char **v = (void *)raw(9, 0, bytes, 3, 0x22, -1, 0); if ((s64)v < 0) return -12;
  char **e = v + ac + 12, *path = P(gpath), interp[256]; long i, n = 0, r; u32 p;
  char c; if (get(&c, gpath, 1)) { r = -14; goto out; }
  int k = kind(path, interp); char *arg = NULL;
  if (k == 2) { for (char *q = interp; *q; q++) if (*q == ' ') { *q = 0; arg = q + 1; break; } char t[256]; if (kind(interp, t) != 1) k = 0; }
  if (k == 1) { v[n++] = "xlat"; v[n++] = "--argv0"; if (get(&p, gargv, 4)) p = 0; v[n++] = p ? P(p) : ""; v[n++] = path; i = 1; }
  else if (k == 2) { v[n++] = "xlat"; v[n++] = "--argv0"; v[n++] = interp; v[n++] = interp; if (arg) v[n++] = arg; v[n++] = path; i = 1; }
  else i = 0;
  for (; i < ac; i++) { if (get(&p, gargv + 4 * i, 4)) { r = -14; goto out; } v[n++] = P(p); }
  v[n] = NULL;
  for (i = 0; i < ec; i++) { if (get(&p, genvp + 4 * i, 4)) { r = -14; goto out; } e[i] = P(p); }
  e[ec] = NULL;
  r = raw(59, k ? (long)"/proc/self/exe" : (long)path, (long)v, (long)e, 0, 0, 0);
out: raw(11, (long)v, bytes, 0, 0, 0, 0); return r;
}
#include "sys.h"

void dispatch(void) {
  u32 nr = S->r.eax; S->count++;
  S->r.cs = 0x23;
  long r = sys32(nr);
  if (nr == 119 || nr == 173) return;                  /* sigreturn set everything itself */
  if (r == -ERESTART) { S->r.eip = S->restart_eip; S->r.eax = nr; }
  else S->r.eax = r;
}

/* ---- the loader ---- */
struct eh { u8 id[16]; u16 type, mach; u32 ver, entry, phoff, shoff, flags; u16 ehsize, phentsize, phnum, x, y, z; };
struct ph { u32 type, off, vaddr, paddr, filesz, memsz, flags, align; };
struct img { u32 base, entry, phdr, phnum, end; char interp[512]; int xstack; };
static void load(const char *path, struct img *im, int main) {
  long fd = raw(2, (long)path, 0x80000, 0, 0, 0, 0); struct eh h; struct ph p[32];
  if (fd < 0) { say("xlat: cannot open "); say(path); say("\n"); raw(231, 127, 0, 0, 0, 0, 0); }
  if (raw(0, fd, (long)&h, sizeof h, 0, 0, 0) != sizeof h || h.id[4] != 1 || h.mach != 3 || h.phnum > 32) die("not a 32-bit x86 program");
  raw(17, fd, (long)p, h.phnum * sizeof *p, h.phoff, 0, 0);
  u32 lo = ~0u, hi = 0; im->xstack = 1; im->phdr = 0;
  for (int i = 0; i < h.phnum; i++) {
    if (p[i].type == 1) { if ((p[i].vaddr & ~4095u) < lo) lo = p[i].vaddr & ~4095u; if (p[i].vaddr + p[i].memsz > hi) hi = p[i].vaddr + p[i].memsz; }
    if (p[i].type == 3 && p[i].filesz < 512) { raw(17, fd, (long)im->interp, p[i].filesz, p[i].off, 0, 0); im->interp[p[i].filesz] = 0; }
    if (p[i].type == 0x6474e551) im->xstack = p[i].flags & 1;
  }
  u32 bias = 0; hi = (hi + 4095) & ~4095u;
  long a = low_mmap(h.type == 3 ? main ? 0x56555000 : 0 : lo, hi - lo, 0, h.type == 3 ? 0x4022 : 0x104022, -1, 0);
  if (a < 0) die("no room for the program in the lowest 4 GB");
  bias = a - lo;
  for (int i = 0; i < h.phnum; i++) if (p[i].type == 1) {
    u32 v = p[i].vaddr + bias, s = v & ~4095u, fe = v + p[i].filesz, me = (v + p[i].memsz + 4095) & ~4095u, prot = (p[i].flags & 4 ? 1 : 0) | (p[i].flags & 2 ? 2 : 0) | (p[i].flags & 1 ? 4 : 0);
    if (p[i].filesz && raw(9, s, fe - s, prot, 0x12, fd, p[i].off & ~4095u) < 0) die("mapping the program");
    if (p[i].memsz > p[i].filesz) {
      u32 z = p[i].filesz ? (fe + 4095) & ~4095u : s;
      if (prot & 2 && p[i].filesz) memset(P(fe), 0, z - fe < me - fe ? z - fe : me - fe);
      if (me > z) raw(9, z, me - z, prot, 0x32, -1, 0);
    }
    if (h.phoff >= p[i].off && h.phoff < p[i].off + p[i].filesz) im->phdr = v + h.phoff - p[i].off;
  }
  raw(3, fd, 0, 0, 0, 0, 0);
  im->base = bias; im->entry = h.entry + bias; im->phnum = h.phnum; im->end = hi + bias;
}
/* the 64-bit vDSO's clock, asked without entering the kernel */
static void find_clock(u64 v) {
  if (!v) return; u8 *b = (void *)v; u64 *ph = (void *)(b + *(u64 *)(b + 32)), dyn = 0, load = 0; int n = *(u16 *)(b + 56);
  for (int i = 0; i < n; i++, ph += 7) { if ((u32)ph[0] == 1) load = v + ph[1] - ph[2]; if ((u32)ph[0] == 2) dyn = v + ph[1]; }
  u64 *d = (void *)dyn, sym = 0, str = 0; u32 *hash = 0; for (; dyn && d[0]; d += 2) { if (d[0] == 5) str = load + d[1]; if (d[0] == 6) sym = load + d[1]; if (d[0] == 4) hash = (void *)(load + d[1]); }
  if (!sym || !str) return; u32 cnt = hash ? hash[1] : (str - sym) / 24;
  for (u32 i = 0; i < cnt; i++) { u8 *y = (void *)(sym + 24 * i); if (eq((char *)str + *(u32 *)y, "__vdso_clock_gettime")) vclock = (void *)(load + *(u64 *)(y + 8)); }
}
void start_c(u64 *sp) {
  long argc = sp[0]; char **argv = (char **)(sp + 1), **envp = argv + argc + 1, **q = envp; long envc = 0;
  while (*q) { if (starts(*q, "X32ROOT=")) root32 = *q + 8; if (starts(*q, "X32TRACE=")) trace = 1; if (starts(*q, "X32NOSUD=")) no_sud = 1; q++; envc++; }
  u64 *aux = (u64 *)(q + 1), av[64] = {0}; for (u64 *a = aux; a[0]; a += 2) if (a[0] < 64) av[a[0]] = a[1];
  S = new_state(); memset(S, 0, sizeof *S); S->sat = sa0;
  if (!(av[26] & 2)) die("this processor or kernel has no FSGSBASE");
  char *argv0; char **rest; char *path;                /* binfmt_misc gives: xlat PATH [ARGV0 when AT_FLAGS says so] ARGS */
  if (argc < 2) die("usage: xlat PROGRAM ARGS...");
  if (eq(argv[1], "--argv0") && argc >= 4) { argv0 = argv[2]; path = argv[3]; rest = argv + 4; }
  else if (av[8] & 1) { path = argv[1]; argv0 = argv[2]; rest = argv + 3; }
  else { path = argv0 = argv[1]; rest = argv + 2; }
  mark(0, 16, 1); mark(0xfeff0, 0x1010, 1);
  /* the page that stands in for the kernel's vDSO */
  extern const u8 vdso_image[], vdso_image_end[];
  long vs = low_mmap(0, 8192, 3, 0x22, -1, 0); memcpy(P(vs), vdso_image, vdso_image_end - vdso_image);
  *(u32 *)P(vs + A_v_far) = vs + A_v_low; *(u64 *)P(vs + A_v_target) = (u64)entry_vdso;
  raw(10, vs, 8192, 5, 0, 0, 0); vs_start = vs + A___kernel_vsyscall; vs_ret = vs + A_v_ret; vs_sigret = vs + A___kernel_sigreturn; vs_rtsigret = vs + A___kernel_rt_sigreturn;
  find_clock(av[33]);
  struct img im = {0}, in = {0}; load(path, &im, 1);
  { char b[40] = "/proc/self/fd/", *d = b + 14; long fd = raw(2, (long)path, 0x280000, 0, 0, 0, 0), n = fd; if (n >= 10) *d++ = '0' + n / 10; *d++ = '0' + n % 10; *d = 0;
    n = raw(89, (long)b, (long)exe_path, 4095, 0, 0, 0); if (n > 0) exe_path[n] = 0; raw(3, fd, 0, 0, 0, 0, 0); }
  { char *b = path; for (char *c = path; *c; c++) if (*c == '/') b = c + 1; raw(157, 15, (long)b, 0, 0, 0, 0); }
  brk0 = brk_now = im.end;
  if (im.interp[0]) {
    char full[1024]; const char *ip = im.interp;
    if (root32 && raw(21, (long)ip, 4, 0, 0, 0, 0)) { size_t n = len(root32); memcpy(full, root32, n); memcpy(full + n, ip, len(ip) + 1); ip = full; }
    load(ip, &in, 0);
  }
  long st = low_mmap(0, (8 << 20) + 65536, im.xstack ? 7 : 3, 0x4022, -1, 0); if (st < 0) die("no stack");
  raw(10, st, 65536, 0, 0, 0, 0); st += 65536;
  u32 top = st + (8 << 20) - 16, nargs = argc - (rest - argv); 
#define PUSHSTR(s) ({ size_t n_ = len(s) + 1; top -= n_; memcpy(P(top), s, n_); top; })
  u32 ex = PUSHSTR(path), plat = PUSHSTR("i686"); top -= 16; u32 rnd = top; memcpy(P(rnd), (void *)av[25], 16);
  u32 *vec = P(st); u32 n = 0; vec[n++] = nargs + 1; vec[n++] = PUSHSTR(argv0);  /* built at the foot of the stack, then moved up */
  for (u32 i = 0; i < nargs; i++) vec[n++] = PUSHSTR(rest[i]);
  vec[n++] = 0; for (long i = 0; i < envc; i++) vec[n++] = PUSHSTR(envp[i]);
  vec[n++] = 0;
#define AUX(t, x) (vec[n++] = (t), vec[n++] = (x))
  AUX(32, vs_start); AUX(33, vs); AUX(16, av[16]); AUX(6, 4096); AUX(17, 100); AUX(3, im.phdr); AUX(4, 32); AUX(5, im.phnum); AUX(7, in.base); AUX(8, 0); AUX(9, im.entry);
  AUX(11, av[11]); AUX(12, av[12]); AUX(13, av[13]); AUX(14, av[14]); AUX(23, 0); AUX(25, rnd); AUX(26, 0); AUX(31, ex); AUX(15, plat); AUX(0, 0);
  top = (top - 4 * n) & ~15u; memcpy(P(top), vec, 4 * n); memset(vec, 0, 4 * n);
  S->r.esp = top; S->r.eip = in.entry ? in.entry : im.entry; S->r.cs = 0x23; S->r.eflags = 0x202; S->full = 1;
  host_action(11, 0); host_action(7, 0); host_action(31, 0);
  __asm__ volatile("mov %0,%%ds\n mov %0,%%es" ::"r"(0x2b));
  set_gs(0); arm();
  __asm__ volatile("jmp leave");
}
