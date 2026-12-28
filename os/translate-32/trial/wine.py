"""wine.py WORK TRANSLATOR: 32-bit Wine, a program of its own and a launcher for Windows, run by the kernel and
through the translator, in turn. Run as root. A trial, not for main."""
from common import *
WINE = {'WINEPREFIX': '/tmp/home/wine', 'WINEARCH': 'win32', 'WINEDLLOVERRIDES': 'mscoree,mshtml=', 'WINESERVER': '/usr/lib/wine/wineserver', 'WINEDEBUG': 'err+all,fixme-all', 'DISPLAY': ':7', 'LIBGL_ALWAYS_SOFTWARE': '1'}
def shown(who, turn, s, screen, name, command, limit, click, area):
    log = open(f'{work}/pictures/{name}-{who}.txt', 'w'); c0 = s.cpu(); before = screen.pieces()
    p = s.start(command, stdout=log, stderr=log, env=WINE); took = screen.settles(limit); screen.save(f'{name}-{who}-{turn}')
    changed = sum(a != b for a, b in zip(before, screen.pieces()))
    if took is None or changed < 100 or p.poll() is not None:
        no_result(f'{name} {who}', f'ended: {p.poll()}, changed {changed}\n' + open(log.name, errors='replace').read()[-2500:])
    else:
        note(f'{name}: seconds until its picture stands', who, took); note(f'{name}: seconds of processor until then and 10 s after', who, s.cpu() - c0); note(f'{name}: memory with all of Wine, MB', who, s.memory())
        key('mousemove', *click, 'click', '1'); time.sleep(.8); note(f'{name}: a key until it stands on the screen, ms', who, typing(screen, area)); screen.save(f'{name}-{who}-{turn}-typed')
    subprocess.run(['pkill', '-KILL', '-f', name + '.exe']); time.sleep(1.5)
print(os.uname().release, open('/proc/cpuinfo').read().split('model name\t: ')[1].split('\n')[0], os.cpu_count(), 'processors', flush=True)
def wine(who, turn):
        screen = Screen(); home()
        # Debian's own libraries for Windows look for zlib here before Wine's set-up has made the folder.
        sh(f'mkdir -p {old}/tmp/home/wine/drive_c/windows/system32; cp {old}/opt/zlib1.dll {old}/tmp/home/wine/drive_c/windows/system32/; chown -R 1000:1000 {old}/tmp/home')
        with side(who) as s:
            t = time.monotonic(); p = s.start('/usr/lib/wine/wineserver -p; $(cat /opt/loader) wineboot -i', stdout=subprocess.DEVNULL, stderr=open(f'{work}/pictures/setup-{who}.txt', 'w'), env=WINE)
            try: p.wait(240)
            except subprocess.TimeoutExpired: no_result(f'set-up {who}', 'out of time'); return screen.close()
            if p.returncode: no_result(f'set-up {who}', open(f'{work}/pictures/setup-{who}.txt', errors='replace').read()[-2500:]); return screen.close()
            note('Wine: its first set-up, s', who, time.monotonic() - t)
            shown(who, turn, s, screen, 'wordpad', 'exec $(cat /opt/loader) wordpad.exe', 60, ('300', '300'), (0, 100, 1280, 700))
            shown(who, turn, s, screen, 'itch', 'cd /opt/itch && exec $(cat /opt/loader) itch.exe --no-sandbox --disable-gpu', 90, ('640', '441'), FIELD)
        screen.close()
for turn in range(ROUNDS):
    for who in ('native', 'translated') if turn % 2 == 0 else ('translated', 'native'): attempt(wine, who, turn)
    print('round', turn + 1, 'done', flush=True)
table()
