#!/usr/bin/env python3
"""Each script is drawn in the image's own face for it (`image-fonts`; T371). The font probe
(tests/tools/font-probe) runs with the image's fonts and fontconfig files and nothing else, pulled
from the published dev image by digest (tests/ci/image_fonts.py), and names the face each line of
its page is drawn in at 400, 500 and 600, pixel for pixel.

- `image-fonts.page.<line>`: on the whole page, each line (Japanese, both Chinese, Korean, Arabic,
  Hebrew, Thai, Devanagari, emoji) is drawn in the face we intend (tests/tools/font-probe/lines.json)
  at every weight: the family's nearest face to the weight asked, as CSS matches. Thai's and
  Korean's are our own files (D232), given to the app as the launcher gives them; the others are the
  image's.
- `image-fonts.first.<line>`: the same for Arabic, Hebrew, Thai and Devanagari drawn alone, so that
  each script's fallback is the first the app loads (with the whole page, the emoji line loads the
  symbol families first).
- `image-fonts.language.<tag>`: in an app whose language is Japanese, Traditional Chinese or Korean
  from its start, Han characters with nothing beside them are drawn in that language's forms: the
  same pixels as beside kana, bopomofo or Hangul, and unlike the other two (T466). An app in
  English draws them in the Simplified Chinese ones, unlike all three (the REPORT line), so a
  language that is not passed on to the text engine fails all three.

What it guards: the renderer's fallback query asks fontconfig for sans-serif (our patch,
kit/patches/rune, "Text: the script fallback asks for sans-serif"). Without it, on the image,
Hebrew and Arabic are drawn in DejaVu Sans and Devanagari in FreeSans.
The fonts behind the code font are mono_fonts.py's (`image-fonts.mono.*`).
A REPORT line gives which regional forms Han takes with no language beside it, and the image read.

UNJUDGED, not PASS, when the image's fonts are not here (the workflow's pull failed, with its
reason; or, on the remote machine, nobody pulled them: `python3 tests/ci/image_fonts.py pull DIR`
then `unpack DIR`).
Linux, in the headless session (tests/lib/session.sh).
  python3 image_fonts.py"""
import json, os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
import mono_fonts  # noqa: E402

FONTS = os.path.join(KIT, "target", "image-fonts")
PROBE = os.path.join(KIT, "tests", "tools", "font-probe")
OUT = os.path.join(KIT, "tests", "results", "image-fonts")
FIRST = "ar,he,th,hi"
# An app's language, and the forms line (lines.json) whose Han characters are in its forms.
LANGUAGES = {"ja": "ja", "zh-Hant": "zh-TW", "ko": "ko"}


def fonts_conf(root, dir):
    """The image's fonts.conf, reading the fonts and the rules under `root` and nothing else."""
    conf = os.path.join(root, "etc", "fonts", "fonts.conf")
    s = open(conf).read()
    s = re.sub(r"<dir[^>]*>[^<]*</dir>", "", s)
    s = re.sub(r"<cachedir[^>]*>[^<]*</cachedir>", "", s)
    s = s.replace('<include ignore_missing="yes">conf.d</include>',
                  f'<include ignore_missing="yes">{root}/etc/fonts/conf.d</include>')
    s = s.replace("</fontconfig>", f"<dir>{root}/usr/share/fonts</dir><cachedir>{dir}/cache</cachedir></fontconfig>")
    path = os.path.join(dir, "fonts.conf")
    open(path, "w").write(s)
    return path


def probe(bundle, out, env, only=None, language=None):
    args = [sys.executable, os.path.join(PROBE, "probe.py"), "--bundle", bundle, "--out", out]
    if only:
        args += ["--only", only]
    if language:
        args += ["--language", language]
    p = subprocess.run(args, env=env, capture_output=True, text=True, timeout=600)
    path = os.path.join(out, "report.json")
    if not os.path.exists(path):
        return None, (p.stdout + p.stderr)[-1500:]
    return json.load(open(path)), open(os.path.join(out, "report.txt")).read()


