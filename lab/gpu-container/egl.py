# Drawing on the card from a container, with no screen
# (lab/gpu-container.sh): on each EGL device, a green triangle over a red
# picture, drawn by the GPU's shaders and read back. Prints one line a
# device; succeeds when a device whose renderer's name holds the argument
# (any device, with none) drew it.
import ctypes as c
import sys

egl, gl = c.CDLL("libEGL.so.1"), c.CDLL("libGLESv2.so.2")
P = c.c_void_p
for f in ("eglGetProcAddress", "eglCreatePbufferSurface", "eglCreateContext"):
    getattr(egl, f).restype = P
gl.glGetString.restype = c.c_char_p


def ints(*v):
    return (c.c_int32 * len(v))(*v)


query = c.CFUNCTYPE(c.c_uint, c.c_int32, c.POINTER(P), c.POINTER(c.c_int32))(egl.eglGetProcAddress(b"eglQueryDevicesEXT"))
display = c.CFUNCTYPE(P, c.c_uint, P, P)(egl.eglGetProcAddress(b"eglGetPlatformDisplayEXT"))
devices, count = (P * 16)(), c.c_int32()
if not query(16, devices, c.byref(count)):
    raise SystemExit("no EGL devices")

wanted, drawn = (sys.argv[1] if len(sys.argv) > 1 else ""), False
for i in range(count.value):
    dpy = P(display(0x313F, devices[i], None))  # EGL_PLATFORM_DEVICE_EXT
    if not egl.eglInitialize(dpy, None, None):
        print(f"device {i}: does not initialize")
        continue
    config, n = P(), c.c_int32()
    egl.eglChooseConfig(dpy, ints(0x3033, 1, 0x3040, 4, 0x3038), c.byref(config), 1, c.byref(n))
    egl.eglBindAPI(0x30A0)
    surface = P(egl.eglCreatePbufferSurface(dpy, config, ints(0x3057, 64, 0x3056, 64, 0x3038)))
    context = P(egl.eglCreateContext(dpy, config, None, ints(0x3098, 2, 0x3038)))
    if not n.value or not egl.eglMakeCurrent(dpy, surface, surface, context):
        print(f"device {i}: no context")
        continue
    program = gl.glCreateProgram()
    for kind, source in ((0x8B31, b"attribute vec2 p; void main() { gl_Position = vec4(p, 0.0, 1.0); }"),
                         (0x8B30, b"void main() { gl_FragColor = vec4(0.0, 1.0, 0.0, 1.0); }")):
        shader = gl.glCreateShader(kind)
        gl.glShaderSource(shader, 1, (c.c_char_p * 1)(source), None)
        gl.glCompileShader(shader)
        gl.glAttachShader(program, shader)
    gl.glBindAttribLocation(program, 0, b"p")
    gl.glLinkProgram(program)
    gl.glUseProgram(program)
    gl.glViewport(0, 0, 64, 64)
    gl.glClearColor(c.c_float(1), c.c_float(0), c.c_float(0), c.c_float(1))
    gl.glClear(0x4000)
    corners = (c.c_float * 6)(-1, -1, 3, -1, -1, 3)
    gl.glVertexAttribPointer(0, 2, 0x1406, 0, 0, corners)
    gl.glEnableVertexAttribArray(0)
    gl.glDrawArrays(4, 0, 3)
    pixel = (c.c_ubyte * 4)()
    gl.glReadPixels(32, 32, 1, 1, 0x1908, 0x1401, pixel)
    renderer = (gl.glGetString(0x1F01) or b"?").decode()
    ok = list(pixel) == [0, 255, 0, 255]
    print(f"device {i}: {renderer}: {'drew the triangle' if ok else 'read ' + str(list(pixel))}")
    drawn = drawn or (ok and wanted in renderer)
sys.exit(0 if drawn else 1)
