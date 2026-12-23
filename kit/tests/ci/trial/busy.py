"""Trial only (T1111): N busy processes beside a command, from its start to its end."""
import subprocess, sys
busy = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(int(sys.argv[1]))]
try:
    sys.exit(subprocess.run(sys.argv[2:]).returncode)
finally:
    for p in busy:
        p.kill()
