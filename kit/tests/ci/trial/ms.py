import json, re, sys
for l in sys.stdin:
    ats = [int(x) for x in re.findall(r'"what": "render", "size": (?:null|\[[^]]*\]), "scale": \d+, "at": (\d+)', l)]
    sized = re.search(r'"render", "size": \[[^]]*\], "scale": \d+, "at": (\d+)', l)
    print("  ", l.split(":")[0], "first render to sized:", int(sized.group(1)) - ats[0], "ms;", re.findall(r'what\\":\\"([a-z-]+)\\",\\"ms\\":([0-9.]+)', l))
