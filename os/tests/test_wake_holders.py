"""os/tools/wake-holders on a made-up sysfs: what a PC with a Thunderbolt port
and two USB keyboards holds, and what the list must not take."""
import contextlib
import io
import os
import runpy
import tempfile
import unittest

TOOL = runpy.run_path(os.path.join(os.path.dirname(os.path.realpath(__file__)), "..", "tools", "wake-holders"))
RULE = runpy.run_path(os.path.join(os.path.dirname(os.path.realpath(__file__)), "..", "files", "sleep", "rouge-wake-asked"))


class Asked(unittest.TestCase):
    """What the udev rule writes for a card, from its .link file and drop-ins."""

    def asks(self, *files):
        with tempfile.TemporaryDirectory() as root:
            paths = []
            for i, content in enumerate(files):
                paths.append(f"/{i}:x.conf")
                with open(root + paths[-1], "w") as f:
                    f.write(content + "\n")
            # As udev holds them: a ":" in a drop-in's path is escaped.
            properties = {"ID_NET_LINK_FILE": paths[0] if paths else "",
                          "ID_NET_LINK_FILE_DROPINS": ":".join(p.replace(":", "\\x3a") for p in paths[1:])}
            return RULE["asks"](properties, root)

    def test_the_file(self):
        self.assertFalse(self.asks())
        self.assertFalse(self.asks("[Link]\nNamePolicy=path"))
        self.assertTrue(self.asks("[Link]\nWakeOnLan = magic"))
        self.assertTrue(self.asks("[Link]\nWakeOnLan=phy magic\nWakeOnLan=bogus"))
        for value in ("[Link]\nWakeOnLan=off", "[Link]\nWakeOnLan=bogus", "[Link]\n#WakeOnLan=magic",
                      "[Match]\nWakeOnLan=magic", "[Link]\nWakeOnLan=magic\nWakeOnLan="):
            self.assertFalse(self.asks(value), value)

    def test_drop_ins(self):
        base, magic = "[Link]\nNamePolicy=path", "[Link]\nWakeOnLan=magic"
        self.assertTrue(self.asks(base, magic))
        self.assertFalse(self.asks(magic, "[Link]\nWakeOnLan=off"))
        self.assertFalse(self.asks(magic, "[Link]\nWakeOnLan="))
        self.assertTrue(self.asks(magic, "[Link]\nWakeOnLan=off", magic))
        self.assertTrue(self.asks("[Link]\nWakeOnLan=off", magic))


class WakeHolders(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = self.tmp.name
        self.count = 0

    def write(self, path, content):
        full = os.path.join(self.root, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w") as f:
            f.write(content + "\n")

    def device(self, subsystem, driver="", name="", files={}):
        self.count += 1
        d = f"sys/devices/d{self.count}/{name or 'dev'}"
        self.write(f"{d}/power/wakeup", "enabled")
        for link, target in (("subsystem", subsystem), ("driver", driver)):
            if target:
                os.symlink(f"/nowhere/{target}", os.path.join(self.root, d, link))
        for path, content in files.items():
            self.write(f"{d}/{path}", content)
        return d

    def card(self, link_file):
        n = self.count + 1
        self.device("pci", "r8169", files={"class": "0x020000", f"net/eth{n}/ifindex": str(n)})
        self.write(f"run/udev/data/n{n}", f"E:ID_NET_LINK_FILE={link_file}")

    def usb(self, *interfaces):
        files = {}
        for i, triple in enumerate(interfaces):
            for f, v in zip(("bInterfaceClass", "bInterfaceSubClass", "bInterfaceProtocol"), triple.split()):
                files[f"1-1:1.{i}/{f}"] = v
        self.device("usb", "usb", files=files)

    def run_tool(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            status = TOOL["main"](["wake-holders", "--root", self.root])
        return status, out.getvalue()

    def test_a_pc(self):
        self.device("pci", "pcieport", files={"class": "0x060400"})
        self.device("pci", "xhci_hcd", files={"class": "0x0c0330"})
        self.device("pci", "thunderbolt", files={"class": "0x088000"})
        self.device("thunderbolt", name="domain0")
        self.device("thunderbolt", name="0-0")
        self.device("platform", "acpi-button")
        self.device("platform", "acpi-button")
        self.device("platform", "acpi-tad")
        self.device("platform", name="alarmtimer.0.auto")
        self.device("pnp", "rtc_cmos")
        self.device("platform", "rtc-efi", files={"rtc/rtc0/name": "rtc-efi"})
        self.device("platform", "intel-hid")
        self.write("usr/lib/systemd/network/50-test.link", "[Link]\nWakeOnLan=magic")
        self.card("/usr/lib/systemd/network/50-test.link")
        self.usb("03 01 01", "03 01 02", "08 06 50")
        self.usb("03 01 01")
        status, out = self.run_tool()
        self.assertEqual((status, out.count("NOT LISTED")), (0, 0), out)
        self.assertEqual(out.count("\nlisted") + out.startswith("listed"), 15, out)

    def test_not_listed(self):
        self.write("usr/lib/systemd/network/99-default.link", "[Link]\nNamePolicy=path")
        self.card("/usr/lib/systemd/network/99-default.link")
        self.usb("03 01 02")
        self.device("i2c", "i2c_hid_acpi")
        self.device("serio", "psmouse")
        status, out = self.run_tool()
        self.assertEqual((status, out.count("NOT LISTED")), (1, 4), out)


if __name__ == "__main__":
    unittest.main()
