# T2863, a trial only: writes what the list is told, and when, into the built sources.
import re

def patch(path, old, new):
    s = open(path).read()
    assert old in s, (path, old)
    open(path, "w").write(s.replace(old, new, 1))

menu = "packages/components/src/row-menu.ts"
table = "packages/components/src/table.tsx"
for path in (menu, table):
    s = open(path).read()
    at = s.index("\nimport ") + 1
    open(path, "w").write(s[:at] + 'import { appendFileSync } from "node:fs";\n' + s[at:])
say = 'appendFileSync("/tmp/t2863.log", `T2863 ${performance.now().toFixed(1)} '
patch(menu, "  const isFocused = kept.current || o.isFocused;\n", "  const isFocused = kept.current || o.isFocused;\n  " + say + "render open=${!!open} told=${o.isFocused} kept=${kept.current}\\n`);\n")
patch(menu, "void native.shownWith(o.holder.current).then(() => {\n", "void native.shownWith(o.holder.current).then(() => {\n        " + say + "answer shown kept=${kept.current}\\n`);\n")
table = "packages/components/src/table.tsx"
patch(table, "onFocusWithin={s.setFocused}", "onFocusWithin={(on: boolean) => { " + say + "within=${on}\\n`); s.setFocused(on); }}")

rec = "packages/react/src/reconciler.ts"
s = open(rec).read()
at = s.index("\nimport ") + 1
open(rec, "w").write(s[:at] + 'import { appendFileSync as t2863 } from "node:fs";\n' + s[at:])
log = 't2863("/tmp/t2863.log", `T2863 ${performance.now().toFixed(1)} '
patch(rec, 'ops.push(["pi", n.id, lastAsk]); scheduleFlush();', 'ops.push(["pi", n.id, lastAsk]); ' + log + 'sent pi ${n.id} ${lastAsk} host=${!!host}\\n`); scheduleFlush();')
patch(rec, '  if (m.t === "presentedin") {\n', '  if (m.t === "presentedin") {\n    ' + log + 'presentedin ${m.ask} ${m.shown}\\n`);\n')