def named(families):
    """The families of one collection, its name said once: `Noto Sans CJK JP = KR = SC`."""
    first, *rest = sorted(families)
    shared = first.rpartition(" ")[0] + " "
    return " = ".join([first, *(f.removeprefix(shared) for f in rest)])


def judge(prefix, report):
    by_line = {}
    for r in report["rows"]:
        by_line.setdefault(r["line"], []).append(r)
    for line, rows in by_line.items():
        faces = [named({f["family"] for f in r["drawn"]}) if r["drawn"] else None for r in rows]
        # Said once where it is one at every weight: a passing line is cut at 300 characters.
        is_one = len(set(faces)) == 1
        seen = {"in": faces[0]} if is_one else {}
        for r, face in zip(rows, faces):
            style = r["drawn"][0]["style"] if r["drawn"] else None
            seen[r["weight"]] = (style if is_one else f"{face} {style}", r.get("how"), r.get("is_intended"))
        ok = all(r["drawn"] and r.get("sure") and str(r.get("is_intended", "")).startswith("yes") for r in rows)
        check(f"image-fonts.{prefix}.{line}", ok, seen)


def main():
    missing = os.path.join(FONTS, "missing")
    if os.path.exists(missing):
        print(f"UNJUDGED image-fonts: {open(missing).read().strip()}", flush=True)
        return 0
    root = os.path.join(FONTS, "root")
    if not os.path.isdir(os.path.join(root, "etc", "fonts")):
        print("UNJUDGED image-fonts: the image's fonts are not here (tests/ci/image_fonts.py pull, then unpack)", flush=True)
        return 0
    digest = open(os.path.join(FONTS, "digest")).read().strip() if os.path.exists(os.path.join(FONTS, "digest")) else "unknown"

    app = os.path.join(KIT, "packages", "components", "test", "app")
    subprocess.run(["node", os.path.join(KIT, "packages", "cli", "node", "cli.mjs"), "build", "--entry", "fontProbe.tsx",
                    "--css", "app.css", "--out", "dist/fontProbe.mjs"], cwd=app, check=True, timeout=120, stdout=subprocess.DEVNULL)
    bundle = os.path.join(app, "dist", "fontProbe.mjs")
    work = tempfile.mkdtemp(prefix="image-fonts-")
    env = dict(os.environ, FONTCONFIG_FILE=fonts_conf(root, work))
    if "KIT_FONT_SCRIPTS" not in env:
        # Our own files for one script each (Thai and Korean; D232), as the launcher gives them to an app.
        get = ["node", os.path.join(KIT, "packages", "cli", "node", "fonts.mjs"), "get", "KIT_FONT_SCRIPTS"]
        env["KIT_FONT_SCRIPTS"] = subprocess.run(get, check=True, capture_output=True, text=True).stdout.strip()
    outside = [f for f in subprocess.run(["fc-list", "--format", "%{file}\n"], env=env, capture_output=True, text=True).stdout.split("\n")
               if f and not f.startswith(root)]
    if outside:
        check("image-fonts.only-the-image", False, outside[:5])
        return len(failures)

    report, text = probe(bundle, os.path.join(OUT, "page"), env)
    if report is None:
        check("image-fonts.page", False, text)
    else:
        judge("page", report)
        forms = [l for l in text.splitlines() if l.startswith("Han ")]
        print(f"REPORT image-fonts.han-forms: {forms[0]}; image {digest}", flush=True)
    report, text = probe(bundle, os.path.join(OUT, "first"), env, FIRST)
    if report is None:
        check("image-fonts.first", False, text)
    else:
        judge("first", report)
    for tag, key in LANGUAGES.items():
        report, text = probe(bundle, os.path.join(OUT, f"language-{tag}"), env, "forms", tag)
        forms = report and report["forms"]
        check(f"image-fonts.language.{tag}", bool(forms) and forms["same"] == [key] and len(forms["other"]) == 2, forms or text)
    mono_fonts.run(env, os.path.join(OUT, "mono"))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
