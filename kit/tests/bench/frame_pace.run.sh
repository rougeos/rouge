#!/bin/bash
# In the pack that frame_pace.sh makes: started in the session of a machine with our image. The native module and
# the fonts are the image's, as /usr/bin/kit-react sets them; logged.node, beside this, is the same module
# with the renderer's frame log. Everything it writes is in out/, beside this.
cd "$(dirname "$0")" || exit
KIT=/usr/lib/rouge/kit
export KIT_ADDON=${KIT_ADDON:-$KIT/kit_node_host.node} KIT_ADDON_LOGGED=$PWD/logged.node MALLOC_ARENA_MAX=${MALLOC_ARENA_MAX:-2}
[ ! -r /usr/bin/kit-react ] || eval "$(grep -E '^export KIT_FONT_[A-Z]+=' /usr/bin/kit-react)"
echo "the app $(cat commit), the image's module $(cat $KIT/source-commit 2>/dev/null)"
exec node frame_pace.mjs out "$@"
