# Computing on the card from a container that has no CUDA toolkit
# (lab/gpu-container.sh): CUDA's driver library alone, a kernel written in
# PTX that adds 7 to each of 1024 numbers, and the result compared.
import ctypes as c

PTX = b"""
.version 6.4
.target sm_75
.address_size 64
.visible .entry add7(.param .u64 data)
{
    .reg .u64 %rd<2>;
    .reg .u32 %r<2>;
    ld.param.u64 %rd0, [data];
    mov.u32 %r0, %tid.x;
    mul.wide.u32 %rd1, %r0, 4;
    add.u64 %rd0, %rd0, %rd1;
    ld.global.u32 %r1, [%rd0];
    add.u32 %r1, %r1, 7;
    st.global.u32 [%rd0], %r1;
    ret;
}
"""

cuda = c.CDLL("libcuda.so.1")


def call(name, *args):
    rc = getattr(cuda, name)(*args)
    if rc:
        raise SystemExit(f"{name} failed: {rc}")


call("cuInit", 0)
dev, ctx, mod, fn = c.c_int(), c.c_void_p(), c.c_void_p(), c.c_void_p()
call("cuDeviceGet", c.byref(dev), 0)
name = c.create_string_buffer(128)
call("cuDeviceGetName", name, 128, dev)
call("cuCtxCreate_v2", c.byref(ctx), 0, dev)
call("cuModuleLoadData", c.byref(mod), PTX)
call("cuModuleGetFunction", c.byref(fn), mod, b"add7")
N = 1024
values = (c.c_uint32 * N)(*range(N))
mem = c.c_uint64()
call("cuMemAlloc_v2", c.byref(mem), c.c_size_t(4 * N))
call("cuMemcpyHtoD_v2", mem, values, c.c_size_t(4 * N))
params = (c.c_void_p * 1)(c.cast(c.byref(mem), c.c_void_p))
call("cuLaunchKernel", fn, 1, 1, 1, N, 1, 1, 0, None, params, None)
call("cuCtxSynchronize")
back = (c.c_uint32 * N)()
call("cuMemcpyDtoH_v2", back, mem, c.c_size_t(4 * N))
if list(back) != [i + 7 for i in range(N)]:
    raise SystemExit("the card's answer is wrong")
print(f"computed on {name.value.decode()}")
