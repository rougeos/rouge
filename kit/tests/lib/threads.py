"""A program's threads, as the kernel has them."""
import os


def of_threads(pid, name):
    """What each thread's file `name` under /proc says, by the thread's id. A thread that ends while
    they are read is left out: its file is gone, or can be opened and no longer read. Any other error
    is the caller's, or a check that counts something would count nothing and pass."""
    out = {}
    for tid in os.listdir(f"/proc/{pid}/task"):
        try:
            with open(f"/proc/{pid}/task/{tid}/{name}") as f:
                out[tid] = f.read()
        except (FileNotFoundError, ProcessLookupError):
            pass
    return out


def threads_of(pid):
    """Each thread's name, and its voluntary and other switches, by the thread's id."""
    out = {}
    for tid, text in of_threads(pid, "status").items():
        said = dict(l.split(":", 1) for l in text.splitlines() if ":" in l)
        out[tid] = (said["Name"].strip(), int(said["voluntary_ctxt_switches"]), int(said["nonvoluntary_ctxt_switches"]))
    return out


def switches(pid):
    """How often each thread was switched, by its own wish or not, by the thread's id."""
    return {tid: voluntary + others for tid, (_, voluntary, others) in threads_of(pid).items()}
