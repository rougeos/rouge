"""What both trials share: the two sides, a screen that can be read, and the table. Not for main."""
import json, mmap, os, re, shutil, statistics, subprocess, sys, time
work, translator = sys.argv[1:3]; old = work + '/old'; here = os.path.dirname(os.path.abspath(__file__)); ROUNDS = int(os.environ.get('ROUNDS', 5))
registration = open(here + '/../registration').read().replace('@TRANSLATOR@', translator).rstrip('\n')
binfmt = '/proc/sys/fs/binfmt_misc/'
sh = lambda c: subprocess.run(c, shell=True, check=True)
for a, b in (('proc', 'proc'), ('/dev', 'dev'), ('/dev/shm', 'dev/shm'), ('/dev/pts', 'dev/pts')):
    if not os.path.ismount(f'{old}/{b}'): sh(f'mount -t proc p {old}/proc' if a == 'proc' else f'mount --bind {a} {old}/{b}')
if not os.path.ismount(old + '/tmp'): sh(f'mount -t tmpfs t {old}/tmp')
os.chmod(old + '/tmp', 0o1777)
class side:
    """The kernel runs 32-bit programs, or the translator does and the kernel would end whoever asks it."""
    def __init__(self, who): self.who = who
    def __enter__(self):
        if self.who == 'translated': open(binfmt + 'register', 'w').write(registration)
        self.group = f'/sys/fs/cgroup/trial-{self.who}'; os.makedirs(self.group, exist_ok=True); return self
    def __exit__(self, *_):
        open(self.group + '/cgroup.kill', 'w').write('1')
        while open(self.group + '/cgroup.procs').read().strip(): time.sleep(.01)
        os.rmdir(self.group)
        if self.who == 'translated': open(binfmt + 'rouge-translate-32', 'w').write('-1')
    def start(self, command, **more):
        before = 'exec /bin/refuse32 /bin/bash -c' if self.who == 'translated' else 'exec /bin/bash -c'
        def enter(): open(self.group + '/cgroup.procs', 'w').write(str(os.getpid()))
        return subprocess.Popen(['/usr/sbin/chroot', '--userspec=1000:1000', old, '/bin/bash', '-c', before + ' "$0"', command], preexec_fn=enter, env={'PATH': '/bin:/usr/bin:/usr/sbin', 'LANG': 'C', 'HOME': '/tmp/home', **more.pop('env', {})}, **more)
    def split(self): return [int(re.search(k + r'_usec (\d+)', open(self.group + '/cpu.stat').read())[1]) / 1e6 for k in ('user', 'system')]
    def cpu(self): return int(re.search(r'usage_usec (\d+)', open(self.group + '/cpu.stat').read())[1]) / 1e6
    def memory(self):
        total = 0
        for pid in open(self.group + '/cgroup.procs').read().split():
            try: total += int(re.search(r'Pss:\s+(\d+)', open(f'/proc/{pid}/smaps_rollup').read())[1])
            except OSError: pass
        return total / 1024
def attempt(part, *a):
    """A step that fails says so and has no result; the others go on."""
    try: part(*a)
    except Exception:
        import traceback; no_result(f'{part.__name__} {a[0]}'); traceback.print_exc(file=sys.stdout); sys.stdout.flush(); subprocess.run(['pkill', 'Xvfb']); time.sleep(1)
        try: open(binfmt + 'rouge-translate-32', 'w').write('-1')
        except OSError: pass
results, missing = {}, []
def no_result(what, why=''): missing.append(what); print('NO RESULT:', what, why, flush=True)
def note(what, who, value): results.setdefault(what, {}).setdefault(who, []).append(value)
def home(): shutil.rmtree(old + '/tmp/home', ignore_errors=True); os.mkdir(old + '/tmp/home'); os.chown(old + '/tmp/home', 1000, 1000)

class Screen:
    W, H = 1280, 800
    def __init__(self):
        shutil.rmtree('/tmp/screen', ignore_errors=True); os.mkdir('/tmp/screen'); os.makedirs(old + '/tmp/.X11-unix', exist_ok=True)
        self.x = subprocess.Popen(['Xvfb', ':7', '-screen', '0', '1280x800x24', '-nolisten', 'tcp', '-listen', 'local', '-ac', '-fbdir', '/tmp/screen'], stderr=subprocess.DEVNULL)
        while not os.path.exists('/tmp/.X11-unix/X7'): time.sleep(.01)
        time.sleep(.5); f = open('/tmp/screen/Xvfb_screen0', 'rb'); self.m = mmap.mmap(f.fileno(), 0, prot=mmap.PROT_READ)
        head = [int.from_bytes(self.m[4 * i:4 * i + 4], 'big') for i in range(25)]; self.begin, self.line = head[0] + 12 * head[19], head[12]
        if not os.path.ismount(old + '/tmp/.X11-unix'): sh(f'mount --bind /tmp/.X11-unix {old}/tmp/.X11-unix')
    def part(self, x0, y0, x1, y1): return b''.join(self.m[self.begin + y * self.line + 4 * x0:self.begin + y * self.line + 4 * x1] for y in range(y0, y1, 2))
    def pieces(self): return [self.m[at:at + 320] for y in range(0, self.H, 4) for at in range(self.begin + y * self.line, self.begin + y * self.line + 4 * self.W, 320)]
    def settles(self, limit, quiet=10):
        """The seconds until nothing larger than a cursor changes any more; None when it stays empty."""
        begin = time.monotonic(); before = empty = self.pieces(); last = None
        while (now := time.monotonic() - begin) < limit and not (last and now - last > quiet):
            time.sleep(.02); after = self.pieces()
            if sum(a != b for a, b in zip(before, after)) > 40: last = now
            before = after
        return last
    def save(self, name): open(f'{work}/pictures/{name}.xwd', 'wb').write(self.m[:])
    def close(self): self.m.close(); self.x.terminate(); self.x.wait()
key = lambda *a: subprocess.run(['xdotool', *a], env={**os.environ, 'DISPLAY': ':7'}, check=True)
LOGO, FIELD = (460, 160, 820, 600), (425, 412, 855, 468)
def typing(screen, area):
    """The median milliseconds from a key to the screen."""
    took = []
    for _ in range(20):
        before, t = screen.part(*area), time.monotonic(); key('key', 'a')
        while screen.part(*area) == before and time.monotonic() - t < 2: time.sleep(.0005)
        took.append((time.monotonic() - t) * 1e3); time.sleep(.13)
    return statistics.median(took)
os.makedirs(work + '/pictures', exist_ok=True)


def table():
    """The end of a trial: a side that lacks a result makes it red."""
    for name in list(results):
        if name.endswith(' OUTPUT'):
            sides = results.pop(name); same = len({x for v in sides.values() for x in v}) == 1; print('output', 'the same' if same else 'DIFFERENT', '-', name[:40])
    print(f"\n{'median of each side (and its least and most)':<82}{'by the kernel':>26}{'translated':>26}   times")
    for name, sides in results.items():
        a, b = sides.get('native', []), sides.get('translated', []); f = lambda v: f'{statistics.median(v):.2f} ({min(v):.2f}-{max(v):.2f})' if v else 'none'
        if len(a) != ROUNDS or len(b) != ROUNDS: no_result(name, f'in some rounds: {len(a)} and {len(b)} of {ROUNDS}')
        print(f"{name:<82}{f(a):>26}{f(b):>26}   {statistics.median(b) / statistics.median(a):.2f}" if a and b else f'{name}: {f(a)} / {f(b)}')
    print(len(missing), 'without a result'); sys.exit(1 if missing or not results else 0)
