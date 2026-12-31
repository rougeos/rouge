# T2863, a trial only: writes what the list is told, and when, into the built sources.
import re

def patch(path, old, new):
    s = open(path).read()
    assert old in s, (path, old)
    open(path, "w").write(s.replace(old, new, 1))

menu = "packages/components/src/row-menu.ts"
say = 'process.stderr.write(`T2863 ${performance.now().toFixed(1)} '
patch(menu, "  const isFocused = kept.current || o.isFocused;\n", "  const isFocused = kept.current || o.isFocused;\n  " + say + "render open=${!!open} told=${o.isFocused} kept=${kept.current}\\n`);\n")
patch(menu, "void native.focusPlace(o.holder.current).then(() => {\n", "void native.focusPlace(o.holder.current).then((place) => {\n        " + say + "answer ${JSON.stringify(place)} kept=${kept.current}\\n`);\n")
table = "packages/components/src/table.tsx"
patch(table, "onFocusWithin={s.setFocused}", "onFocusWithin={(on: boolean) => { " + say + "within=${on}\\n`); s.setFocused(on); }}")
