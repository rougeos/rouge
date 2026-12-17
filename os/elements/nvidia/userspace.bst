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
#   platforms. Not CUDA, OpenCL, video, VDPAU or the Vulkan layers file.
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
             libnvidia-tls libnvidia-glvkspirv libnvidia-rtcore libnvidia-allocator; do
      put 755 "${f}.so.%{nv-version}" "${lib}"
    done
    ln -s libEGL_nvidia.so.%{nv-version} "${lib}/libEGL_nvidia.so.0"
    ln -s libGLESv2_nvidia.so.%{nv-version} "${lib}/libGLESv2_nvidia.so.2"
    ln -s libGLESv1_CM_nvidia.so.%{nv-version} "${lib}/libGLESv1_CM_nvidia.so.1"
    ln -s libGLX_nvidia.so.%{nv-version} "${lib}/libGLX_nvidia.so.0"
    ln -s libnvidia-allocator.so.%{nv-version} "${lib}/libnvidia-allocator.so.1"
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
    find "%{install-root}" -type f -exec sha256sum {} + | sed "s|%{install-root}||"
    find "%{install-root}" -type l -printf '%p -> %l\n' | sed "s|%{install-root}||"
