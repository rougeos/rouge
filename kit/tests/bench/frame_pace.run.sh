#!/bin/bash
# In the pack that frame_pace.sh makes: started in the session of a machine with our image. The modules are
# the pack's own, so the image may be of another commit; the fonts are the image's, as /usr/bin/kit-react
# sets them. Everything it writes is in out/, beside this.
cd "$(dirname "$0")" || exit
export KIT_ADDON=$PWD/logged.node KIT_ADDON_LOGGED=$PWD/logged.node MALLOC_ARENA_MAX=${MALLOC_ARENA_MAX:-2}
[ ! -e other.node ] || export KIT_ADDON_OTHER=$PWD/other.node
[ ! -r /usr/bin/kit-react ] || eval "$(grep -E '^export KIT_FONT_[A-Z]+=' /usr/bin/kit-react)"
echo "the app and the modules $(cat commit), the image's module $(cat /usr/lib/rouge/kit/source-commit 2>/dev/null)"
exec node frame_pace.mjs out "$@"
