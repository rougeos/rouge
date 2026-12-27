# Nvidia's proprietary driver files, from the same release as
# nvidia/kernel-modules.bst (620.85.02), x86_64: in rouge-nvidia and the
# lab's TEST image (nvidia/stack.bst, spec 28). Published unmodified and
# with the licence, under D156.
#
# - the GSP firmware the open modules load (they do not work without it):
#   /usr/lib/firmware/nvidia/620.85.02/
# - nvidia-smi and the library it uses, libnvidia-ml
# - graphics (spec 28 sections 2 and 8.9): EGL and OpenGL ES through
#   freedesktop-sdk's glvnd (Nvidia's vendor libraries and vendor file, not
#   its copies of libEGL, libGLES or libGL), the GBM backend, the EGL
#   platforms for GBM and Wayland, and the Vulkan driver with its ICD file.
#   Nvidia's Vulkan driver is in libGLX_nvidia, which also needs libX11 and
#   libXext (freedesktop-sdk's); no GLX vendor setup, X driver or X11 EGL
#   platforms. Not the Vulkan layers file.
# - computing and video (T1562), for containers that ask for the card
#   (rouge/gpu-cdi.bst) and for programs of the machine:
#     libcuda                  CUDA's driver interface
#     libnvidia-ptxjitcompiler compiles a CUDA program's PTX for the card
#     libnvidia-nvvm           link-time optimization as a program loads
#     libnvidia-nvvm70         the same for the dialect of cards older than
#                              Blackwell (libcuda loads it by name)
#     libnvcuvid               hardware video decoding
#     libnvidia-encode         hardware video encoding (NVENC)
#     libnvidia-opticalflow    the optical flow engine (over nvcuvid)
#   Left out, each loaded only for a feature not offered: OpenCL
#   (libnvidia-opencl, its loader and nvidia.icd), OptiX (libnvoptix,
#   nvoptix.bin), DLSS (libnvidia-ngx*), the CUDA debugger
#   (libcudadebugger), Tile IR's compiler (libnvidia-tileiras, for programs
#   written in CUDA Tile), libnvidia-pkcs11 (Confidential Computing only),
#   the MPS daemons, NvFBC and VDPAU.
# - nvidia.mounts, the list of what a container that asks for the card is
#   given, with the path in the container: under the names programs load,
#   in Debian's folder and in Fedora's, which the loader searches without a
#   cache, so that no ldconfig has to run in the container.
# - Nvidia's licence, which must go with every copy (its section 1.1(d))
#
# The vendor, ICD and backend files go where freedesktop-sdk's loaders look
#: its GL/glvnd, GL/vulkan/icd.d
# and GL/lib/gbm are links into Mesa's directories under GL/default, so
# Nvidia's files are installed in those directories, beside Mesa's; the EGL
# platforms in /usr/share/egl/egl_external_platform.d, where Nvidia's EGL
# library looks by default.
#
# Nvidia's licence allows distribution only of unmodified binaries: nothing
# here is stripped or changed (strip-binaries is off, and every installed
# file is compared with the one in Nvidia's package).
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/tar.bst
- freedesktop-sdk.bst:components/zstd.bst

sources:
- kind: remote
  url: nvidia:XFree86/Linux-x86_64/620.85.02/NVIDIA-Linux-x86_64-620.85.02-no-compat32.run
  ref: 71fb23fadfbfd219d6eab943fe1f8576605278ab88256bb4e4fdb2d34ef4a81e
  filename: nvidia.run

variables:
  strip-binaries: ''
  nv-version: 620.85.02

