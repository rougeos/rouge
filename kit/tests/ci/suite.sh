#!/usr/bin/env bash
# One CI job's work, as stages (tests/ci/stage.sh), in the container that tests/ci/box.sh started.
# Every stage runs even when an earlier one failed, except where a later one cannot (no
# packages installed, nothing built); the exit status is non-zero when any stage failed.
#   kit/tests/ci/suite.sh build|unit|unit-first|behaviour|behaviour-SHARD|pictures|conformance|conformance-frames|autocorrect|catalog-reader|debug-check|apps-screens
# behaviour runs every behaviour suite; behaviour-SHARD only the parts that declare that shard
# (tests/ci/shards.py parts SHARD), in one session for the components' parts.
# The commands are the ones the full check runs on the build machine (kit/docs/ci.md).
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
stage() { "$here/stage.sh" "$@"; }
failed=0
set_up=
setup() {
  [ -n "$set_up" ] && return 0
  # The workspace is the repository's root (T244); Yarn finds it from kit/. A kit/node_modules left
  # from before (the remote machine's slots keep ignored files) would be found before the root's.
  stage setup "rm -rf node_modules && bash tests/ci/yarn-install.sh" || exit 1
  set_up=1
}
# The packages whose tests load the native module or start the system helper. The tests of every other
# package, and the checks of our own tools, need nothing built (T1394): in the workflow they are a job
# that starts with the run, `unit-first`. A package whose tests come to need the module is red there
# ("kit_node_host.node not found"), and goes into this list.
needs_module=(apps/files apps/notes apps/preview kit/packages/apps kit/packages/fs kit/packages/live-query kit/packages/system)
unit_first() {
  stage typecheck "../tools/yarn run typecheck" || failed=1
  # No translation file of the library or an app is broken (kit-react intl; docs/making-an-app.md).
  stage translations "node packages/cli/node/cli.mjs intl check --all" || failed=1
  # Which earlier run's artifact a run takes (tests/ci/renderer.sh, find).
  stage artifact-source "python3 tests/ci/unittest-lines.py ci.artifact tests/ci/renderer_test.py" || failed=1
  # Which native module for macOS a worktree takes without compiling it (apps/canvas/dev/addon-prebuilt).
  stage mac-module "python3 tests/ci/unittest-lines.py ci.mac-module tests/ci/mac_module_test.py" || failed=1
  # The answer about GitHub's runs that all waiting loops share (tests/tools/github_runs.py, T918).
  stage github-runs "python3 tests/ci/unittest-lines.py ci.github-runs tests/ci/github_runs_test.py" || failed=1
  # An agent's job on a hosted runner, as the tool starts and reads it (tests/tools/remote, T886).
  stage hosted-job "python3 tests/ci/unittest-lines.py ci.hosted-job tests/ci/hosted_job_test.py" || failed=1
  # The build machine makes room when its disk is too full for a run (tests/tools/remote, T2498).
  stage remote-disk "python3 tests/ci/unittest-lines.py ci.remote-disk tests/ci/remote_disk_test.py" || failed=1
  stage terminal-engine-pull "python3 tests/ci/unittest-lines.py ci.terminal-engine-pull tests/ci/terminal_engine_pull_test.py" || failed=1
  # How the behaviour shards are evened, and what says that they are not (tests/ci/shards.py, T1127).
  stage shards "python3 tests/ci/unittest-lines.py ci.shards tests/ci/shards_test.py" || failed=1
  # Every picture check runs, whatever the one before it said (packages/components/test/snapshots.sh, T2415).
  stage every-picture-check "python3 tests/ci/unittest-lines.py ci.every-picture-check tests/ci/snapshots_test.py" || failed=1
  # A wait that runs out says so, and the summary counts it (tests/lib/waits.py, T419).
  stage waits "python3 tests/ci/unittest-lines.py ci.waits tests/ci/waits_test.py" || failed=1
  # Importing the checks' library makes no folder on the machine (tests/lib/kitapp.py, T1171).
  stage run-folder "python3 tests/ci/unittest-lines.py ci.run-folder tests/ci/run_folder_test.py" || failed=1
  # No test file imports another test file: what they share is in tests/lib (T3132).
  stage test-imports "python3 tests/ci/unittest-lines.py ci.test-imports tests/ci/imports_test.py" || failed=1
  # What the judged job names (T2600).
  stage judged "python3 tests/ci/unittest-lines.py ci.judged tests/ci/judged_test.py" || failed=1
  # What starts the workflow is what its plan job counts as its own (.github/workflows/kit.yml).
  stage plan "python3 tests/ci/unittest-lines.py ci.plan tests/ci/plan_test.py" || failed=1
  # The image's own package resolver accepts this commit's workspace (T257): npm skips a folder
  # under apps/* with no package.json, the image's build refuses it.
  stage image-resolver "bash tests/ci/image-resolver.sh" || failed=1
}
suite() {
case "$1" in
build)
  # The system helper (desktop/system/README.md), for the menu bar's part (T555): built in its own workspace
  # and target, as desktop/system/tests/run.sh builds it, and put beside the native module, where the
  # package's lookup finds it (packages/system/README.md), so that it goes to the test jobs with it.
  # Built beside the stages below, giving way to them: the job ends 18 to 27 s earlier (T1127, docs/ci.md).
  # Its output is in its log and comes after theirs.
  # The stand-ins go with it: the test jobs have no cargo, the notices' check drives the first three
  # (desktop/apps/shell-notices) and the menu bar's the player and the app with an icon (desktop/apps/shell-menubar). The build of the whole workspace makes them already. Never in the image,
  # which installs its programs by name (os/elements/kit/system.bst).
  stage system-helper "renice -n 10 \$\$ >/dev/null; mkdir -p target/addon; cd ../desktop/system && cargo build --release --locked -q \
    && install -m 755 target/release/kit-system target/release/rouge-menus target/release/kit-system-fake-{helper,units,status-app,artwork,power,player} ../../kit/target/addon/ && ls -la ../../kit/target/addon/" >/dev/null 2>&1 &
  helper=$!
  # The native module (as build-addon.sh builds it locally), the virtual pointer the session
  # needs, and the headless scrolling tool of the conformance suite. /usr/bin/time reports the
  # largest single process's memory (the renderer's main crate).
  # With the checks' hooks (test-hooks: crates/backend-rune/Cargo.toml), which the image's build
  # never names, and with web views, whose stand-in engine is built below (T2054). Overlays in a surface of their own (overlay-surfaces, T535) are built in by
  # default, switched off but for the overlay-surfaces part's popup path (KIT_OVERLAY_SURFACES=1).
  # The scrolling tool and the backend's tests name the module's package too, so that the renderer
  # is compiled once: named alone, the backend gives some of its crates other features (T2140).
  # The scrolling tool is linked with the optimizer off for our crate: 22 s and not 93, and the same
  # bytes out (T959, docs/ci.md). Never the module: it is what the checks time.
  stage build "/usr/bin/time -v -o /src/build/ci-logs/build-time.txt env KIT_ADDON_FEATURES='test-hooks kit-node-host/web' crates/node-host/build-addon.sh \
    && cargo build --release -p vinput -p kit-web --bin vinput --bin kit-web-stand-in && gcc -shared -fPIC -Wall -o target/addon/kit-refusing-driver.so tests/tools/refusing-driver.c \
    && cargo build --release -p kit-node-host -p kit-backend-rune --example scroll_trace \
      --config profile.release.package.kit-backend-rune.opt-level=0 \
    && ls -la target/addon/kit_node_host.node target/release/vinput target/release/kit-web-stand-in target/release/examples/scroll_trace" || failed=1
  # The backend crate's own tests (T542), here because the renderer they link with is here. This crate
  # alone is not optimized for them: the link takes 17 s and not 77 (arm64), and what the stage above built is
  # left as it is. The renderer's own tests are never built.
  # No --lib: with it cargo builds the module's package a test program though it says `test = false`,
  # an empty one linked against the whole renderer, 74 to 83 s (T2140). Without it the examples are
  # built too: the scrolling tool is there from above, and the macOS window is nothing on Linux.
  stage backend-tests "cargo test --release --locked --no-fail-fast -p kit-node-host -p kit-backend-rune \
    --config profile.release.package.kit-backend-rune.opt-level=0" || failed=1
  # The terminal control's engine and the view over it (T2721), against the library OS built from
  # source for this tree (tests/ci/terminal-engine-pull.py, which says so when its tag is missing).
  # Until OS's half is in the tree there is nothing to fetch, and the stage says that it judged nothing.
  stage terminal-engine "if [ ! -e ../os/tools/libghostty-vt-tag ]; then echo 'UNJUDGED terminal-engine: os/tools/libghostty-vt-tag is not in this tree, so there is no library to fetch'; exit 0; fi
    v=\$(python3 tests/ci/terminal-engine-pull.py) && eval \"\$v\" \
    && cargo test --release --locked -p kit-terminal-engine --features linked \
    && cargo test --release --locked -p kit-backend-rune --features terminal-engine \
      --config profile.release.package.kit-backend-rune.opt-level=0 --lib terminal::" || failed=1
  wait "$helper" || failed=1
  cat "$KIT_CI_LOGS/system-helper.log"
  # What the unit-rust job's cargo needs, so that it runs offline (tests/ci/cargo-offline.sh).
  stage cargo-offline "bash tests/ci/cargo-offline.sh pack target/cargo-offline.tar.zst" || failed=1
  ;;
