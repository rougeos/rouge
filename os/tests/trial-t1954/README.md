# A trial, not for main (T1954)

The prototype of a translator for 32-bit programs, in a real Flatpak sandbox on the TEST image. It runs by hand only:

    gh workflow run accounts.yml --ref base/t1954-translator -f run-id=BASE_RUN -f mode=full -f 'parts=["T32"]'

`payload.sh` builds the programs on the runner into a small disk, `guest.py` runs in the test machine, `trial.py` is the part of `os/tests/accounts.py`.
