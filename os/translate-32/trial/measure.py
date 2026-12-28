"""measure.py WORK TRANSLATOR: the same 32-bit programs run by the kernel and through the translator, in turn,
five times each. Run as root. A trial, not for main."""
import json, mmap, os, re, shutil, statistics, subprocess, sys, time
work, translator = sys.argv[1:3]; old = work + '/old'; here = os.path.dirname(os.path.abspath(__file__)); ROUNDS = 5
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
        return subprocess.Popen(['chroot', '--userspec=1000:1000', old, '/bin/bash', '-c', before + ' "$0"', command], preexec_fn=enter, env={'PATH': '/bin:/usr/bin', 'LANG': 'C', 'HOME': '/tmp/home', **more.pop('env', {})}, **more)
    def cpu(self): return int(re.search(r'usage_usec (\d+)', open(self.group + '/cpu.stat').read())[1]) / 1e6
    def memory(self):
        total = 0
        for pid in open(self.group + '/cgroup.procs').read().split():
            try: total += int(re.search(r'Pss:\s+(\d+)', open(f'/proc/{pid}/smaps_rollup').read())[1])
            except OSError: pass
        return total / 1024
results = {}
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
    def save(self, name): open(f'{work}/pictures/{name}.xwd', 'wb').write(self.m[:])
    def close(self): self.m.close(); self.x.terminate(); self.x.wait()
key = lambda *a: subprocess.run(['xdotool', *a], env={**os.environ, 'DISPLAY': ':7'}, check=True)
LOGO, FIELD = (460, 160, 820, 600), (425, 412, 855, 468)
os.makedirs(work + '/pictures', exist_ok=True)

def launcher(who, turn):
    screen = Screen()
    with side(who) as s:
        for start in ('first start', 'later start'):
            if start == 'first start': home()
            begin, c0 = time.monotonic(), s.cpu(); seen = []
            log = open(f'{work}/launcher-{who}.log', 'w')
            p = s.start('cd /opt/itch && exec ./itch --no-sandbox --disable-gpu', stdout=log, stderr=log, env={'DISPLAY': ':7'})
            while (now := time.monotonic() - begin) < 15:
                part = screen.part(*LOGO)
                if not seen or part != seen[-1][1]: seen.append((now, part))
                time.sleep(.005)
            if p.poll() is not None: print(f'{who}: the launcher ended with {p.returncode}'); print(open(log.name).read()[-1500:]); break
            note(f'launcher, {start}: seconds until its first screen stands', who, seen[-1][0]); note(f'launcher, {start}: seconds of processor in 15 s', who, s.cpu() - c0)
            note(f'launcher, {start}: memory, MB', who, s.memory()); screen.save(f'{who}-{turn}-{start.split()[0]}')
            if start == 'later start':
                key('mousemove', '640', '441', 'click', '1'); time.sleep(.6); took = []
                for _ in range(20):
                    before, t = screen.part(*FIELD), time.monotonic(); key('key', 'a')
                    while screen.part(*FIELD) == before and time.monotonic() - t < 2: time.sleep(.0005)
                    took.append((time.monotonic() - t) * 1e3); time.sleep(.13)
                note('launcher: a key until it stands on the screen, ms', who, statistics.median(took)); screen.save(f'{who}-{turn}-typed')
            open(s.group + '/cgroup.kill', 'w').write('1'); p.wait()
            while open(s.group + '/cgroup.procs').read().strip(): time.sleep(.01)
    screen.close()

def pages(who, turn):
    screen = Screen(); home()
    with side(who) as s:
        out = subprocess.run
        p = s.start('cd /opt/measure && exec ./itch --no-sandbox --disable-gpu', stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env={'DISPLAY': ':7'})
        try: text = p.communicate(timeout=90)[0].decode(errors='replace')
        except subprocess.TimeoutExpired: text = 'no result: out of time'
        told = re.search(r'MEASURED (.*)', text)
        if not told: print(f'{who}: NO RESULT\n{text[-1500:]}'); return screen.close()
        for name, label in (('calculate', 'Chromium: calculating, ms'), ('layout', 'Chromium: laying out 40 pages, ms'), ('talk', 'Chromium: 3,000 questions between its processes, ms'), ('files', 'Chromium: 4,000 small files, ms'), ('helpers', 'Chromium: 50 helper programs, ms'), ('frames', 'Chromium: pictures drawn in 3 s')):
            note(label, who, json.loads(told[1])[name])
    screen.close()

PROGRAMS = {
    'old program that calculates (xz packs 20 MB), s': 'xz -3 -c /tmp/data | sha256sum',
    'old program that asks the kernel much (tar and find over the tree, 5 times), s': 'for i in 1 2 3 4 5; do tar c /usr/share /etc /opt/itch/locales 2>/dev/null | cat >/dev/null; find / -xdev -printf "%s %u\\n" 2>/dev/null | cat >/dev/null; done',
    'a script that starts 500 programs, s': 'for i in $(seq 500); do /bin/true; done',
}
def programs(who, turn):
    home()
    for name, command in PROGRAMS.items():
        with side(who) as s:
            t = time.monotonic(); p = s.start(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT); text = p.communicate(timeout=300)[0]
            if p.returncode: print(f'{who}: {name}: ended with {p.returncode}: {text[-300:]}'); continue
            note(name, who, time.monotonic() - t); note(name + ' OUTPUT', who, text)

sh(f'cat {old}/opt/itch/itch | head -c 20000000 > {old}/tmp/data; chmod 644 {old}/tmp/data')
print(os.uname().release, open('/proc/cpuinfo').read().split('model name\t: ')[1].split('\n')[0], os.cpu_count(), 'processors', flush=True)
for turn in range(ROUNDS):
    for who in ('native', 'translated') if turn % 2 == 0 else ('translated', 'native'):
        for part in (programs, pages, launcher): part(who, turn)
    print('round', turn + 1, 'done', flush=True)
for name in list(results):
    if name.endswith(' OUTPUT'):
        sides = results.pop(name); same = len({x for v in sides.values() for x in v}) == 1; print('output', 'the same' if same else 'DIFFERENT', '-', name[:40])
print(f"\n{'median of each side (and its least and most)':<82}{'by the kernel':>26}{'translated':>26}   times")
bad = 0
for name, sides in results.items():
    a, b = sides.get('native', []), sides.get('translated', []); f = lambda v: f'{statistics.median(v):.2f} ({min(v):.2f}-{max(v):.2f})' if v else 'none'
    if len(a) != ROUNDS or len(b) != ROUNDS: bad += 1; print('NO RESULT IN SOME ROUNDS:', len(a), len(b), 'of', ROUNDS)
    print(f"{name:<82}{f(a):>26}{f(b):>26}   {statistics.median(b) / statistics.median(a):.2f}" if a and b else f'{name}: {f(a)} / {f(b)}')
sys.exit(bad != 0)
