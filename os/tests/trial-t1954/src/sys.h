/* The requests: number and layout of i386 to number and layout of x86-64. */
struct ts64 { s64 s, ns; };
static long ts_in(struct ts64 *t, u32 g, int wide) { u32 v[3]; long e = get(v, g, wide ? 12 : 8); if (e) return e; t->s = wide ? (s64)(v[0] | (u64)v[1] << 32) : (s32)v[0]; t->ns = (s32)v[wide ? 2 : 1]; return 0; }
static long ts_out(u32 g, const struct ts64 *t, int wide) { if (wide) return put(g, t, 16); s32 v[2] = {t->s, t->ns}; return put(g, v, 8); }
static long stat_out(u32 g, const u8 *s) {
  u32 o[24] = {0}; const u64 *q = (void *)s; const u32 *w = (void *)s;
  o[0] = q[0]; o[1] = q[0] >> 32; o[3] = q[1]; o[4] = w[6]; o[5] = q[2]; o[6] = w[7]; o[7] = w[8]; o[8] = q[5]; o[9] = q[5] >> 32; o[11] = q[6]; o[12] = q[6] >> 32; o[13] = q[7];
  o[14] = q[8]; o[15] = q[8] >> 32; o[16] = q[9]; o[17] = q[10]; o[18] = q[11]; o[19] = q[12]; o[20] = q[13]; o[21] = q[14]; o[22] = q[1]; o[23] = q[1] >> 32;
  return put(g, o, 96);
}
static long statfs_out(u32 g, const u64 *s) {
  u32 o[21] = {0}; o[0] = s[0]; o[1] = s[1]; memcpy(o + 2, s + 2, 48); o[14] = s[8]; o[15] = s[9]; o[16] = s[10]; return put(g, o, 84);
}
static long rusage_out(u32 g, const s64 *s) { s32 o[18]; for (int i = 0; i < 18; i++) o[i] = s[i]; return put(g, o, 72); }
static long iov_in(u64 *v, u32 g, u32 n) { u32 t[2]; if (n > 1024) return -22; for (u32 i = 0; i < n; i++) { if (get(t, g + 8 * i, 8)) return -14; v[2 * i] = t[0]; v[2 * i + 1] = t[1]; } return 0; }
static long flock_call(long fd, long cmd, u32 g, int wide) {
  struct { u16 type, whence; u32 pad; s64 start, len; s32 pid, pad2; } k = {0}; u8 b[24]; long r;
  if (get(b, g, wide ? 24 : 16)) return -14;
  k.type = *(u16 *)b; k.whence = *(u16 *)(b + 2);
  if (wide) { k.start = *(s64 *)(b + 4); k.len = *(s64 *)(b + 12); k.pid = *(s32 *)(b + 20); } else { k.start = *(s32 *)(b + 4); k.len = *(s32 *)(b + 8); k.pid = *(s32 *)(b + 12); }
  r = gsys(72, fd, cmd, (long)&k, 0, 0, 0); if (r < 0 || (cmd != 5 && cmd != 36)) return r;
  *(u16 *)b = k.type; *(u16 *)(b + 2) = k.whence;
  if (wide) { *(s64 *)(b + 4) = k.start; *(s64 *)(b + 12) = k.len; *(s32 *)(b + 20) = k.pid; } else { *(s32 *)(b + 4) = k.start; *(s32 *)(b + 8) = k.len; *(s32 *)(b + 12) = k.pid; }
  return put(g, b, wide ? 24 : 16);
}
struct msg64 { u64 name; u32 namelen, p; u64 iov, iovlen, ctl, ctllen; u32 flags, p2; };
static long sys_msg(int send, long fd, u32 g, long flags) {
  u32 m[7]; u64 iov[2 * 256]; u8 c[4096]; long r; if (get(m, g, 28)) return -14;
  if (m[3] > 256 || iov_in(iov, m[2], m[3])) return -14;
  struct msg64 k = {m[0], m[1], 0, (u64)iov, m[3], 0, 0, m[6], 0};
  if (m[4] && m[5]) {
    k.ctl = (u64)c; k.ctllen = sizeof c / 2;
    if (send) { u32 o = 0, in = 0, h[3]; while (in + 12 <= m[5]) { if (get(h, m[4] + in, 12)) return -14; if (h[0] < 12 || h[0] > 1500 || o > 2000) return -22; *(u64 *)(c + o) = h[0] + 4; *(u32 *)(c + o + 8) = h[1]; *(u32 *)(c + o + 12) = h[2]; if (get(c + o + 16, m[4] + in + 12, h[0] - 12)) return -14; o += (h[0] + 4 + 7) & ~7u; in += (h[0] + 3) & ~3u; } k.ctllen = o; }
    else { u64 room = (u64)m[5] + m[5] / 3 + 8; if (room < k.ctllen) k.ctllen = room; }
  }
  r = gsys(send ? 46 : 47, fd, (long)&k, flags, 0, 0, 0); if (r < 0 || send) return r;
  u32 o = 0; for (u64 in = 0; m[4] && in + 16 <= k.ctllen;) { u64 l = *(u64 *)(c + in); if (l < 16) break; u32 h[3] = {l - 4, *(u32 *)(c + in + 8), *(u32 *)(c + in + 12)}; if (o + h[0] > m[5]) { k.flags |= 8; break; } put(m[4] + o, h, 12); put(m[4] + o + 12, c + in + 16, l - 16); o += (h[0] + 3) & ~3u; in += (l + 7) & ~7UL; }
  m[1] = k.namelen; m[5] = o; m[6] = k.flags; return put(g, m, 28) ? -14 : r;
}
static long sys_sockopt(int set, long fd, long lv, long opt, u32 val, u32 l) {
  if (set && lv == 1 && (opt == 26 || opt == 51)) { u32 g[2]; u64 q[2]; if (l < 8) return -22; if (get(g, val, 8)) return -14; q[0] = (u16)g[0]; q[1] = g[1]; return raw(54, fd, lv, opt, (long)q, 16, 0); }   /* a packet filter: length and pointer */
  if (lv == 1 && (opt == 20 || opt == 21)) {           /* the two old timeouts are pairs of longs */
    s64 t[2]; s32 v[2]; if (set) { if (get(v, val, 8)) return -14; t[0] = v[0]; t[1] = v[1]; return raw(54, fd, lv, opt, (long)t, 16, 0); }
    u32 n = 16; long r = raw(55, fd, lv, opt, (long)t, (long)&n, 0); if (r) return r; v[0] = t[0]; v[1] = t[1]; n = 8; return put(val, v, 8) | put(l, &n, 4);
  }
  return raw(set ? 54 : 55, fd, lv, opt, val, l, 0);
}
static long futex(u32 a, u32 op, u32 v, u32 t, u32 a2, u32 v3, int wide) {
  int c = op & 127; struct ts64 ts; u64 t4 = t;
  if (c == 0 || c == 6 || c == 9 || c == 11 || c == 13) { if (t) { if (ts_in(&ts, t, wide)) return -14; t4 = (u64)&ts; } }
  return gsys(202, a, (s32)op, v, t4, a2, v3);
}
/* Graphics: of the requests that Mesa makes today, DRM_IOCTL_VERSION and a few more hold pointers or longs. */
static long sys_ioctl(long fd, u32 cmd, u32 arg) {
  if (cmd == 0xc0246400) {
    u32 v[9]; if (get(v, arg, 36)) return -14;
    u64 k[8] = {0, 0, v[3], v[4], v[5], v[6], v[7], v[8]}; long r = gsys(16, fd, 0xc0406400, (long)k, 0, 0, 0); if (r) return r;
    v[0] = k[0]; v[1] = k[0] >> 32; v[2] = k[1]; v[3] = k[2]; v[5] = k[4]; v[7] = k[6]; return put(arg, v, 36);
  }
  return gsys(16, fd, cmd, arg, 0, 0, 0);
}
/* the program's own name behind /proc/self/exe and /proc/PID/exe */
static const char *path_fix(u32 g) {
  char b[24]; int i = 0; if (get(b, g, 6)) return P(g); b[6] = 0; if (!eq(b, "/proc/")) return P(g);
  do if (i > 16 || get(b + i, g + 6 + i, 1)) return P(g); while (b[i++]);
  if (starts(b, "self")) i = 4; else { long n = 0; for (i = 0; b[i] >= '0' && b[i] <= '9'; i++) n = n * 10 + b[i] - '0'; if (!i || n != raw(39, 0, 0, 0, 0, 0, 0)) return P(g); }
  return eq(b + i, "/exe") ? exe_path : P(g);
}

