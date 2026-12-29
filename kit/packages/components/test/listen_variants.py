"""TEMPORARY (T2644): puts one form of the question card in place, to be heard."""
import sys

PATH = "../desktop/apps/shell-questions/src/questionCard.tsx"
s = open(PATH).read()


def put(old, new):
    global s
    assert s.count(old) == 1, old
    s = s.replace(old, new)


HEARD = "const Heard = tiwi.text`\n  absolute\n  size-px\n  overflow-hidden\n  text-transparent\n`;\n\n// The switches scroll"
variant = sys.argv[1]
if variant == "inner":
    put(" aria-description={heard}", "")
    put('<Inside ref={inside} role="none">', '<Inside ref={inside} role="group" aria-label={title} aria-description={heard}>')
elif variant in ("bare", "line"):
    put(" aria-description={heard}", "")
if variant == "line":
    put("// The switches scroll", HEARD)
    put('<Title role="heading">', '<Heard>{heard}</Heard>\n        <Title role="heading" aria-hidden>')
    put('<Names role="group">', '<Names role="group" aria-hidden>')
    put("<RiskWarning risks={risks} isAlone={false} isInset />", '<Inside role="none" aria-hidden><RiskWarning risks={risks} isAlone={false} isInset /></Inside>')
open(PATH, "w").write(s)
