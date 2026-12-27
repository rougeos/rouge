# The two halves of the desktop's file dialogs together (T1747): the portal service and, with no
# display, the framework's Files (desktop/portal/test/dialogs.py, its steps `framework` and
# `framework_before`; packages/apps/test/files.mjs). The service is built beside our compositor
# (kit.yml) and comes with it, or is the one ROUGE_PORTAL names; without one UNJUDGED, FAIL in the
# workflow. Its program's bus has a bare PATH, so node is named in full.
part portal-dialogs 4
run() {
  local program=${ROUGE_PORTAL:-$kit/target/compositor/rouge-portal}
  if [ ! -x "$program" ]; then
    local verdict=UNJUDGED code=0
    [ ! -e "$kit/target/compositor/required" ] || { verdict=FAIL code=1; }
    echo "$verdict portal-dialogs.service: no rouge-portal at $program: the two halves of the file dialogs were not checked together"
    return $code
  fi
  KIT_ADDON=${KIT_ADDON:-$kit/target/addon/kit_node_host.node} timeout 120 python3 -I "$kit/../desktop/portal/test/dialogs.py" \
    --program "$program" --no-front-end --only framework --only framework_before \
    --files "$(command -v node) $kit/packages/apps/test/files.mjs"
}
