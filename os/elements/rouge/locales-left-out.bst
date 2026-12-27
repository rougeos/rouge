# Two languages' regions that freedesktop-sdk's locales lack (task T172;
# os/docs/computer-answers.md): Spanish in Ecuador and English in the
# Seychelles. Its components/locales.bst leaves out C.UTF-8, which another
# element of its makes, with a pattern that has no beginning: `C.UTF-8` is
# also the end of es_EC.UTF-8 and en_SC.UTF-8. Seen in 26.08.6;
# os/docs/upstream.md has the row.
#
# Compiled by the same command from the same C library's sources. Once
# freedesktop-sdk makes them itself the two overlap and the build stops:
# drop this element then.
# License texts: none. Compiled from the C library's own data, whose license texts are in the image with it.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/gzip.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - |
    mkdir -p "%{install-root}%{indep-libdir}/locale"
    for l in es_EC en_SC; do
      localedef --prefix="%{install-root}" --no-archive -i "$l" -f UTF-8 "$l.UTF-8"
      test "$(LOCPATH="%{install-root}%{indep-libdir}/locale" LC_ALL="$l.UTF-8" locale charmap)" = UTF-8
    done
