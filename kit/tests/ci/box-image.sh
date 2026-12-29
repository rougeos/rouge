#!/usr/bin/env bash
# Prints the image for a container beside the box that needs what the box has (Node, the packages):
# the box's own image, or where there was no prepared one (box.sh start), a copy of the box, since
# what was installed is in the box alone. The copy is made once a job.
#
#   image=$(kit/tests/ci/box-image.sh)     # needs docker and the box started (box.sh)
set -euo pipefail
image=$(docker inspect -f '{{.Image}}' kit-box)
if ! docker run --rm "$image" test -x /opt/node/bin/node; then
  image=kit-box-copy:$(docker inspect -f '{{.Id}}' kit-box | cut -c1-12)
  if ! docker image inspect "$image" >/dev/null 2>&1; then
    t=$(date +%s)
    docker commit kit-box "$image" >/dev/null
    echo "box: its image has no Node, so a copy of the box was made in $(( $(date +%s) - t )) s" >&2
  fi
fi
echo "$image"
