# `chooseFolder` and `folderChooser` against the real portal front end, the desktop's portal service and,
# with no display, the framework's Files (T2943; folder_choice_portal.py, on the rig of
# desktop/portal/test/dialogs.py). The service comes with our compositor, as for portal-dialogs, and the
# front end is the container's: without either UNJUDGED, FAIL in the workflow.
part folder-choice-portal 4
run() {
  local program=${ROUGE_PORTAL:-$kit/target/compositor/rouge-portal}
  if [ ! -x "$program" ] || [ ! -x /usr/libexec/xdg-desktop-portal ]; then
    local verdict=UNJUDGED code=0
    [ ! -e "$kit/target/compositor/required" ] || { verdict=FAIL code=1; }
    echo "$verdict folder-choice.portal: no rouge-portal at $program, or no xdg-desktop-portal"
    return $code
  fi
  KIT_ADDON=${KIT_ADDON:-$kit/target/addon/kit_node_host.node} timeout 180 python3 -I packages/components/test/folder_choice_portal.py "$program"
}
