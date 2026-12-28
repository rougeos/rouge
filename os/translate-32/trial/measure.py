"""measure.py WORK TRANSLATOR: a launcher, Chromium at a launcher's work and old programs, 32 bits all of them,
run by the kernel and through the translator, in turn, five times each. Run as root. A trial, not for main."""
from common import *

def launcher(who, turn):
    screen = Screen()
    with side(who) as s:
        for start in ('first start', 'later start'):
            if start == 'first start': home()
            begin, c0 = time.monotonic(), s.cpu(); seen = []; blank = screen.pieces()
            log = open(f'{work}/launcher-{who}.log', 'w')
            p = s.start('cd /opt/itch && exec ./itch --no-sandbox --disable-gpu', stdout=log, stderr=log, env={'DISPLAY': ':7'})
            while (now := time.monotonic() - begin) < 15:
                part = screen.part(*LOGO)
                if not seen or part != seen[-1][1]: seen.append((now, part))
                time.sleep(.005)
            if p.poll() is not None or sum(x != y for x, y in zip(blank, screen.pieces())) < 100: no_result(f'launcher {who}, {start}', f'ended: {p.poll()}, last change after {seen[-1][0]:.2f} s'); print(open(log.name).read()[-1500:]); break
            note(f'launcher, {start}: seconds until its first screen stands', who, seen[-1][0]); note(f'launcher, {start}: seconds of processor in 15 s', who, s.cpu() - c0)
            note(f'launcher, {start}: memory, MB', who, s.memory()); screen.save(f'{who}-{turn}-{start.split()[0]}')
            if start == 'later start':
                key('mousemove', '640', '441', 'click', '1'); time.sleep(.6)
                note('launcher: a key until it stands on the screen, ms', who, typing(screen, FIELD)); screen.save(f'{who}-{turn}-typed')
            # Ended as a person ends it: after a kill the next start showed nothing now and then, on both sides.
            p.terminate()
            try: note(f'launcher, {start}: ended in order', who, float(p.wait(8) is not None))
            except subprocess.TimeoutExpired: no_result(f'launcher {who}, {start}', 'does not end when asked')
            open(s.group + '/cgroup.kill', 'w').write('1'); p.wait(); time.sleep(.5)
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
        if not told: no_result(f'pages {who}', text[-1500:]); return screen.close()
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
            if p.returncode: no_result(f'{name} {who}', f'ended with {p.returncode}: {text[-300:]}'); continue
            note(name, who, time.monotonic() - t); note(name + ' OUTPUT', who, text)

def calculating(who, turn):
    home()
    for name, command in (('packing 20 MB with xz', 'xz -3 -c /tmp/data > /dev/null'), ('the sum of 100 MB', 'cat /tmp/data /tmp/data /tmp/data /tmp/data /tmp/data | sha256sum')):
        with side(who) as s:
            t = time.monotonic(); p = s.start(command, stdout=subprocess.DEVNULL); p.wait(120); took = time.monotonic() - t; user, system = s.split()
            if p.returncode: no_result(f'{name} {who}'); continue
            note(name + ', s', who, took); note(name + ': in the program, s', who, user); note(name + ': in the kernel, s', who, system)

def linux_game(who, turn): game(who, turn, 'Linux', 'exec /usr/games/openttd', {})

empty = {'native': 0, 'translated': 0}
def starts(who, turn):
    """How often the launcher comes up at all: ten first starts, each until something stands on the screen."""
    for i in range(10):
        screen = Screen(); home(); blank = screen.pieces()
        with side(who) as s:
            p = s.start('cd /opt/itch && exec ./itch --no-sandbox --disable-gpu', stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env={'DISPLAY': ':7'}); t = time.monotonic()
            while time.monotonic() - t < 8 and sum(a != b for a, b in zip(blank, screen.pieces())) < 100: time.sleep(.05)
            if time.monotonic() - t >= 8:
                empty[who] += 1; seen = subprocess.run("for w in $(xdotool search --name .); do xdotool getwindowname $w; xdotool getwindowgeometry $w; done; xdotool search --onlyvisible --name . | wc -l", shell=True, capture_output=True, text=True, env={**os.environ, 'DISPLAY': ':7'}).stdout
                print(f'{who}: nothing shown, still running: {p.poll() is None}; its windows: {seen!r}'[:700], flush=True)
        screen.close()
    print(f'{who}: {empty[who]} of {10 * (turn + 1)} starts showed nothing', flush=True)

sh(f'cat {old}/opt/itch/itch | head -c 20000000 > {old}/tmp/data; chmod 644 {old}/tmp/data')
print(os.uname().release, open('/proc/cpuinfo').read().split('model name\t: ')[1].split('\n')[0], os.cpu_count(), 'processors', flush=True)
for turn in range(ROUNDS):
    for who in ('native', 'translated') if turn % 2 == 0 else ('translated', 'native'):
        for part in [globals()[n] for n in os.environ.get('PARTS', 'programs,pages,launcher,calculating').split(',')]: attempt(part, who, turn)
    print('round', turn + 1, 'done', flush=True)
table()
