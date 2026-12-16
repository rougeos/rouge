#!/bin/bash
# Run in the macOS test VM: installs the toolchains under ~/rouge-test and builds the Rune demo,
# the AppKit reference, the React demo on Rune and the Native Shell demo. Times go to
# ~/rouge-test/logs/times.txt. Each step is skipped when its output exists.
set -uo pipefail
. "$HOME/rouge-test/dev/vm-env.sh"
L="$T/logs"; times="$L/times.txt"
step() { local name=$1; shift; local s=$(date +%s); echo "== $name start $(date +%T)" | tee -a "$times";
  "$@" > "$L/$name.log" 2>&1; local rc=$?; echo "== $name rc=$rc $(( $(date +%s) - s )) s" | tee -a "$times"; return $rc; }

# timeout(1) is not on macOS; the spike scripts call it.
cat > "$T/bin/timeout" <<'EOF'
#!/bin/sh
s=$1; shift; exec /usr/bin/perl -e 'alarm shift; exec @ARGV or die "exec: $!"' "$s" "$@"
EOF
chmod +x "$T/bin/timeout"

tools() {
  set -e
  mkdir -p "$T/dl"
  if [ ! -x "$RUNE_BUILD/cargo/bin/rustup" ]; then
    curl -sSf -o "$T/dl/rustup-init.sh" https://sh.rustup.rs
    RUSTUP_HOME="$RUNE_BUILD/rustup" CARGO_HOME="$RUNE_BUILD/cargo" \
      sh "$T/dl/rustup-init.sh" -y --no-modify-path --profile minimal --default-toolchain 1.99.1
  fi
  if [ ! -x "$T/tools/node/bin/node" ]; then
    curl -sSfL -o "$T/dl/node.tar.gz" https://nodejs.org/dist/v26.15.0/node-v26.15.0-darwin-arm64.tar.gz
    curl -sSfL -o "$T/dl/SHASUMS256.txt" https://nodejs.org/dist/v26.15.0/SHASUMS256.txt
    (cd "$T/dl" && grep 'node-v26.15.0-darwin-arm64.tar.gz$' SHASUMS256.txt | sed 's/node-v26.15.0-darwin-arm64.tar.gz/node.tar.gz/' | shasum -a 256 -c -)
    mkdir -p "$T/tools/node" && tar -xzf "$T/dl/node.tar.gz" -C "$T/tools/node" --strip-components 1
  fi
  if [ ! -x "$T/tools/bun/bun" ]; then
    curl -sSfL -o "$T/dl/bun.zip" https://github.com/oven-sh/bun/releases/download/bun-v1.4.5/bun-darwin-aarch64.zip
    (cd "$T/dl" && unzip -qo bun.zip && rm -rf "$T/tools/bun" && mv bun-darwin-aarch64 "$T/tools/bun")
  fi
  if [ ! -x "$NSH_BUILD/nsh/bin/nsh" ] && [ ! -x "$NSH_BUILD/nsh/nsh" ]; then
    mkdir -p "$NSH_BUILD/dl" "$NSH_BUILD/nsh"
    curl -sSfL -o "$NSH_BUILD/dl/nsh-macos-arm64.tar.gz" https://github.com/longbridge/nsh/releases/download/v0.9.0/nsh-macos-arm64.tar.gz
    echo "eed54ce5bdcafee33fcc99d63203b5bfcae478cb805c72df35c8b65aa27a9913  $NSH_BUILD/dl/nsh-macos-arm64.tar.gz" | shasum -a 256 -c -
    tar -xzf "$NSH_BUILD/dl/nsh-macos-arm64.tar.gz" -C "$NSH_BUILD/nsh" --strip-components 1
  fi
  node --version; bun --version; "$RUNE_BUILD/cargo/bin/rustc" --version || true
  find "$NSH_BUILD/nsh" -maxdepth 3 -name nsh -type f
}

rune_build() {
  export SPIKE_BUILD="$RUNE_BUILD" CARGO_BUILD_JOBS=6
  "$RUNE_SPIKE/dev/build.sh"
}

react_build() {
  export SPIKE_BUILD="$RUNE_BUILD" CARGO_BUILD_JOBS=6
  . "$RUNE_SPIKE/dev/env.sh"
  if [ ! -f "$REACT_DIR/package.json" ]; then
    mkdir -p "$SPIKE_BUILD/react-src" "$SPIKE_BUILD/dl"
    git -C "$T/repo" archive -o "$SPIKE_BUILD/dl/react.tar" "$REACT_REV" desktop/react-rune-spike
    tar -xf "$SPIKE_BUILD/dl/react.tar" -C "$SPIKE_BUILD/react-src"
  fi
  "$RUNE_SPIKE/react/setup.sh"
}

nsh_build() {
  export SPIKE_BUILD="$NSH_BUILD" CARGO_BUILD_JOBS=6
  "$NSH_SPIKE/dev/build.sh" demo && "$NSH_SPIKE/dev/build.sh" minimal
}

axref_build() {
  export SPIKE_BUILD="$RUNE_BUILD" CARGO_BUILD_JOBS=6
  "$RUNE_SPIKE/dev/build.sh" axref
}

case "${1:-all}" in
  tools) step tools tools ;;
  rune) step rune-build rune_build ;;
  react) step react-build react_build ;;
  nsh) step nsh-build nsh_build ;;
  rest) step nsh-build nsh_build; step react-build react_build; step axref-build axref_build ;;
  all) step tools tools && { step rune-build rune_build; step nsh-build nsh_build; step react-build react_build; } ;;
esac
echo "== done $(date +%T)" | tee -a "$times"