# What of the unit tests needs nothing built.
unit-first)
  setup
  # Each package has two minutes: a test that waits for what is not built here would never end.
  stage npm-test "node tests/tools/lock-check.mjs && python3 tests/ci/packages.py ${needs_module[*]}" || failed=1
  unit_first
  ;;
# The unit tests in two jobs, side by side (T2140): `unit` is what needs no cargo, `unit-rust` what
# does, with the task tool. The checks on real volumes are steps of the workflow after them: the file
# operations after `unit-rust`, an app's small state after `unit`.
# With KIT_UNIT_FIRST, `unit` leaves out what `unit-first` runs in a job of its own (T1394).
unit)
  setup
  if [ -z "${KIT_UNIT_FIRST:-}" ]; then
    stage npm-test "../tools/yarn test" || failed=1
    unit_first
  else
    # Each in its own folder, the next one also after a failure.
    stage npm-test "r=\$(cd .. && pwd); bad=0; for f in ${needs_module[*]}; do (cd \$r/\$f && \$r/tools/yarn run test) || bad=1; done; exit \$bad" || failed=1
  fi
  # The library's tests that need the built module, apart from its others, which need nothing built
  # (packages/components/test/every-test-runs.test.mjs holds that each test file is in one of the two).
  stage native-tests "cd packages/components && ../../../tools/yarn run test:native" || failed=1
  ;;
