"""Trial only (T3192): builds the shell with each variant of useSystemMenu.ts, to /tmp/app-NAME.mjs."""
import os, shutil, subprocess

src = "../desktop/apps/shell-menubar/src/useSystemMenu.ts"
whole = open(src).read()


def sub(s, a, b):
    assert a in s, a
    return s.replace(a, b, 1)


read = sub(whole, '''  const work = useSystemValue(isOpen ? loginSession.unfinishedWork : undefined);''', '''  const [hasRead, setHasRead] = useState(false);
  const work = useSystemValue(isOpen || !hasRead ? loginSession.unfinishedWork : undefined);
  useEffect(() => {
    if (work.kind !== "unknown") setHasRead(true);
  }, [work.kind]);''')
nowait = sub(read, '''  const [hasRead, setHasRead] = useState(false);''', '''  const [hasRead, setHasRead] = useState(false);
  const [last, setLast] = useState<any>();''')
nowait = sub(nowait, '''    if (work.kind !== "unknown") setHasRead(true);
  }, [work.kind]);''', '''    if (work.kind !== "unknown") setHasRead(true);
    if (work.kind !== "unknown") setLast(work);
  }, [work]);''')
nowait = sub(nowait, '''  const isBusy = work.kind === "value" && (work.value.apps.length > 0 || work.value.hasOthers);''', '''  const told = work.kind === "unknown" && last ? last : work;
  const isBusy = told.kind === "value" && (told.value.apps.length > 0 || told.value.hasOthers);''')
nowait = sub(nowait, '''    isReady: work.kind !== "unknown" || isLate,''', '''    isReady: work.kind !== "unknown" || last !== undefined || isLate,''')
cli = os.path.abspath("packages/cli/node/cli.mjs")
for name, text in (("read", read), ("nowait", nowait), ("now", whole)):
    open(src, "w").write(text)
    subprocess.run(["node", cli, "build", "--entry", "src/main.tsx", "--css", "src/app.css", "--out", "dist/app.mjs"], cwd="../desktop/apps/shell", check=True, stdout=subprocess.DEVNULL)
    shutil.copy("../desktop/apps/shell/dist/app.mjs", f"/tmp/app-{name}.mjs")
