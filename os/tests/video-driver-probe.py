"""Asks the libva of wherever it runs for the driver that LIBVA_DRIVER_NAME names, on a graphics
card's file, and prints what it got (os/tools/video-driver-check).

    python3 -I video-driver-probe.py /dev/dri/renderD128

One line: `probe: initialize=N vendor=... profiles=...`. libva says on the standard error which file
it opened.
"""
import ctypes
import os
import sys

va = ctypes.CDLL("libva.so.2")
drm = ctypes.CDLL("libva-drm.so.2")
drm.vaGetDisplayDRM.restype = ctypes.c_void_p
va.vaQueryVendorString.restype = ctypes.c_char_p
for function in (va.vaInitialize, va.vaQueryVendorString, va.vaMaxNumProfiles, va.vaQueryConfigProfiles, va.vaTerminate):
    function.argtypes = None

card = os.open(sys.argv[1], os.O_RDWR)
display = ctypes.c_void_p(drm.vaGetDisplayDRM(card))
major, minor = ctypes.c_int(), ctypes.c_int()
status = va.vaInitialize(display, ctypes.byref(major), ctypes.byref(minor))
vendor, profiles = "-", []
if status == 0:
    vendor = va.vaQueryVendorString(display).decode()
    room = (ctypes.c_int * va.vaMaxNumProfiles(display))()
    count = ctypes.c_int()
    assert va.vaQueryConfigProfiles(display, room, ctypes.byref(count)) == 0, "no list of profiles"
    profiles = sorted(room[: count.value])
    va.vaTerminate(display)
print(f"probe: initialize={status} vendor={vendor!r} profiles={profiles}")
