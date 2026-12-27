# T1887, a trial, run from kit/: the switch against the loader of the runtime a Flatpak app gets.
set -u
w=/tmp/t1887; mkdir -p $w
echo "=== loaders"
gcc -O2 -o $w/probe tests/tools/t1887/probe.c -ldl
gcc -shared -fPIC -Wall -o $w/refusing.so tests/tools/refusing-driver.c
printf '{"file_format_version":"1.0.0","ICD":{"library_path":"%s","api_version":"1.3.0"}}' $w/refusing.so > $w/refusing.json
probe() { for s in without switch; do echo "$1, $s: closed $(VK_ADD_DRIVER_FILES=$w/refusing.json "${@:2}" $w/probe $s 2>&1 | grep -c 'refusing-driver: closed') times in 3 questions"; done; }
ls /usr/lib64/libvulkan.so.1.*; probe "the container's loader" env
# The loader of the runtime a Flatpak app of ours gets (package.mjs), which freedesktop-sdk builds as the image's.
mkdir -p $w/rt
if python3 tests/tools/t1887/runtime.py $w/rt/libvulkan.so.1; then
  probe "the runtime's loader" env LD_LIBRARY_PATH=$w/rt
  echo "the runtime's loader was the one loaded: $(LD_LIBRARY_PATH=$w/rt LD_DEBUG=files $w/probe switch 2>&1 | grep -c "$w/rt/libvulkan")"
  VK_ADD_DRIVER_FILES=$w/refusing.json VK_LOADER_DEBUG=all LD_LIBRARY_PATH=$w/rt $w/probe switch 2>&1 | grep -iE 'unload|Vulkan Loader Version' | head -5
else echo "UNJUDGED the runtime's loader: not fetched"; fi

