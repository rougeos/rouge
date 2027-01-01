"""The two machines Preview's installed check runs on (T103), behind one small surface: a root
shell, a folder pushed in, and QEMU's QMP socket for the keyboard, pointer and screen."""
import io
import os
import subprocess
import tarfile
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))


class Mac:
    """A machine of os/tools/mac-vm that is already started (MAC_VM_DIR, MAC_VM_SSH_PORT)."""

    def __init__(self):
        self.qmp = os.path.join(os.environ["MAC_VM_DIR"], "qmp.sock")
        self.tool = os.path.join(REPO, "os/tools/mac-vm")

    def sh(self, command, timeout=600):
        r = subprocess.run([self.tool, "ssh", command], capture_output=True, text=True, timeout=timeout, stdin=subprocess.DEVNULL)
        return r.returncode, r.stdout + r.stderr

    def push(self, folder, there):
        tar = subprocess.run(["tar", "--no-xattrs", "--no-mac-metadata", "-C", folder, "-cf", "-", "."], capture_output=True, check=True).stdout
        subprocess.run([self.tool, "ssh", f"mkdir -p {there} && tar --no-same-owner -C {there} -xf -"], input=tar, check=True, timeout=300)


class Hosted:
    """A vmtest.VM booted by the job on a hosted runner."""

    def __init__(self, vm, qmp, lib):
        self.vm, self.qmp, self.lib = vm, qmp, lib

    def sh(self, command, timeout=600):
        return self.vm.run(command, timeout=timeout)

    def push(self, folder, there):
        with tempfile.NamedTemporaryFile(suffix=".tar") as f:
            with tarfile.open(f.name, "w:gz") as tar:
                tar.add(folder, arcname=".")
            self.vm.run(f"mkdir -p {there}", check=True)
            self.lib.push_file(self.vm, f.name, f"{there}/.pushed.tgz")
            self.vm.run(f"tar --no-same-owner -C {there} -xzf {there}/.pushed.tgz", check=True)
