W=$1
step() { # name, script run in a container with no network; its time is kept
  local n=$1 s=$2 t code=0
  t=$(date +%s)
  echo "::group::$n"
  set -o pipefail
  docker run --rm --network=none -v "$W:/w" -e ZIG_GLOBAL_CACHE_DIR=/w/cache -e ZMX_DIR=/tmp/z tools bash -c "set -ex; $s" 2>&1 | tee "$W/out/$n.log" || code=$?
  echo "::endgroup::"
  echo "step $n: $(( $(date +%s) - t )) s, exit $code" | tee -a "$W/out/times"
  return $code
}
