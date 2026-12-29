# rouge-cable-write

Writes which wired card has which place into systemd-networkd's settings (T2345;
[spec 42](../../../specs/42-networks.md)). `rouge-network` asks over a socket; one request a
connection, one line: `give CARD SLOT`, `again CARD`, `free SLOT`. The answer is
`ok` or `no WHY`. The card's name, kind and addresses it reads from networkd: nothing that the
caller sends goes into a file.

It runs as a user of its own. What that user may do is the base's (`rouge/networkd.bst`): write
the eight folders, read the links, have networkd read its files again. Its socket
is there only while the computer's cables are networkd's: `rouge-network-word` starts it then (spec 42, "Two managers in one image").

Who may not reach the socket: an app never sees it, and any user but `rouge-network` is refused, by
the socket's mode and again by the program.

The check of what it writes and refuses: `python3 -I os/tests/test_cable_write.py`.