config:
  install-commands:
  - |
    set -e
    # The package is a makeself archive: a shell header, then a zstd tar.
    # Its own extractor failed in the sandbox ("Extraction failed."), so the
    # archive is unpacked directly, from the line the header names.
    skip=$(head -n 20 nvidia.run | sed -n 's/^skip=//p')
    [ -n "${skip}" ]
    mkdir nv
    tail -n +"${skip}" nvidia.run | zstd -d | tar --no-same-owner -xf - -C nv
    # The installer takes this system for a card numbered from NVIDIA_FIRST up
    # (rouge-install, task T1759). Nvidia's own list must part there. Its two
    # numbers at the edge stand here whole, so that a list that lost some of its
    # cards, or all, does not pass: the last card that needs an older driver
    # (legacybranch), and the first of this one. For a new driver, look at the
    # list and write its two; rouge-install's unit test holds NVIDIA_FIRST
    # between them.
    edge="1DF6 1E02"
    tr '{' '\n' < nv/supported-gpus/supported-gpus.json > cards
    numbers() { grep -o '"devid":"0x[0-9A-F]*"' | sed 's/.*0x//; s/"//' | LC_ALL=C sort; }
    old=$(grep '"legacybranch"' cards | numbers | tail -n 1)
    new=$(grep -v '"legacybranch"' cards | numbers | head -n 1)
    echo "Nvidia's cards: older drivers' up to ${old}, this driver's from ${new}"
    if [ "${old} ${new}" != "${edge}" ]; then
      echo "not the two numbers written down here (${edge})" >&2
      exit 1
    fi
    fw="%{install-root}%{indep-libdir}/firmware/nvidia/%{nv-version}"
    install -d "${fw}"
    for f in gsp_ga10x.bin gsp_tu10x.bin ucodes_ga10x.bin ucodes_tu10x.bin; do
      install -m644 "nv/firmware/${f}" "${fw}/${f}"
      cmp "nv/firmware/${f}" "${fw}/${f}"
    done
    install -Dm755 nv/nvidia-smi "%{install-root}%{bindir}/nvidia-smi"
    cmp nv/nvidia-smi "%{install-root}%{bindir}/nvidia-smi"
    install -Dm755 nv/libnvidia-ml.so.%{nv-version} "%{install-root}%{libdir}/libnvidia-ml.so.%{nv-version}"
    cmp nv/libnvidia-ml.so.%{nv-version} "%{install-root}%{libdir}/libnvidia-ml.so.%{nv-version}"
    ln -s libnvidia-ml.so.%{nv-version} "%{install-root}%{libdir}/libnvidia-ml.so.1"

    # Graphics. Each library under its own name, with the link its soname
    # (or the file that loads it) asks for.
    lib="%{install-root}%{libdir}"
    put() { install -Dm"$1" "nv/$2" "$3/$2"; cmp "nv/$2" "$3/$2"; }
    for f in libEGL_nvidia libGLESv2_nvidia libGLESv1_CM_nvidia libGLX_nvidia \
             libnvidia-eglcore libnvidia-glcore libnvidia-glsi libnvidia-gpucomp \
             libnvidia-tls libnvidia-glvkspirv libnvidia-rtcore libnvidia-allocator \
             libcuda libnvidia-ptxjitcompiler libnvidia-nvvm libnvcuvid libnvidia-encode \
             libnvidia-opticalflow; do
      put 755 "${f}.so.%{nv-version}" "${lib}"
    done
    ln -s libEGL_nvidia.so.%{nv-version} "${lib}/libEGL_nvidia.so.0"
    ln -s libGLESv2_nvidia.so.%{nv-version} "${lib}/libGLESv2_nvidia.so.2"
    ln -s libGLESv1_CM_nvidia.so.%{nv-version} "${lib}/libGLESv1_CM_nvidia.so.1"
    ln -s libGLX_nvidia.so.%{nv-version} "${lib}/libGLX_nvidia.so.0"
    ln -s libnvidia-allocator.so.%{nv-version} "${lib}/libnvidia-allocator.so.1"
    put 755 libnvidia-nvvm70.so.4 "${lib}"
    for l in libcuda.so.1 libnvidia-ptxjitcompiler.so.1 libnvidia-nvvm.so.4 \
             libnvcuvid.so.1 libnvidia-encode.so.1 libnvidia-opticalflow.so.1; do
      ln -s "${l%.so.*}.so.%{nv-version}" "${lib}/${l}"
    done
    ln -s libcuda.so.1 "${lib}/libcuda.so"
    for f in libnvidia-egl-gbm.so.1.1.3 libnvidia-egl-wayland.so.1.1.20 libnvidia-egl-wayland2.so.1.0.2; do
      put 755 "${f}" "${lib}"
      ln -s "${f}" "${lib}/${f%.so.*}.so.1"
    done
    gl="${lib}/GL/default"
    put 644 10_nvidia.json "${gl}/share/glvnd/egl_vendor.d"
    put 644 nvidia_icd.json "${gl}/lib/vulkan/icd.d"
    install -d "${gl}/lib/gbm"
    ln -sr "${lib}/libnvidia-allocator.so.1" "${gl}/lib/gbm/nvidia-drm_gbm.so"
    for f in 09_nvidia_wayland2.json 10_nvidia_wayland.json 15_nvidia_gbm.json; do
      put 644 "${f}" "%{install-root}%{datadir}/egl/egl_external_platform.d"
    done
    for f in nvidia-application-profiles-%{nv-version}-rc nvidia-application-profiles-%{nv-version}-key-documentation; do
      put 644 "${f}" "%{install-root}%{datadir}/nvidia"
    done
    install -Dm644 nv/LICENSE "%{install-root}%{datadir}/licenses/nvidia-driver/LICENSE"
    # What a container that asks is given (os/files/gpu-cdi).
    list="%{install-root}%{datadir}/rouge/gpu/nvidia.mounts"
    install -d "${list%/*}"
    # inlib FILE NAME...: the library FILE under each NAME, in both folders.
    inlib() {
      f=$1; shift
      for n in "$@"; do
        for d in /usr/lib/x86_64-linux-gnu /usr/lib64; do
          echo "%{libdir}/${f} ${d}/${n}" >> "${list}"
        done
      done
    }
    v=%{nv-version}
    inlib libEGL_nvidia.so.$v libEGL_nvidia.so.0
    inlib libGLESv2_nvidia.so.$v libGLESv2_nvidia.so.2
    inlib libGLESv1_CM_nvidia.so.$v libGLESv1_CM_nvidia.so.1
    inlib libGLX_nvidia.so.$v libGLX_nvidia.so.0
    for f in eglcore glcore glsi gpucomp tls glvkspirv rtcore; do
      inlib libnvidia-$f.so.$v libnvidia-$f.so.$v
    done
    inlib libnvidia-allocator.so.$v libnvidia-allocator.so.1 gbm/nvidia-drm_gbm.so
    inlib libnvidia-egl-gbm.so.1.1.3 libnvidia-egl-gbm.so.1
    inlib libnvidia-egl-wayland.so.1.1.20 libnvidia-egl-wayland.so.1
    inlib libnvidia-egl-wayland2.so.1.0.2 libnvidia-egl-wayland2.so.1
    inlib libnvidia-ml.so.$v libnvidia-ml.so.1
    inlib libcuda.so.$v libcuda.so.1 libcuda.so
    inlib libnvidia-ptxjitcompiler.so.$v libnvidia-ptxjitcompiler.so.1
    inlib libnvidia-nvvm.so.$v libnvidia-nvvm.so.4
    inlib libnvidia-nvvm70.so.4 libnvidia-nvvm70.so.4
    inlib libnvcuvid.so.$v libnvcuvid.so.1
    inlib libnvidia-encode.so.$v libnvidia-encode.so.1
    inlib libnvidia-opticalflow.so.$v libnvidia-opticalflow.so.1
    echo "%{bindir}/nvidia-smi /usr/bin/nvidia-smi" >> "${list}"
    echo "%{libdir}/GL/default/share/glvnd/egl_vendor.d/10_nvidia.json /usr/share/glvnd/egl_vendor.d/10_nvidia.json" >> "${list}"
    echo "%{libdir}/GL/default/lib/vulkan/icd.d/nvidia_icd.json /usr/share/vulkan/icd.d/nvidia_icd.json" >> "${list}"
    for f in 09_nvidia_wayland2.json 10_nvidia_wayland.json 15_nvidia_gbm.json; do
      echo "%{datadir}/egl/egl_external_platform.d/$f /usr/share/egl/egl_external_platform.d/$f" >> "${list}"
    done
    for f in nvidia-application-profiles-$v-rc nvidia-application-profiles-$v-key-documentation; do
      echo "%{datadir}/nvidia/$f /usr/share/nvidia/$f" >> "${list}"
    done
    # Every library installed is in the list, and every listed file is
    # installed.
    for f in "${lib}"/*.so*; do
      [ -L "$f" ] || grep -q "^%{libdir}/${f##*/} " "${list}" || { echo "${f##*/} is not in nvidia.mounts" >&2; exit 1; }
    done
    while read -r host inside; do
      [ -f "%{install-root}${host}" ] || { echo "nvidia.mounts names ${host}, which is not installed" >&2; exit 1; }
    done < "${list}"
    find "%{install-root}" -type f -exec sha256sum {} + | sed "s|%{install-root}||"
    find "%{install-root}" -type l -printf '%p -> %l\n' | sed "s|%{install-root}||"