#define G(n, ...) gsys(n, __VA_ARGS__)
#define A0 (long)a
#define SAME0(n) return G(n, 0, 0, 0, 0, 0, 0)
#define SAME(n) return G(n, a, b, c, d, e, f)
static long sys32(u32 nr) {
  u32 a = S->r.ebx, b = S->r.ecx, c = S->r.edx, d = S->r.esi, e = S->r.edi, f = S->r.ebp; long r; struct ts64 t, t2; u64 q[40];
  s32 fd = a;
  switch (nr) {
  case 0: return -4;
  case 1: { u64 m = ALLSIG; if (G(14, 0, (long)&m, 0, 8, 0, 0) == -ERESTART) return -ERESTART; } if (S->clear_tid == 1) { raw(60, a, 0, 0, 0, 0, 0); } free_and_exit(S, a);
  case 2: return sys_clone(17, 0, 0, 0, 0);
  case 3: SAME(0); case 4: SAME(1);
  case 5: return G(2, (long)path_fix(a), b, c, 0, 0, 0);
  case 6: SAME(3);
  case 7: return G(61, (s32)a, b, (s32)c, 0, 0, 0);
  case 9: SAME(86); case 10: SAME(87);
  case 11: return sys_execve(a, b, c);
  case 12: SAME(80);
  case 13: r = raw(201, 0, 0, 0, 0, 0, 0); { s32 x = r; if (a && put(a, &x, 4)) return -14; } return r;
  case 15: SAME(90);
  case 19: r = G(8, fd, (s32)b, c, 0, 0, 0); return r > 0x7fffffffL ? -75 : r;
  case 20: SAME0(39);
  case 27: SAME(37); case 29: SAME0(34); case 33: SAME(21);
  case 37: return raw(62, (s32)a, (s32)b, 0, 0, 0, 0);
  case 38: SAME(82); case 39: SAME(83); case 40: SAME(84); case 41: SAME(32); case 42: SAME(22);
  case 43: { s64 x[4]; r = raw(100, (long)x, 0, 0, 0, 0, 0); u32 y[4] = {x[0], x[1], x[2], x[3]}; if (a && put(a, y, 16)) return -14; return (s32)r; }
  case 45: return sys_brk(a);
  case 54: return sys_ioctl(fd, b, c);
  case 57: return G(109, (s32)a, (s32)b, 0, 0, 0, 0);
  case 60: SAME(95); case 63: SAME(33); case 64: SAME0(110); case 65: SAME0(111); case 66: SAME0(112);
  case 67: return sys_sigaction(a, b, c, 1);
  case 75: case 191: { u32 v[2]; if (nr == 75) { if (get(v, b, 8)) return -14; q[0] = v[0] == ~0u ? ~0UL : v[0]; q[1] = v[1] == ~0u ? ~0UL : v[1]; return raw(160, a, (long)q, 0, 0, 0, 0); } r = raw(97, a, (long)q, 0, 0, 0, 0); if (r) return r; v[0] = q[0] > 0xfffffffe ? ~0u : q[0]; v[1] = q[1] > 0xfffffffe ? ~0u : q[1]; return put(b, v, 8); }
  case 77: r = raw(98, (s32)a, (long)q, 0, 0, 0, 0); return r ? r : rusage_out(b, (void *)q);
  case 78: { s64 tv[2]; r = raw(96, (long)tv, 0, 0, 0, 0, 0); s32 v[2] = {tv[0], tv[1]}; if (a && put(a, v, 8)) return -14; s32 z[2] = {0}; if (b) put(b, z, 8); return r; }
  case 83: SAME(88);
  case 85: { const char *p = path_fix(a); if (p == exe_path) { u32 n = len(p); if (n > c) n = c; return put(b, p, n) ? -14 : (long)n; } SAME(89); }
  case 90: { u32 v[6]; if (get(v, a, 24)) return -14; return low_mmap(v[0], v[1], v[2], v[3], (s32)v[4], v[5]); }
  case 91: return low_munmap(a, b);
  case 94: SAME(91); case 97: return G(141, a, (s32)b, (s32)c, 0, 0, 0); case 96: return G(140, a, (s32)b, 0, 0, 0, 0);
  case 102: { u32 v[6] = {0}; static const u8 n[] = {0, 3, 3, 3, 2, 3, 3, 3, 4, 4, 4, 6, 6, 2, 5, 5, 3, 3, 4}; if (a > 18 || get(v, b, 4 * n[a])) return a > 18 ? -22 : -14;
    static const u8 m[] = {0, 41, 49, 42, 50, 43, 51, 52, 53, 44, 45, 44, 45, 48, 54, 55, 46, 47, 0};
    if (a == 14 || a == 15) return sys_sockopt(a == 14, v[0], v[1], v[2], v[3], v[4]); if (a == 16 || a == 17) return sys_msg(a == 16, v[0], v[1], v[2]);
    if (a == 9 || a == 10) v[4] = v[5] = 0; if (a == 18) return G(288, v[0], v[1], v[2], v[3], 0, 0); return G(m[a], v[0], v[1], v[2], v[3], v[4], v[5]); }
  case 104: { s32 v[4]; s64 i[4], o[4]; if (b && get(v, b, 16)) return -14; for (int k = 0; k < 4; k++) i[k] = v[k]; r = raw(38, a, b ? (long)i : 0, (long)o, 0, 0, 0); if (r || !c) return r; for (int k = 0; k < 4; k++) v[k] = o[k]; return put(c, v, 16); }
  case 105: { s32 v[4]; s64 o[4]; r = raw(36, a, (long)o, 0, 0, 0, 0); if (r) return r; for (int k = 0; k < 4; k++) v[k] = o[k]; return put(b, v, 16); }
  case 114: r = G(61, (s32)a, b, (s32)c, d ? (long)q : 0, 0, 0); if (r > 0 && d) rusage_out(d, (void *)q); return r;
  case 116: { r = raw(99, (long)q, 0, 0, 0, 0, 0); u32 o[16] = {0}, u = 1; while (u < 4096 && (q[4] / u >> 32 || q[8] / u >> 32)) u <<= 1; o[0] = q[0]; for (int k = 1; k < 4; k++) o[k] = q[k]; for (int k = 4; k < 10; k++) o[k] = q[k] / u; o[10] = q[10]; o[13] = u; return put(a, o, 64) ? -14 : r; }
  case 118: SAME(74); case 148: SAME(75);
  case 119: return sys_sigreturn(0);
  case 120: return sys_clone(a, b, c, d, e);
  case 122: { char u[390]; r = raw(63, (long)u, 0, 0, 0, 0, 0); memcpy(u + 260, "i686", 5); return put(a, u, 390) ? -14 : r; }
  case 125: SAME(10);
  case 132: return raw(121, (s32)a, 0, 0, 0, 0, 0); case 133: SAME(81); case 136: return raw(135, a, 0, 0, 0, 0, 0);
  case 140: r = G(8, fd, (s64)((u64)b << 32 | c), e, 0, 0, 0); if (r < 0) return r; return put(d, &r, 8);
  case 142: case 308: case 413: { u32 m[2] = {0}; u64 ms[2], keep; struct ts64 *p = 0; if (e) { if (ts_in(&t, e, nr == 413)) return -14; if (nr == 142) t.ns *= 1000; p = &t; } if (nr != 142 && f && get(m, f, 8)) return -14; if (m[0]) { if (get(&keep, m[0], 8)) return -14; keep &= ~NEVER; } ms[0] = (u64)&keep; ms[1] = m[1];
    r = G(270, a, b, c, d, (long)p, m[0] ? (long)ms : 0); if (e) { if (nr == 142) t.ns /= 1000; ts_out(e, &t, nr == 413); } return r; }
  case 143: SAME(73); case 144: SAME(26);
  case 145: case 146: { u64 v[2 * 1024]; r = iov_in(v, b, c); return r ? r : G(nr == 145 ? 19 : 20, fd, (long)v, c, 0, 0, 0); }
  case 150: SAME(149); case 151: SAME(150);
  case 154: SAME(142); case 155: SAME(143); case 156: SAME(144); case 157: SAME(145); case 158: SAME0(24); case 159: SAME(146); case 160: SAME(147);
  case 162: case 407: case 267: { int w = nr == 407; u32 in = nr == 162 ? a : c, out = nr == 162 ? b : d; if (ts_in(&t, in, w)) return -14; r = nr == 162 ? G(35, (long)&t, (long)&t2, 0, 0, 0, 0) : G(230, a, b, (long)&t, (long)&t2, 0, 0); if (r == -4 && out && !(nr != 162 && b & 1)) ts_out(out, &t2, w); return r; }
  case 163: return low_mremap(a, b, c, d, e);
  case 168: return G(7, a, b, (s32)c, 0, 0, 0);
  case 172: return G(157, (s32)a, b, c, d, e, 0);
  case 173: return sys_sigreturn(1);
  case 174: return d == 8 ? sys_sigaction(a, b, c, 0) : -22;
  case 175: { u64 m; if (d != 8) return -22; if (b) { if (get(&m, b, 8)) return -14; m &= ~NEVER; } return G(14, a, b ? (long)&m : 0, c, 8, 0, 0); }
  case 126: { u32 m; u64 k, o; if (b) { if (get(&m, b, 4)) return -14; k = m & ~NEVER; } r = G(14, a, b ? (long)&k : 0, (long)&o, 8, 0, 0); m = o; if (!r && c) return put(c, &m, 4); return r; }
  case 176: SAME(127);
  case 177: case 421: { struct ksiginfo i; if (c && ts_in(&t, c, nr == 421)) return -14; r = G(128, a, (long)&i, c ? (long)&t : 0, 8, 0, 0); if (r > 0 && b) { u32 o[32]; info32(o, &i); put(b, o, 128); } return r; }
  case 178: { u32 o[32]; struct ksiginfo i = {0}; if (get(o, c, 128)) return -14; i.signo = o[0]; i.err = o[1]; i.code = o[2]; i.u.w[0] = o[3]; i.u.w[1] = o[4]; i.u.w[2] = o[5]; return raw(129, (s32)a, b, (long)&i, 0, 0, 0); }
  case 179: { u64 m; if (get(&m, a, 8)) return -14; m &= ~NEVER; return G(130, (long)&m, 8, 0, 0, 0, 0); }
  case 180: return G(17, fd, b, c, (s64)((u64)e << 32 | d), 0, 0); case 181: return G(18, fd, b, c, (s64)((u64)e << 32 | d), 0, 0);
  case 183: SAME(79);
  case 186: { u32 v[3]; if (b) { int on = S->alt_size && S->r.esp - S->alt_sp <= S->alt_size; v[0] = S->alt_sp; v[1] = !S->alt_size ? 2 : on; v[2] = S->alt_size; if (put(b, v, 12)) return -14; if (on && a) return -1; } if (a) { if (get(v, a, 12)) return -14; if (v[1] & 2) S->alt_size = 0; else if (v[2] < 2048) return -12; else { S->alt_sp = v[0]; S->alt_size = v[2]; } } return 0; }
  case 187: { s32 o; s64 k; if (c) { if (get(&o, c, 4)) return -14; k = o; } r = G(40, fd, b, c ? (long)&k : 0, d, 0, 0); if (c) { o = k; put(c, &o, 4); } return r; }
  case 147: SAME(124); case 14: SAME(133); case 16: SAME(94); case 182: SAME(92); case 36: SAME0(162); case 23: SAME(105); case 46: SAME(106); case 34: SAME(34); case 152: SAME(151); case 153: SAME0(152);
  case 226: SAME(188); case 227: SAME(189); case 228: SAME(190); case 229: SAME(191); case 230: SAME(192); case 231: SAME(193); case 232: SAME(194); case 233: SAME(195); case 234: SAME(196); case 235: SAME(197); case 236: SAME(198); case 237: SAME(199);
  case 184: SAME(125); case 185: SAME(126); case 289: SAME(251); case 290: SAME(252); case 297: SAME(259); case 315: SAME(276); case 318: SAME(309); case 351: SAME(314); case 352: SAME(315); case 375: SAME(324); case 438: SAME(438); case 444: SAME(444); case 445: SAME(445); case 446: SAME(446);
  case 250: return G(221, fd, (s64)((u64)c << 32 | b), d, e, 0, 0); case 225: return G(187, fd, (s64)((u64)c << 32 | b), d, 0, 0, 0);
  case 264: case 404: if (ts_in(&t, b, nr == 404)) return -14; return raw(227, (s32)a, (long)&t, 0, 0, 0, 0);
  case 161: case 423: r = raw(148, (s32)a, (long)&t, 0, 0, 0, 0); return r ? r : ts_out(b, &t, nr == 423);
  case 30: { s32 v[2]; s64 k[2]; if (b) { if (get(v, b, 8)) return -14; k[0] = v[0]; k[1] = v[1]; } return G(132, a, b ? (long)k : 0, 0, 0, 0, 0); }
  case 271: case 299: { s32 v[4]; s64 k[4]; u32 tv = nr == 271 ? b : c; if (tv) { if (get(v, tv, 16)) return -14; for (int i = 0; i < 4; i++) k[i] = v[i]; } return nr == 271 ? G(235, a, tv ? (long)k : 0, 0, 0, 0, 0) : G(261, fd, b, tv ? (long)k : 0, 0, 0, 0); }
  case 333: case 334: { u64 v[2 * 1024]; r = iov_in(v, b, c); return r ? r : G(nr == 333 ? 295 : 296, fd, (long)v, c, (s64)((u64)e << 32 | d), 0, 0); }
  case 347: case 348: { u64 v[2 * 256], w[2 * 256]; if (c > 256 || e > 256) return -22; r = iov_in(v, b, c); if (!r) r = iov_in(w, d, e); return r ? r : G(nr == 347 ? 310 : 311, (s32)a, (long)v, c, (long)w, e, f); }
  case 358: return -38;
  case 395: SAME(29); case 398: r = raw(67, a, 0, 0, 0, 0, 0); return r; case 397: return low_shmat(a, b, c); case 396: if ((b & 0xff) == 0) return raw(31, a, 0, 0, 0, 0, 0); return -38;
  case 117: { u32 op = a & 0xffff; if (op == 21) { r = low_shmat(b, e, c); if (r < 0) return r; u32 x = r; return put(d, &x, 4); } if (op == 22) return raw(67, e, 0, 0, 0, 0, 0); if (op == 23) return raw(29, b, c, d, 0, 0, 0); if (op == 24 && (c & 0xff) == 0) return raw(31, b, 0, 0, 0, 0, 0); break; }
  case 190: return sys_clone(0x4111, 0, 0, 0, 0);
  case 192: return low_mmap(a, b, c, d, (s32)e, (u64)f << 12);
  case 193: return G(76, a, (s64)((u64)c << 32 | b), 0, 0, 0, 0); case 194: return G(77, fd, (s64)((u64)c << 32 | b), 0, 0, 0, 0);
  case 195: case 196: case 197: r = nr == 197 ? G(5, fd, (long)q, 0, 0, 0, 0) : G(nr == 195 ? 4 : 6, (long)path_fix(a), (long)q, 0, 0, 0, 0); return r ? r : stat_out(b, (void *)q);
  case 300: r = G(262, fd, b, (long)q, d, 0, 0); return r ? r : stat_out(c, (void *)q);
  case 198: SAME(94); case 199: SAME0(102); case 200: SAME0(104); case 201: SAME0(107); case 202: SAME0(108); case 24: SAME0(102); case 47: SAME0(104); case 49: SAME0(107); case 50: SAME0(108);
  case 205: SAME(115); case 206: SAME(116); case 209: SAME(118); case 211: SAME(120); case 207: SAME(93); case 212: SAME(92);
  case 208: SAME(117); case 210: SAME(119); case 213: SAME(105); case 214: SAME(106); case 203: SAME(113); case 204: SAME(114);
  case 219: SAME(28); case 218: SAME(27); case 220: SAME(217);
  case 55: case 221: { s32 cm = b; if (cm >= 12 && cm <= 14) return flock_call(fd, cm - 7, c, 1); if (cm >= 5 && cm <= 7) return flock_call(fd, cm, c, 0); if (cm >= 36 && cm <= 38) return flock_call(fd, cm, c, 1); return G(72, fd, cm, c, 0, 0, 0); }
  case 224: SAME0(186); case 238: SAME(200); case 239: SAME(40);
  case 240: return futex(a, b, c, d, e, f, 0); case 422: return futex(a, b, c, d, e, f, 1);
  case 241: SAME(203); case 242: SAME(204);
  case 243: { u32 v[4]; if (get(v, a, 16)) return -14; u32 n = v[0] - 12; if ((s32)v[0] == -1) { for (n = 0; n < 2 && S->seg[n]; n++) ; v[0] = 12 + n; } if (n > 2) return -22; S->seg[n] = v[1]; return put(a, v, 16); }
  case 252: raw(231, (s32)a, 0, 0, 0, 0, 0);
  case 254: SAME(213); case 255: SAME(233); case 256: return G(232, fd, b, c, (s32)d, 0, 0); case 319: { u64 m; if (e && get(&m, e, 8)) return -14; m &= ~NEVER; return G(281, fd, b, c, (s32)d, e ? (long)&m : 0, 8); }
  case 258: SAME(218);
  case 259: { u32 v[16]; u64 k[8] = {0}; if (b) { if (get(v, b, 64)) return -14; k[0] = v[0]; k[1] = v[1] | (u64)v[2] << 32; k[2] = v[3]; } return raw(222, a, b ? (long)k : 0, c, 0, 0, 0); }
  case 260: case 409: { int w = nr == 409; struct ts64 i[2], o[2]; if (ts_in(i, c, w) || ts_in(i + 1, c + (w ? 16 : 8), w)) return -14; r = raw(223, a, b, (long)i, (long)o, 0, 0); if (!r && d) { ts_out(d, o, w); ts_out(d + (w ? 16 : 8), o + 1, w); } return r; }
  case 261: case 408: { int w = nr == 408; struct ts64 o[2]; r = raw(224, a, (long)o, 0, 0, 0, 0); if (!r) { ts_out(b, o, w); ts_out(b + (w ? 16 : 8), o + 1, w); } return r; }
  case 262: SAME(225); case 263: SAME(226);
  case 265: case 403: r = vclock ? vclock((s32)a, &t) : raw(228, (s32)a, (long)&t, 0, 0, 0, 0); return r ? r : ts_out(b, &t, nr == 403);
  case 266: case 406: r = raw(229, (s32)a, (long)&t, 0, 0, 0, 0); return r || !b ? r : ts_out(b, &t, nr == 406);
  case 268: case 269: { if (b != 84) return -22; r = nr == 269 ? G(138, fd, (long)q, 0, 0, 0, 0) : G(137, a, (long)q, 0, 0, 0, 0); return r ? r : statfs_out(c, q); }
  case 270: return raw(234, (s32)a, (s32)b, (s32)c, 0, 0, 0);
  case 272: return G(221, fd, (s64)((u64)c << 32 | b), (s64)((u64)e << 32 | d), f, 0, 0);
  case 284: { struct ksiginfo i = {0}; r = G(247, a, (s32)b, (long)&i, (s32)d, e ? (long)q : 0, 0); if (r) return r; u32 o[32]; if (i.signo) info32(o, &i); else memset(o, 0, 128); if (c && put(c, o, 128)) return -14; if (e) rusage_out(e, (void *)q); return 0; }
  case 291: SAME0(253); case 292: SAME(254); case 293: SAME(255); case 332: SAME(294);
  case 295: return G(257, fd, (long)path_fix(b), c, d, 0, 0); case 296: return G(258, fd, b, c, 0, 0, 0); case 298: return G(260, fd, b, c, d, e, 0); case 301: return G(263, fd, b, c, 0, 0, 0); case 302: return G(264, fd, b, (s32)c, d, 0, 0);
  case 303: return G(265, fd, b, (s32)c, d, e, 0); case 304: return G(266, a, (s32)b, c, 0, 0, 0); case 306: return G(268, fd, b, c, 0, 0, 0); case 307: return G(269, fd, b, c, 0, 0, 0); case 439: return G(439, fd, b, c, d, 0, 0);
  case 305: { const char *p = path_fix(b); if (p == exe_path) { u32 n = len(p); if (n > d) n = d; return put(c, p, n) ? -14 : (long)n; } return G(267, fd, b, c, d, 0, 0); }
  case 309: case 414: { u64 m; if (c && ts_in(&t, c, nr == 414)) return -14; if (d) { if (get(&m, d, 8)) return -14; m &= ~NEVER; } r = G(271, a, b, c ? (long)&t : 0, d ? (long)&m : 0, 8, 0); if (c) ts_out(c, &t, nr == 414); return r; }
  case 311: if (b != 12) return -22; S->robust = a; return 0;   /* the kernel reads the 64-bit form only: kept, not told */
  case 320: case 412: { struct ts64 v[2]; int w = nr == 412; if (c && (ts_in(v, c, w) || ts_in(v + 1, c + (w ? 16 : 8), w))) return -14; return G(280, fd, b, c ? (long)v : 0, d, 0, 0); }
  case 322: SAME(283); case 325: case 411: { int w = nr == 411; struct ts64 i[2], o[2]; if (ts_in(i, c, w) || ts_in(i + 1, c + (w ? 16 : 8), w)) return -14; r = raw(286, a, b, (long)i, (long)o, 0, 0); if (!r && d) { ts_out(d, o, w); ts_out(d + (w ? 16 : 8), o + 1, w); } return r; }
  case 313: SAME(275); case 323: SAME(284); case 324: return G(285, fd, b, (s64)((u64)d << 32 | c), (s64)((u64)f << 32 | e), 0, 0); case 328: SAME(290); case 327: SAME(289); case 329: SAME(291); case 330: SAME(292); case 331: SAME(293);
  case 326: case 410: { int w = nr == 410; struct ts64 o[2]; r = raw(287, a, (long)o, 0, 0, 0, 0); if (!r) { ts_out(b, o, w); ts_out(b + (w ? 16 : 8), o + 1, w); } return r; }
  case 74: SAME(170); case 340: SAME(302); case 355: SAME(318); case 356: SAME(319); case 353: return G(316, fd, b, (s32)c, d, e, 0); case 377: SAME(326); case 383: return G(332, fd, (long)path_fix(b), c, d, e, 0);
  case 359: SAME(41); case 360: SAME(53); case 361: SAME(49); case 362: SAME(42); case 363: SAME(50); case 364: SAME(288); case 365: return sys_sockopt(0, fd, b, c, d, e); case 366: return sys_sockopt(1, fd, b, c, d, e);
  case 367: SAME(51); case 368: SAME(52); case 369: SAME(44); case 370: return sys_msg(1, fd, b, c); case 371: SAME(45); case 372: return sys_msg(0, fd, b, c); case 373: SAME(48);
  case 449: { if (d && ts_in(&t, d, 1)) return -14; return G(449, a, b, c, d ? (long)&t : 0, (s32)e, 0); }
  case 424: SAME(424); case 434: SAME(434); case 436: SAME(436); case 441: { u64 m; if (d && ts_in(&t, d, 1)) return -14; if (e) { if (get(&m, e, 8)) return -14; m &= ~NEVER; } return G(441, fd, b, c, d ? (long)&t : 0, e ? (long)&m : 0, 8); }
  case 141: case 244: case 384: case 386: case 435: return -38;
  }
  if (trace) { say("xlat: not translated: "); dec(nr); say("\n"); }
  return -38;
}
