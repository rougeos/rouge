# T2418: builds kit-web's tests as they are and with changes, and runs rounds of each.
import json, os, re, shutil, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
LINE = os.path.join(ROOT, 'kit/crates/web/src/line')
TEST = 'line::ports::tests::what_waits_at_the_door_holds_nobody_up'
CPUS = os.cpu_count()

# (file, what is there once, what takes its place)
MARKS = [
    ('ports_tests.rs', '    meets(&app);\n    let app = Way::new().unwrap();\n    knocks_with_more(&app, me).0.unwrap();\n    app.shut();\n',
     '    meets(&app);\n    eprintln!("AFTER1 {}", start.elapsed().as_micros());\n    let app = Way::new().unwrap();\n    knocks_with_more(&app, me).0.unwrap();\n    app.shut();\n    eprintln!("AFTER2 {}", start.elapsed().as_micros());\n'),
    ('ports_tests.rs', 'libc::pid_t::MAX).0.is_err());\n', 'libc::pid_t::MAX).0.is_err());\n    eprintln!("AFTER3 {}", start.elapsed().as_micros());\n'),
]
# The test's thread is kept from running for a moment once a start has returned.
LATE = [('ports_tests.rs', '        });\n        (started, answer)\n',
         '        });\n        std::thread::sleep(Duration::from_millis(100));\n        (started, answer)\n')]
# The repair: the test lets go of the slow file while the message still holds it.
REPAIR = [('ports_tests.rs', '            at_the_door(&door, 77, &[(slow.name(), COPY_SEND)], 2)?;\n            Ok(pid)\n',
           '            at_the_door(&door, 77, &[(slow.name(), COPY_SEND)], 2)?;\n'
           '            // The message holds it from here on, so closing it falls to whoever gives up the door. Dropped after\n'
           '            // the start it was now and then this thread that closed it, when the door\'s own thread was quicker.\n'
           '            drop(slow);\n            Ok(pid)\n')]
# Faults in the code, which the repaired test has to see.
INLINE = [('closing.rs', '    Builder::new().name("kit-web-closes".into()).spawn(closes).ok();\n', '    closes();\n')]
ERRPATH = [('ports.rs', '        let (who, program) = who_is(pid).ok_or_else(|| io::Error::other("the program ended at once"))?;\n',
            '        let Some((who, program)) = who_is(pid) else {\n'
            '            // SAFETY: a port of ours, forgotten after.\n'
            '            unsafe { mach_port_mod_refs(me(), port.0, RIGHT_RECEIVE, -1) };\n'
            '            std::mem::forget(port);\n'
            '            return Err(io::Error::other("the program ended at once"));\n'
            '        };\n')]

ORIGINAL = {f: open(os.path.join(LINE, f)).read() for f in ('ports.rs', 'ports_tests.rs', 'closing.rs')}


def patched(edits):
    texts = dict(ORIGINAL)
    for f, old, new in edits:
        if texts[f].count(old) != 1:
            sys.exit(f'BROKEN: {f}: {texts[f].count(old)} places for {old!r}')
        texts[f] = texts[f].replace(old, new)
    return texts


def build(name, edits, bins):
    for f, text in patched(edits).items():
        open(os.path.join(LINE, f), 'w').write(text)
    t = time.time()
    done = subprocess.run(['cargo', 'test', '--locked', '-p', 'kit-web', '--lib', '--no-run', '--message-format=json-render-diagnostics'],
                          cwd=os.path.join(ROOT, 'kit'), stdout=subprocess.PIPE, text=True)
    for f, text in ORIGINAL.items():
        open(os.path.join(LINE, f), 'w').write(text)
    if done.returncode:
        sys.exit(f'BROKEN: {name} does not build')
    exe = [m['executable'] for m in map(json.loads, done.stdout.splitlines()) if m.get('reason') == 'compiler-artifact' and m.get('executable')]
    if len(exe) != 1:
        sys.exit(f'BROKEN: {name}: {len(exe)} test programs')
    bins[name] = shutil.copy(exe[0], os.path.join(bins['dir'], name))
    print(f'built {name} in {time.time() - t:.0f}s', flush=True)


