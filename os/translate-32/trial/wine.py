"""wine.py WORK TRANSLATOR: 32-bit Wine, a program of its own and a launcher for Windows, run by the kernel and
through the translator, in turn. Run as root. A trial, not for main."""
from common import *
WINE = {'WINEPREFIX': '/tmp/home/wine', 'WINEARCH': 'win32', 'WINEDLLOVERRIDES': 'mscoree,mshtml=', 'WINESERVER': '/usr/lib/wine/wineserver', 'WINEDEBUG': 'err+all,fixme-all', 'DISPLAY': ':7', 'LIBGL_ALWAYS_SOFTWARE': '1'}
def shown(who, turn, s, screen, name, command, limit, click, area):
    log = open(f'{work}/pictures/{name}-{who}.txt', 'w'); c0 = s.cpu(); before = screen.pieces()
    p = s.start(command, stdout=log, stderr=log, env=WINE); took = screen.settles(limit); screen.save(f'{name}-{who}-{turn}')
    changed = sum(a != b for a, b in zip(before, screen.pieces()))
    if took is None or changed < 100 or p.poll() is not None:
        print(f'{who}: {name}: NO RESULT, ended: {p.poll()}, changed {changed}\n' + open(log.name, errors='replace').read()[-1500:], flush=True)
    else:
        note(f'{name}: seconds until its picture stands', who, took); note(f'{name}: seconds of processor until then and 10 s after', who, s.cpu() - c0); note(f'{name}: memory with all of Wine, MB', who, s.memory())
        key('mousemove', *click, 'click', '1'); time.sleep(.8); note(f'{name}: a key until it stands on the screen, ms', who, typing(screen, area)); screen.save(f'{name}-{who}-{turn}-typed')
    subprocess.run(['pkill', '-KILL', '-f', name + '.exe']); time.sleep(1.5)
print(os.uname().release, open('/proc/cpuinfo').read().split('model name\t: ')[1].split('\n')[0], os.cpu_count(), 'processors', flush=True)
def wine(who, turn):
        screen = Screen(); home()
        with side(who) as s:
            t = time.monotonic(); p = s.start('/usr/lib/wine/wineserver -p; w32 wineboot -i', stdout=subprocess.DEVNULL, stderr=open(f'{work}/pictures/setup-{who}.txt', 'w'), env=WINE)
            try: p.wait(240)
            except subprocess.TimeoutExpired: print(who, 'NO RESULT: the first set-up runs out of time'); p.kill()
            else: note('Wine: its first set-up, s', who, time.monotonic() - t); print(who, 'set-up ended with', p.returncode, flush=True)
            shown(who, turn, s, screen, 'wordpad', 'exec w32 wordpad.exe', 60, ('300', '300'), (0, 100, 1280, 700))
            shown(who, turn, s, screen, 'itch', 'cd /opt/itch && exec w32 itch.exe --no-sandbox --disable-gpu', 90, ('640', '441'), FIELD)
        screen.close()
for turn in range(ROUNDS):
    for who in ('native', 'translated') if turn % 2 == 0 else ('translated', 'native'): attempt(wine, who, turn)
    print('round', turn + 1, 'done', flush=True)
table()