unit-rust)
  setup
  # Offline with what the build job handed over (tests/ci/cargo-offline.sh); without it (a run
  # whose build job made none), cargo fetches what it needs, as before.
  offline=
  if [ -f "$here/../../target/cargo-offline.tar.zst" ]; then
    stage cargo-sources "bash tests/ci/cargo-offline.sh unpack target/cargo-offline.tar.zst" && offline="CARGO_NET_OFFLINE=true "
  fi
  stage cargo-test "${offline}cargo test --no-fail-fast -p kit-core -p kit-style-resolve -p kit-macros -p kit-autocorrect -p kit-intl -p kit-web" || failed=1
  # The video player (crates/video): generated clips through play, pause, seek and the end, and what it
  # refuses. It needs the GStreamer of the container (setup-fedora.sh) and nothing built.
  stage video "${offline}cargo test -p kit-video --features test-hooks" || failed=1
  # The autocorrect lists are the files their generator wrote (crates/autocorrect/README.md).
  stage autocorrect-data "cd crates/autocorrect/data && sha256sum -c SHA256SUMS" || failed=1
  # The two style resolvers agree (a class list and components); the task tool the Tasks app runs.
  stage style-conformance "${offline}bash tests/style-conformance/run.sh" || failed=1
  stage task-tool "python3 tests/ci/unittest-lines.py tools.task ../tools/task_test.py" || failed=1
  # The three Cargo workspaces stay apart: kit's, the compositor's and the system helper's
  # (tests/ci/locks.py; T570).
  stage cargo-lock "git diff --exit-code -- Cargo.lock ../desktop/system/Cargo.lock && echo PASS Cargo.lock unchanged || { echo 'FAIL Cargo.lock changed'; exit 1; }
    python3 tests/ci/locks.py" || failed=1
  # The system helper (desktop/system/README.md; T570): its crates against their list of record, from the
  # lock alone; then its build and checks, which fetch its crates (never offline: they are not in
  # what the build job hands over).
  stage system-licences "python3 ../desktop/system/tests/licences.py" || failed=1
  stage system "bash ../desktop/system/tests/run.sh" || failed=1
  # The list of notices against the repository and every lock file (kit/docs/notices.md; T1595).
  stage notices "python3 tests/ci/notices.py" || failed=1
  stage mac-fonts "python3 tests/ci/mac_fonts.py" || failed=1
  ;;