def one(exe):
    t = time.time()
    p = subprocess.run([exe, TEST, '--exact', '--nocapture'], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=120)
    after = [int(v) / 1000 for v in re.findall(r'^AFTER\d (\d+)$', p.stdout, re.M)]
    ran = 'running 1 test' in p.stdout
    took = re.search(r'^([0-9.]+)(s|ms)$', p.stdout, re.M)
    return ran, p.returncode == 0, after, took.group(0) if took else None, time.time() - t, p.stdout


def rounds(name, exe, count, at_once):
    with ThreadPoolExecutor(at_once) as pool:
        first = one(exe)
        if not first[0] or len(first[2]) != 3:
            print(first[5])
            sys.exit(f'BROKEN: {name}: the first round did not run as expected')
        got = [first] + list(pool.map(one, [exe] * (count - 1)))
    if not all(r[0] for r in got):
        sys.exit(f'BROKEN: {name}: a round ran no test')
    red = [r for r in got if not r[1]]
    totals = sorted(r[2][-1] for r in got if r[2])
    print(f'ROUNDS {name}: {count} rounds, {at_once} at once, {len(red)} red; after the third start ms: median {totals[len(totals) // 2]:.1f}, '
          f'highest {totals[-1]:.1f}', flush=True)
    for r in red[:5]:
        print(f'  red: asserted {r[3]}; cumulative ms after each start: {r[2]}', flush=True)
    return red


def whole(exe, count):
    red, worst = 0, 0.0
    for i in range(count):
        t = time.time()
        p = subprocess.run([exe], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=300,
                           cwd=os.path.join(ROOT, 'kit/crates/web'))
        worst = max(worst, time.time() - t)
        summary = re.findall(r'^test result: .*$', p.stdout, re.M)
        if not summary:
            print(p.stdout[-4000:])
            sys.exit('BROKEN: the whole suite printed no result')
        if p.returncode:
            red += 1
            print(p.stdout[p.stdout.find('failures:'):][:3000])
        if i == 0:
            print(f'  first: {summary[-1]}', flush=True)
    print(f'ROUNDS whole suite, repaired: {count} rounds, {red} red, longest {worst:.1f}s', flush=True)
    return red


def main():
    bins = {'dir': tempfile.mkdtemp()}
    for name, edits in [('as-is', MARKS), ('as-is-late', MARKS + LATE), ('repaired', MARKS + REPAIR), ('repaired-late', MARKS + REPAIR + LATE),
                        ('repaired-closes-inline', MARKS + REPAIR + INLINE), ('repaired-error-path', MARKS + REPAIR + ERRPATH),
                        ('whole', REPAIR)]:
        build(name, edits, bins)
    failed = []

    def expect(what, is_so):
        print(('pass ' if is_so else 'FAILED ') + what, flush=True)
        if not is_so:
            failed.append(what)

    rounds('as-is, quiet machine', bins['as-is'], 30, 1)
    work = [subprocess.Popen(['yes'], stdout=subprocess.DEVNULL) for _ in range(CPUS)]
    try:
        print(f'other work from here on: {CPUS} busy processes on {CPUS} processors', flush=True)
        rounds('as-is', bins['as-is'], 3000, CPUS)
        red = rounds('as-is, test thread late', bins['as-is-late'], 10, 1)
        expect('the old test with its thread late is red in all 10', len(red) == 10)
        expect('and the ten seconds are in the third start alone', all(len(r[2]) == 3 and r[2][1] < 5000 and r[2][2] >= 9000 for r in red))
        expect('the repaired test holds in 3000', not rounds('repaired', bins['repaired'], 3000, CPUS))
        expect('the repaired test holds with its thread late', not rounds('repaired, test thread late', bins['repaired-late'], 30, 1))
        for name in ('repaired-closes-inline', 'repaired-error-path'):
            red = rounds(name, bins[name], 5, 1)
            expect(f'{name}: red in all 5, at ten seconds or more', len(red) == 5 and all(r[3] and r[3][-2] != 'm' and float(r[3][:-1]) >= 9.5 for r in red))
        expect('the whole suite holds in 40', not whole(bins['whole'], 40))
    finally:
        for w in work:
            w.kill()
            w.wait()
    print(f'FAIL: {len(failed)} failed' if failed else 'PASS: 0 failed')
    sys.exit(1 if failed else 0)


if __name__ == '__main__':
    main()
