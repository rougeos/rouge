# The development image's keys: what the owner does

Once, about a minute, on your Mac (D476). From a checkout of the repository, with `gh` signed in as an owner of it:

    os/tools/dev-keys simple ~/rouge-dev-keys

It asks nothing. Then:

1. Add `~/rouge-dev-keys/PRIVATE-rouge-dev-keys.txt` to your password manager.
2. Delete that file. The last line that the command prints does it.
3. Tell the coordinator, who takes `~/rouge-dev-keys/public`: certificates and fingerprints, no private key.

It also puts three secrets into GitHub (`DEV_DB_KEY`, `DEV_MODULE_KEY`, `DEV_SIGN_KEY`). The old ones have other names and stay until the test PC has moved.

**If it says NOT FINISHED**, delete what it lists and run it again.

**Later, to replace the signing keys**, save the file from the password manager into a folder, and name that folder instead of the stick in `next` below. Delete the file again afterwards.

## The longer way: two sticks, two passphrases

The same set, with each root locked on a stick of its own. Not needed for the development image.

Once, about 10 minutes, on your Mac, in Terminal with no agent in it.

**Have ready**

- Two places for the roots, outside any checkout: best two USB sticks (or one stick and another disk).
- Two passphrases, one for each, of at least 16 characters (five or six words). Write each down and keep it apart from its stick. Nothing can recover one.
- `gh` signed in as an owner of the repository (`gh auth status`).

**Run**, from a checkout of the repository:

    os/tools/dev-keys new /Volumes/STICK-1/rouge /Volumes/STICK-2/rouge ~/rouge-dev-public

**You are asked**, for root 1 and then root 2: `Passphrase for root N:`, `Again:`, and `Passphrase for root N once more, to check that the file opens:`. Nothing shows as you type. The script itself runs for under a minute.

**You get**

- On the sticks: `rouge-dev-root-1.locked` and `rouge-dev-root-2.locked`. Put them away, apart. Each holds that holder's keys for starting a computer and, apart from them, for images, so that a key that signs images can never start a computer.
- In GitHub: the secrets `DEV_DB_KEY`, `DEV_MODULE_KEY` and `DEV_SIGN_KEY`. The old ones stay until the test PC has moved.
- In `~/rouge-dev-public`: the public certificates, at their places in the repository.

**Hand over** the folder `~/rouge-dev-public` to the coordinator: it holds certificates and fingerprints, and no private key.

**If it says NOT FINISHED**, delete what it lists and run it again. Nothing from the stopped run is used. If it says a set is there already, delete nothing.

**Later, to replace the signing keys** (one leaked, or an old release must not start again), with one stick:

    os/tools/dev-keys next /Volumes/STICK-1/rouge PATH/TO/CHECKOUT

It asks for that root's passphrase, sets the secrets `DEV_DB_KEY`, `DEV_MODULE_KEY` and `DEV_SIGN_KEY` again, and writes the new certificates (the module key's included), the withdrawal notice and the new `gen-N` of the image's policy into the checkout. Commit them together and at once: until they are on `main`, its builds fail. If it says NOT FINISHED, run it again.

Then keep this order: `main`'s image first, then the Mac's (a run of the Mac's image alone fails until `main` has published an image signed with the new key).
