#!/usr/bin/env bash
# The floors step (floors.rs): fetch the pinned dictionaries, then hold the rule to its floors.
# The workflow runs it in a job of its own when this crate changes against main, on [autocorrect]
# in the head commit's message, or when asked (kit/docs/ci.md); the weekly performance review runs
# it too. Run from kit/.
set -euo pipefail
dir=target/autocorrect-dictionaries
bash crates/autocorrect/tests/fetch-dictionaries.sh "$dir"
KIT_AUTOCORRECT_DICTIONARIES="$PWD/$dir" cargo test --release -p kit-autocorrect --test floors -- --ignored --nocapture
