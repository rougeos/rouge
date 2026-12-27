# Apple Silicon Stage-2 UEFI boot bundle and T261 ESP manifest (T261, T1874).
#
# Assembles /usr/lib/rouge/variants/apple/esp/bundle.bin deterministically from:
#   1. aura Stage-2 raw image (variants/apple/aura-stage2.bst),
#   2. sorted Apple Silicon Mac DTBs (t60*.dtb, t81*.dtb) from variants/apple/kernel.bst,
#   3. gzip-compressed U-Boot payload (variants/apple/u-boot.bst),
# generates manifest.toml with exact byte size and SHA-256 digest, installs the
# combined license texts under /usr/share/licenses/rouge-esp-bundle-apple/, and
# pulls in rouge/esp-pieces.bst so updates and rollbacks keep the ESP in step.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/python3.bst
- variants/apple/aura-stage2.bst
- variants/apple/kernel.bst
- variants/apple/u-boot.bst

depends:
- rouge/esp-pieces.bst

variables:
  strip-binaries: ''
  espdir: '%{indep-libdir}/rouge/variants/apple/esp'
  licensedir: '%{datadir}/licenses/rouge-esp-bundle-apple'

config:
  install-commands:
  - |
    set -eu
    python3 -I -B - "%{install-root}%{espdir}" <<'PY'
    import glob
    import hashlib
    import os
    import struct
    import sys

    out_dir = sys.argv[1]
    os.makedirs(out_dir, exist_ok=True)

    aura_path = "/usr/lib/rouge-boot/apple/aura-stage2.bin"
    uboot_path = "/usr/lib/rouge-boot/apple/u-boot-nodtb.bin.gz"

    aura = open(aura_path, "rb").read()
    assert aura.endswith(b"STACKBOT"), "aura-stage2.bin missing STACKBOT trailer"
    assert b"AURORA-S1-CFG01\x00" not in aura, "aura-stage2.bin unexpectedly contains stage-1 config block"

    dtb_dirs = sorted(glob.glob("/usr/lib/modules/*-rouge-apple/dtbs/apple"))
    assert len(dtb_dirs) == 1, f"expected 1 apple dtb dir, found {dtb_dirs}"
    dtb_paths = sorted(
        p for p in glob.glob(os.path.join(dtb_dirs[0], "*.dtb"))
        if os.path.basename(p).startswith(("t60", "t81"))
    )
    assert len(dtb_paths) >= 10, f"unexpectedly few Apple Silicon DTBs: {len(dtb_paths)}"

    uboot = open(uboot_path, "rb").read()
    assert uboot[:2] == b"\x1f\x8b", "u-boot-nodtb.bin.gz missing gzip header"

    bundle_path = os.path.join(out_dir, "bundle.bin")
    h = hashlib.sha256()
    total = 0
    with open(bundle_path, "wb") as out:
        out.write(aura)
        h.update(aura)
        total += len(aura)
        for p in dtb_paths:
            raw = open(p, "rb").read()
            assert len(raw) >= 8, f"DTB too short: {p}"
            magic, fdt_size = struct.unpack(">II", raw[:8])
            assert magic == 0xd00dfeed, f"bad FDT magic in {p}: {magic:#x}"
            assert fdt_size == len(raw), f"FDT totalsize mismatch in {p}: {fdt_size} != {len(raw)}"
            out.write(raw)
            h.update(raw)
            total += len(raw)
        out.write(uboot)
        h.update(uboot)
        total += len(uboot)

    max_bundle = 32 * 1024 * 1024
    assert 0 < total <= max_bundle, f"bundle.bin size {total} exceeds 32 MiB T261 cap"
    os.chmod(bundle_path, 0o644)

    digest = h.hexdigest()
    manifest = (
        "format = 1\n"
        "\n"
        "[[piece]]\n"
        'class = "bundle"\n'
        'folder = "m1n1"\n'
        'file = "bundle.bin"\n'
        f"size = {total}\n"
        f'sha256 = "{digest}"\n'
    )
    manifest_path = os.path.join(out_dir, "manifest.toml")
    with open(manifest_path, "w", encoding="utf-8", newline="\n") as mf:
        mf.write(manifest)
    os.chmod(manifest_path, 0o644)
    print(f"apple esp-bundle: {len(dtb_paths)} DTBs, {total} bytes ({total / (1024 * 1024):.2f} MiB), sha256={digest}")
    PY
  - |
    set -eu
    install -d "%{install-root}%{licensedir}"
    cp -a "%{licensedir}/aura" "%{licensedir}/u-boot" "%{install-root}%{licensedir}/"
