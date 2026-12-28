A small NTFS volume as another computer leaves it, for G29 (`os/tests/integrity_session.py`). The image has no program that makes one, and what the kernel's driver writes would only show that it agrees with itself.

Made with ntfsprogs 2026.2.25, which shares no code with that driver, in a UTF-8 locale:

```
truncate -s 2M volume.img
mkntfs -q -F -Q -L NAMES -s 512 -p 2048 -H 255 -S 63 volume.img
echo "from another computer" > text
ntfscp -q volume.img text "Grüße Zürich 你好 😀.txt"
echo NTF01-1 > who
ntfscp -q volume.img who who.txt
{ printf wake; head -c 8188 /dev/zero; } > old
ntfscp -q volume.img old hiberfil.sys
blank() { dd if=/dev/zero of=volume.img bs=1 conv=notrunc status=none seek="$1" count="$2"; }
blank 84 426; blank 512 7680; blank $((2097152 - 512 + 84)) 426
xz --delta=dist=2 --lzma2=preset=9e,lc=0,lp=1,pb=1 volume.img
```

`-p` says that it begins at sector 2048 of its disk, where the test puts it. `blank` takes out the code for starting a computer that `mkntfs` puts there, which is its makers' and under another licence; no driver reads it. The names are on it in UTF-16, as Windows writes them.

`hiberfil.sys` is where Windows keeps its state while it sleeps. This one is used up: it begins with `wake`. The test turns that into `hibr` for a Windows that still sleeps. No real Windows has written either; which words it uses is from public descriptions (`os/services/disks/src/asleep.rs`).
