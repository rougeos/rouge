#!/usr/bin/env python3
"""Unit tests of os/files/machine-area/tpm-expected: when a TPM is waited
for and when it is not (task T260). Each case is a made-up /sys under a
temporary folder, read through ROUGE_TPM_EXPECTED_ROOT.

The case that must never change: a machine whose firmware reports a TPM
whose device is not there yet is waited for ("firmware"), as before.

    python3 -I os/tests/test_machine_id.py
"""
import os
import subprocess
import tempfile
import unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "machine-area", "tpm-expected")
VAR = "sys/firmware/efi/efivars/LoaderTpm2ActivePcrBanks-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f"


def efivar(text):
    """An EFI variable as efivarfs shows it: four bytes of attributes, then
    the value, here UTF-16 text as systemd-boot writes it, with its NUL."""
    return b"\x06\x00\x00\x00" + (text + "\0").encode("utf-16-le")


class TpmExpected(unittest.TestCase):
    def run_with(self, files):
        with tempfile.TemporaryDirectory() as root:
            for path, content in files.items():
                p = os.path.join(root, path)
                os.makedirs(os.path.dirname(p), exist_ok=True)
                if content is None:
                    os.makedirs(p, exist_ok=True)
                else:
                    with open(p, "wb") as f:
                        f.write(content)
            r = subprocess.run(["sh", SCRIPT], env={"ROUGE_TPM_EXPECTED_ROOT": root, "PATH": os.environ["PATH"]},
                               capture_output=True, text=True)
            return r.returncode, r.stdout.strip()

    # Waited for.
    def test_device_there(self):
        self.assertEqual(self.run_with({"sys/class/tpmrm/tpmrm0": b"", VAR: efivar("0x00000000")}), (0, "present"))

    def test_firmware_reports_one_not_ready_yet(self):
        # The device is not there yet (its driver may still be loading): waited for.
        self.assertEqual(self.run_with({"sys/class/tpmrm": None, VAR: efivar("0x0000000f")}), (0, "firmware"))

    def test_firmware_too_old_to_say_which_banks(self):
        self.assertEqual(self.run_with({VAR: efivar("0xffffffff")}), (0, "firmware"))

    def test_device_tree_tpm(self):
        files = {VAR: efivar("0x00000000"),
                 "sys/firmware/devicetree/base/soc/spi@0/tpm@0/compatible": b"infineon,slb9670\0tcg,tpm_tis-spi\0"}
        self.assertEqual(self.run_with(files), (0, "device-tree"))

    def test_no_loader_word_acpi_table(self):
        self.assertEqual(self.run_with({"sys/firmware/acpi/tables/TPM2": b"TPM2"}), (0, "acpi"))

    def test_no_loader_word_event_log(self):
        self.assertEqual(self.run_with({"sys/kernel/security/tpm0/binary_bios_measurements": b"x"}), (0, "event-log"))

    def test_nothing_known(self):
        self.assertEqual(self.run_with({}), (0, "unknown"))

    def test_unreadable_loader_word_falls_through(self):
        self.assertEqual(self.run_with({VAR: efivar("banana"), "sys/firmware/acpi/tables/TPM2": b"TPM2"}), (0, "acpi"))
        self.assertEqual(self.run_with({VAR: efivar("banana")}), (0, "unknown"))

    # Not waited for.
    def test_loader_says_none(self):
        rc, out = self.run_with({VAR: efivar("0x00000000"), "sys/class/tpmrm": None})
        self.assertEqual(rc, 1)
        self.assertTrue(out.startswith("none"), out)

    def test_device_tree_without_the_loader_word(self):
        f = "sys/firmware/devicetree/base/tpm@0/compatible"
        self.assertEqual(self.run_with({f: b"tcg,tpm-tis-mmio\0"}), (0, "device-tree"))

    def test_loader_says_none_but_acpi_has_a_tpm2_table(self):
        # A firmware that does not give its TPM protocol to the loader (or has
        # no active bank) but describes a TPM in ACPI: the kernel makes the
        # device a moment later. Waited for, as before: "none" needs every
        # fact to say no. (systemd's efi_has_tpm2 trusts the loader's 0 alone;
        # this is stricter on purpose. The cost: edk2 on arm64, which can
        # publish the table with no TPM, waits as it did before T260.)
        rc, out = self.run_with({VAR: efivar("0x00000000"), "sys/firmware/acpi/tables/TPM2": b"TPM2"})
        self.assertEqual(rc, 0)
        self.assertTrue(out.startswith("acpi"), out)

    def test_loader_says_none_but_the_event_log_is_there(self):
        rc, out = self.run_with({VAR: efivar("0x00000000"),
                                 "sys/kernel/security/tpm0/binary_bios_measurements": b"x"})
        self.assertEqual(rc, 0)
        self.assertTrue(out.startswith("event-log"), out)

    def test_loader_silent_and_no_acpi_table_but_event_log(self):
        rc, out = self.run_with({"sys/firmware/acpi/tables/DSDT": b"x",
                                 "sys/kernel/security/tpm0/binary_bios_measurements": b"x"})
        self.assertEqual(rc, 0)

    def test_acpi_without_tpm2_table(self):
        rc, out = self.run_with({"sys/firmware/acpi/tables/DSDT": b"x"})
        self.assertEqual(rc, 1)
        self.assertTrue(out.startswith("none"), out)


if __name__ == "__main__":
    unittest.main(verbosity=2)
