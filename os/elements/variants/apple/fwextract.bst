# Apple Silicon per-machine read-only vendor firmware extractor (T462).
#
# Runs the full pure-MIT stdlib unit suite (including sealed APFS SHA-256
# verification and mandatory fail-closed negative cases) during the build,
# installs the isolated no-bytecode (-IB) entrypoint under
# /usr/libexec/rouge/variants/apple/, its modules under
# /usr/lib/rouge/variants/apple/fwextract/, and enables the privilege-separated
# systemd units in multi-user.target.wants (extraction runs as dedicated
# non-root user rouge-apple-fwextract, UID 852).
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 62ed2c99d015ac6262c8ba17d8c9e853fe8c0c08

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/python3.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/python3.bst

variables:
  strip-binaries: ''
  fwlibdir: '%{indep-libdir}/rouge/variants/apple/fwextract'
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/rouge-fwextract-apple'

config:
  build-commands:
  - python3 -I -B -m unittest discover -s hardware/apple/fwextract -p 'test_*.py' -v
  install-commands:
  - install -Dm755 hardware/apple/fwextract/rouge-apple-fwextract.py "%{install-root}%{libexecdir}/rouge/variants/apple/fwextract"
  - install -d "%{install-root}%{fwlibdir}"
  - install -Dm644 hardware/apple/fwextract/apfs.py "%{install-root}%{fwlibdir}/apfs.py"
  - install -Dm644 hardware/apple/fwextract/img4.py "%{install-root}%{fwlibdir}/img4.py"
  - install -Dm644 hardware/apple/fwextract/fwextract.py "%{install-root}%{fwlibdir}/fwextract.py"
  - install -Dm644 hardware/apple/fwextract/LICENSE "%{install-root}%{licensedir}/LICENSE"
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-apple-fwextract.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-apple-fwextract.service"
  - ln -s ../rouge-apple-fwextract-isp.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-apple-fwextract-isp.service"
  - ln -s ../rouge-apple-fwextract-als.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-apple-fwextract-als.service"
  - ln -s ../rouge-apple-wireless-load.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-apple-wireless-load.service"
  - |
    set -eu
    exe="%{install-root}%{libexecdir}/rouge/variants/apple/fwextract"
    [ -f "$exe" ]
    [ ! -L "$exe" ]
    python3 -I -B - "$exe" "%{install-root}%{fwlibdir}" <<'PY'
    import sys
    with open(sys.argv[1], "r", encoding="utf-8") as f:
        assert f.readline() == "#!/usr/bin/python3 -IB\n", "missing isolated no-bytecode python3 shebang"
    sys.path.insert(0, sys.argv[2])
    import apfs, img4, fwextract
    assert callable(fwextract.run_extraction)
    assert callable(fwextract.stage_als_calibration)
    PY