behaviour)
  setup
  stage components "bash packages/components/test/behaviour.sh" || failed=1
  stage tasks "bash ../tools/tasks/test/behaviour.sh" || failed=1
  stage worker "bash apps/canvas/test/worker.sh" || failed=1
  ;;
behaviour-*)
  shard=${1#behaviour-}
  parts=$(python3 "$here/shards.py" parts "$shard") || exit 2
  setup
  comp=; tasks=; worker=
  for p in $parts; do
    case $p in tasks) tasks=1 ;; worker) worker=1 ;; *) comp+=${comp:+,}$p ;; esac
  done
  # What this shard ran, for the guard job (tests/ci/shards.py check).
  echo "$shard $parts" >"$KIT_CI_LOGS/shard.txt"
  [ -z "$comp" ] || stage components "bash packages/components/test/behaviour.sh --only $comp" || failed=1
  [ -z "$tasks" ] || stage tasks "bash ../tools/tasks/test/behaviour.sh" || failed=1
  [ -z "$worker" ] || stage worker "bash apps/canvas/test/worker.sh" || failed=1
  ;;
pictures)
  setup
  stage snapshots 'eval "$(tests/lib/session.sh start 2)"; trap "tests/lib/session.sh stop" EXIT
    bash packages/components/test/snapshots.sh /src/build/ci-pictures' || failed=1
  stage restart "bash apps/canvas/test/restart.sh" || failed=1
  stage switches "bash apps/canvas/test/switches.sh" || failed=1
  # A movement's pictures at exact times: the renderer's off-screen host, no compositor (T2924).
  stage film "node packages/canvas/test/film.check.mjs" || failed=1
  # A cross-fading segmented control's words stay in its track, on the way too (T372).
  stage tabs-clip "node packages/components/test/tabs-clip.check.mjs" || failed=1
  # Labels centered by their cap height (a headless canvas of its own); checks.mjs leaves that to it.
  stage cap-centring "node packages/components/test/cap-centring.mjs" || failed=1
  ;;
# What draws our apps (tests/ci/apps-readers), for the short path of a change to them (T2287): the
# Files and Settings behaviour parts, and a copy of the repository installed clean with every canvas entry drawn.
apps-screens)
  setup
  stage components "bash packages/components/test/behaviour.sh --only files-home,settings,settings-header,settings-account,settings-language,files-drag,files-dialog-folder,software-window,task-manager,notes-window,preview-window,preview-first-size,cosmos-window,app-menus,setup-walk,terminal-panels,terminal-keys" || failed=1
  stage conformance "KIT_SCROLL_TRACE=/src/kit/target/release/examples/scroll_trace bash tests/conformance/run.sh --only clean-install" || failed=1
  ;;
autocorrect)
  # The rule's floors with a real dictionary (crates/autocorrect/tests/floors.sh); needs no packages.
  stage autocorrect-floors "bash crates/autocorrect/tests/floors.sh" || failed=1
  ;;
