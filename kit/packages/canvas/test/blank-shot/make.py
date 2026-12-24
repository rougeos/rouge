"""Writes trial.mjs: the picture tool's own code, with timed shots after `idle` in place of its two."""
import pathlib, sys
here = pathlib.Path(__file__).resolve().parent
kit = here.parents[3]
s = (kit / "packages/canvas/node/snapshot.mjs").read_text()
def put(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old)
    s = s.replace(old, new)
put('const KIT = resolve(here, "../../..");', f'const KIT = {str(kit)!r};')
put('from "./discover.mjs"', f'from "{kit}/packages/canvas/node/discover.mjs"')
put('''        const file = `${name}.${mode}.png`;
        await call(sock, { op: "snapshot", path: join(out, file), id: "canvas-frame" });
''', '''        const file = `${name}.${mode}.0.png`;
        const t = performance.now();
        const sizes = [];
        // Back to back: the picture tool's first shot, then more for 1.2 s.
        for (let n = 0; n < 12 && performance.now() - t < 1200; n++) {
          const path = join(out, `${name}.${mode}.${n}.png`);
          // Nothing is asked between `idle` and the first shot, as in the tool: a question there may close the gap.
          const before = n ? await call(sock, { op: "frames" }) : "not asked";
          const from = performance.now();
          await call(sock, { op: "snapshot", path, id: "canvas-frame" });
          sizes.push(`#${n} ${from.toFixed(0)}..${performance.now().toFixed(0)} ${Math.round(statSync(path).size / 1024)}K frames ${JSON.stringify(before)}`);
        }
        console.log(`${name} ${mode} idle at ${t.toFixed(0)}\\n  ${sizes.join("\\n  ")}`);
''')
put('import { existsSync, ', 'import { statSync, existsSync, ')
put('app.stderr.on("data", (d) => { appLog += d; });', 'app.stderr.on("data", (d) => { appLog += d; for (const l of String(d).trimEnd().split("\\n")) console.log(`    app ${performance.now().toFixed(0)} ${l}`); });')
s += '''
const [folder, out, scale] = process.argv.slice(2);
await snapshot({ folders: [resolve(folder)], out: resolve(out), scale: Number(scale) });
'''
pathlib.Path(sys.argv[1]).write_text(s)
