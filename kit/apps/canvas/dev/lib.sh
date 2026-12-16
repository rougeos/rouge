# Shared by the canvas's host scripts (open, stop, sync-watch). Sourced, not run.
# Builds on the GPU VM's scripts (desktop/dev/gpu-vm/), which own the VM.

CANVAS_DEV=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
KIT=$(cd "$CANVAS_DEV/../../.." && pwd)
source "$KIT/../desktop/dev/gpu-vm/lib.sh"

# Host-side state: pids, logs and the note saying whether `open` started the VM.
CANVAS_STATE=$REPO_ROOT/build/canvas
mkdir -p "$CANVAS_STATE"

# Where kit/ lives on the guest's own disk. Folders outside kit/ go under $GUEST_KIT/.ext/,
# inside the tree, so their imports of the framework resolve to kit's node_modules.
GUEST_KIT=kit/src

clog() { printf '[canvas] %s\n' "$*" >&2; }

ssh_e() { echo "ssh $(ssh_opts | tr '\n' ' ')"; }

# The guest path (relative to the guest home) for a host folder.
guest_path_for() {
  local abs; abs=$(cd "$1" && pwd)
  case $abs/ in
    "$KIT"/*) local rel=${abs#"$KIT"}; echo "$GUEST_KIT${rel}" ;;
    *) echo "$GUEST_KIT/.ext/$(basename "$abs")-$(printf '%s' "$abs" | shasum | cut -c1-8)" ;;
  esac
}

# Copy kit/ (sources only) onto the guest's disk. Build output, node_modules and the folders
# of other trees stay as they are there.
sync_kit() {
  guest_ssh "mkdir -p $GUEST_KIT"
  rsync -a --delete --exclude node_modules --exclude /target/ --exclude dist/ --exclude /tests/results/ \
    --exclude /tests/run/ --exclude '*.db' --exclude '*.db-*' --exclude /.ext/ --exclude /fonts/files/ \
    -e "$(ssh_e)" "$KIT/" "$GUEST_USER@127.0.0.1:$GUEST_KIT/"
}

# The UTM window's bounds, "left,top,right,bottom" in Mac points (top-left origin), through UTM's
# scripting interface (no screen access needed). UTM shrinks the window to the guest's first
# mode when the VM boots, so `stop` keeps the bounds and `open` puts them back; the guest then
# follows the window (guest-display.py).
WINDOW_BOUNDS=$CANVAS_STATE/window-bounds
utm_window_bounds() {
  osascript -e "tell application \"UTM\" to get bounds of window \"$VM_NAME\"" 2>/dev/null | tr -d ' '
}
set_utm_window_bounds() {
  osascript -e "tell application \"UTM\" to set bounds of window \"$VM_NAME\" to {$1}" >/dev/null 2>&1
}
# The main display's visible area (below the menu bar, beside the Dock), as window bounds.
main_screen_bounds() {
  osascript -l JavaScript -e 'ObjC.import("AppKit"); var s = $.NSScreen.mainScreen, f = s.frame, v = s.visibleFrame;
    var top = f.size.height - (v.origin.y + v.size.height);
    [v.origin.x, top, v.origin.x + v.size.width, top + v.size.height].join(",")' 2>/dev/null
}

# Copy one folder outside kit/ onto the guest.
sync_ext() {
  local dst; dst=$(guest_path_for "$1")
  guest_ssh "mkdir -p $dst"
  rsync -a --delete --exclude node_modules --exclude dist/ -e "$(ssh_e)" "$1/" "$GUEST_USER@127.0.0.1:$dst/"
}
