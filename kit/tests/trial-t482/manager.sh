#!/bin/bash
# T482, a trial that never lands. By root: a service manager of the job's own user, for test/style.py, in a group of
# processes of its own.
u=$(id -u ci); g=/sys/fs/cgroup/ci-manager
mkdir -p "$g" && chown -R ci "$g" && echo $$ >"$g/cgroup.procs" || echo "no group of its own"
exec setpriv --reuid ci --regid "$(id -g ci)" --init-groups env -i HOME="$(getent passwd ci | cut -d: -f6)" USER=ci PATH=/usr/bin:/bin XDG_RUNTIME_DIR="/run/user/$u" /usr/lib/systemd/systemd --user >/tmp/manager.log 2>&1
