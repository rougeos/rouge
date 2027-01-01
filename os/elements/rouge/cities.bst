# The towns that Settings and the setup pick from with no network, when a
# person keeps location services off (D467, task T2948): one text file,
# /usr/share/rouge-cities/cities.tsv (os/docs/cities.md). The list is kept in
# the repository, made by os/tools/cities-make from GeoNames, whose dump files
# change each day under one address and so cannot be a source here. Checked
# here, its zones against the image's own tzdata. TEST/dev image only for now
# (oci/test/stack.bst), with Settings.
kind: manual

sources:
- kind: local
  path: files/cities

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/tzdata.bst

variables:
  strip-binaries: ''
  licensedir: '%{datadir}/licenses/rouge-cities'

config:
  install-commands:
  - |
    set -eu
    python3 -I check cities.tsv.xz /usr/share/zoneinfo
    install -d "%{install-root}%{datadir}/rouge-cities"
    python3 -I -c 'import lzma, sys; open(sys.argv[2], "wb").write(lzma.open(sys.argv[1]).read())' \
      cities.tsv.xz "%{install-root}%{datadir}/rouge-cities/cities.tsv"
    chmod 644 "%{install-root}%{datadir}/rouge-cities/cities.tsv"
    install -Dm644 -t "%{install-root}%{licensedir}" NOTICE CC-BY-4.0.txt
