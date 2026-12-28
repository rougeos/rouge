# Fetches every source the builds need, before any build; records a hash of each.
import hashlib, os, re, shutil, subprocess, sys, tarfile
W, way = sys.argv[1], sys.argv[2]
src, pkgs = W + "/src", W + "/pkgs"
os.makedirs(src, exist_ok=True); os.makedirs(pkgs, exist_ok=True)
WANT = {"ghostty", "translate_c", "aro", "highway", "wuffs", "uucode"}

def get(name, url, dest, expect=None):
    f = f"{src}/{name}-{hashlib.sha256(url.encode()).hexdigest()[:8]}"
    subprocess.run(["curl", "-fsSL", "--retry", "8", "--retry-all-errors", "--retry-delay", "15", "-o", f, url], check=True)
    h = hashlib.sha256(open(f, "rb").read()).hexdigest()
    print(f"{name} {os.path.getsize(f)} sha256:{h} {url}", flush=True)
    open(W + "/out/fetched", "a").write(f"{name} {os.path.getsize(f)} sha256:{h} {url}\n")
    assert expect in (None, h), "hash differs"
    tmp = dest + ".tmp"; shutil.rmtree(tmp, ignore_errors=True); os.makedirs(tmp)
    subprocess.run(["tar", "-xf", f, "-C", tmp], check=True)
    top = os.listdir(tmp)
    inner = f"{tmp}/{top[0]}" if len(top) == 1 and os.path.isdir(f"{tmp}/{top[0]}") else tmp
    os.rename(inner, dest); shutil.rmtree(tmp, ignore_errors=True)

def url_of(u):
    m = re.match(r"git\+(https://[^?#]+?)(?:\?[^#]*)?#([0-9a-f]+)$", u)
    return f"{m[1]}/archive/{m[2]}.tar.gz" if m else u

def walk(d, seen):
    z = d + "/build.zig.zon"
    if d in seen or not os.path.exists(z): return
    seen.add(d)
    text = re.sub(r"(?m)^\s*//.*$", "", open(z).read())
    for name, body in re.findall(r"\.([A-Za-z_0-9]+)\s*=\s*\.\{([^{}]*)\}", text):
        p = re.search(r'\.path\s*=\s*"([^"]+)"', body)
        u = re.search(r'\.url\s*=\s*"([^"]+)"', body)
        h = re.search(r'\.hash\s*=\s*"([^"]+)"', body)
        if p: walk(os.path.normpath(f"{d}/{p[1]}"), seen)
        elif u and h and name in WANT:
            if not os.path.exists(f"{pkgs}/{h[1]}"):
                get(name, url_of(u[1]), f"{pkgs}/{h[1]}")
                print("  package", h[1])
            walk(f"{pkgs}/{h[1]}", seen)

get("zig", "https://ziglang.org/download/0.17.0/zig-0.17.0.tar.xz", src + "/zig", "b6c7f1728f043700d6529bac980800792f824256a9d2f1839b3d62beed0b8abd")
get("zmx", "https://github.com/neurosnap/zmx/archive/refs/tags/v1.0.2.tar.gz", src + "/zmx")
walk(src + "/zmx", set())
if way == "b":
    get("llvm", "https://github.com/llvm/llvm-project/releases/download/llvmorg-22.1.8/llvm-project-22.1.8.src.tar.xz", src + "/llvm")