catalog-reader)
  # Software's catalog reader (apps/app-store/catalog-reader; T2717): its locked release build, then its
  # test, which starts the program just built. The toolchain is kit's (rust-toolchain.toml). Needs no
  # npm. A test file with no test counts as one that passed, and a skipped test is no failure: both are
  # red here.
  stage catalog-reader 'export RUSTUP_TOOLCHAIN=$(rustup show active-toolchain | cut -d" " -f1)
    cd ../apps/app-store/catalog-reader
    cargo build --release --locked || { echo "FAIL catalog-reader: it does not build"; exit 1; }
    out=$(mktemp)
    node --test --test-reporter=tap test/reader.test.mjs | tee "$out" || { echo "FAIL catalog-reader: its test failed"; exit 1; }
    grep -qE "^# tests ([2-9]|[1-9][0-9]+)$" "$out" && grep -qx "# skipped 0" "$out" && grep -qx "# todo 0" "$out" \
      || { echo "FAIL catalog-reader: its test file ran no test, or left one out"; exit 1; }' || failed=1
  ;;
debug-check)
  # The native module checked without the release profile (T480): the renderer's verify code and
  # whatever else is compiled only with debug assertions, which every other job builds without.
  # Needs no packages.
  stage debug-check "cargo check --locked -p kit-node-host" || failed=1
  # And with the features that the image names for itself, read where it names them: code that only
  # the default ones have must not be called without them. (No warning counts: what is left without
  # a caller there is no fault.) The line has the list, or the element's variable that holds it (T2811). The
  # terminal's engine is the library as OS built it, as in the build job.
  stage image-features 'f=$(sed -nE "s/.*-p kit-node-host --no-default-features --features (%\{[a-z-]+\}|[a-z,-]+) .*--jobs.*/\1/p" ../os/elements/kit/node-host.bst)
    case $f in "%{"*) v=${f#??}; f=$(sed -nE "s/^  ${v%?}: ([a-z,-]+)$/\1/p" ../os/elements/kit/node-host.bst);; esac
    [ -n "$f" ] || { echo "FAIL image-features: no features read from os/elements/kit/node-host.bst"; exit 1; }
    case ,$f, in *,terminal-engine,*) v=$(python3 tests/ci/terminal-engine-pull.py) && eval "$v" || { echo "FAIL image-features: no terminal engine to check against"; exit 1; };; esac
    echo "the image builds with: $f"; cargo check --locked -p kit-node-host --no-default-features --features "$f"' || failed=1
  # Clippy, tests and tools too, a warning as an error: a finding is repaired, or gets an `allow`
  # with its reason. Here because the dependencies have just been checked with the same profile.
  # Not the web engine's program (a prototype): it downloads the engine and compiles a TLS
  # library, 330 s and not 22. It sees the Linux code: the macOS code is read by no job.
  # A finding has a line that begins FAIL, which is what `tests/tools/ci status` and the summary show.
  stage clippy "rustup component add clippy && cargo clippy --locked --workspace --exclude kit-web-cef --all-targets --features kit-video/test-hooks --keep-going -- -D warnings 2>&1 \
    | awk '/^error/ { e = \$0 } e && /^ *--> / { print \"FAIL clippy kit/\" \$2 \": \" e; e = \"\" } { print }'" || failed=1
  # The same for the system helper's workspace (T1374), whose crates nothing else here has fetched.
  stage clippy-system "cd ../desktop/system && cargo clippy --locked --workspace --all-targets --keep-going --message-format=short -- -D warnings 2>&1 \
    | sed -E 's#^([^ ]+: error.*)#FAIL clippy desktop/system/\1#' || { echo 'FAIL clippy desktop/system'; exit 1; }" || failed=1
  ;;
# The conformance groups in two jobs, side by side (tests/conformance/run.py, FRAMES; T2140).
conformance|conformance-frames)
  setup
  stage conformance "KIT_SCROLL_TRACE=/src/kit/target/release/examples/scroll_trace bash tests/conformance/run.sh --job $1" || failed=1
  ;;
*) echo "usage: $0 build|unit|behaviour|behaviour-SHARD|pictures|conformance|conformance-frames|autocorrect|catalog-reader|debug-check|apps-screens" >&2; exit 2 ;;
esac
}
suite "${1:-}"
exit "$failed"
