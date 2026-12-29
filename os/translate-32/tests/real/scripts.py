# The interpreter's part that needs no test suite: threads, processes, shared memory, sockets, a database.
import array, concurrent.futures, hashlib, json, mmap, multiprocessing, os, signal, socket, sqlite3, subprocess, threading, zlib

def work(i):
    return hashlib.sha256(bytes([i % 251]) * 100000).hexdigest()

def child(queue, i):
    queue.put((i, work(i)))

with concurrent.futures.ThreadPoolExecutor(8) as pool:
    print("threads", hashlib.sha256("".join(pool.map(work, range(400))).encode()).hexdigest())
context = multiprocessing.get_context("fork")
with context.Pool(4) as pool:
    print("pool", hashlib.sha256("".join(pool.map(work, range(200))).encode()).hexdigest())
queue = context.Queue()
children = [context.Process(target=child, args=(queue, i)) for i in range(16)]
for c in children:
    c.start()
print("queue", sorted(queue.get() for _ in children)[-1])
for c in children:
    c.join()
print("exits", sorted({c.exitcode for c in children}))
print("spawned", sum(int(subprocess.run(["/bin/sh", "-c", f"echo {i}"], capture_output=True, check=True).stdout) for i in range(300)))
db = sqlite3.connect("base.db")
db.execute("create table t(a integer, b text)")
db.executemany("insert into t values (?,?)", ((i, str(i) * 3) for i in range(100000)))
db.commit()
print("sqlite", db.execute("select count(*), sum(a), max(b) from t").fetchone())
with mmap.mmap(-1, 1 << 24) as m:
    m.write(b"x" * (1 << 24))
    if os.fork() == 0:
        m[:4] = b"mine"
        os._exit(0)
    os.wait()
    print("shared", m[:8])
one, other = socket.socketpair()
thread = threading.Thread(target=lambda: [other.sendall(b"y" * 65536) for _ in range(200)] and other.shutdown(socket.SHUT_WR))
thread.start()
total = 0
while part := one.recv(1 << 16):
    total += len(part)
thread.join()
print("socket", total)
seen = []
signal.signal(signal.SIGALRM, lambda *_: seen.append(1))
signal.setitimer(signal.ITIMER_REAL, 0.001, 0.001)
while len(seen) < 500:
    zlib.compress(b"z" * 10000)
signal.setitimer(signal.ITIMER_REAL, 0)
print("signals", len(seen) >= 500)
print("floats", sum(array.array("d", (i ** 0.5 for i in range(1000000)))))
print("size", json.dumps([len(os.listdir("/proc/self/task")), 8 * __import__("struct").calcsize("P")]))
