# The development image's keys: what the owner does

## Replacing the signing keys

About two minutes, on your Mac, in Terminal with no agent in it. The coordinator names the folder (`CHECKOUT` below).

1. Save `PRIVATE-rouge-dev-keys.txt` from your password manager into `~/rouge-dev-keys/`.
2. Run `CHECKOUT/os/tools/dev-keys next ~/rouge-dev-keys CHECKOUT`. It asks nothing.
3. You see which generation `main` is at, three lines `secret DEV_…_2 set in environment …`, then `Generation 2.` and a list of fingerprints (the number is 2 the first time, then 3, and so on).
4. Run `rm ~/rouge-dev-keys/PRIVATE-rouge-dev-keys.txt`, and tell the coordinator.

If it says NOT FINISHED, run it again. If it stops for another reason, do nothing and give the coordinator its words: `main` goes on signing as before.

## The first time

Once, about a minute, on your Mac (D476). From a checkout of the repository, with `gh` signed in as an owner of it:

    os/tools/dev-keys simple ~/rouge-dev-keys

It asks nothing. Then:

1. Add `~/rouge-dev-keys/PRIVATE-rouge-dev-keys.txt` to your password manager.
2. Delete that file. The last line that the command prints does it.
3. Tell the coordinator, who takes `~/rouge-dev-keys/public`: certificates and fingerprints, no private key.

It also puts three secrets into GitHub: `DEV_DB_KEY_1` and `DEV_MODULE_KEY_1` in the environment `dev-boot-signing`, `DEV_SIGN_KEY_1` in `dev-image-signing`. The set in use today was made before the names had a number (`DEV_DB_KEY` and `DEV_MODULE_KEY` in `lab-signing`, `DEV_SIGN_KEY`); its first replacement ends that.

**If it says NOT FINISHED**, delete what it lists and run it again.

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
- In GitHub: the secrets `DEV_DB_KEY_1`, `DEV_MODULE_KEY_1` and `DEV_SIGN_KEY_1`.
- In `~/rouge-dev-public`: the public certificates, at their places in the repository.

**Hand over** the folder `~/rouge-dev-public` to the coordinator: it holds certificates and fingerprints, and no private key.

**If it says NOT FINISHED**, delete what it lists and run it again. Nothing from the stopped run is used. If it says a set is there already, delete nothing.

**Later, to replace the signing keys** (one leaked, or an old release must not start again): as at the top, with a stick's folder in place of `~/rouge-dev-keys`. It asks for that root's passphrase.

## Replacing the keys: the coordinator's part

A generation's secrets have its number in their names, and each workflow reads the number that its own commit's `os/files/image-policy/keys/generation` holds. So `next` writes over nothing that `main` reads: `main` signs with the last generation until the commit with the new certificates is on it, and a run that started before that commit keeps reading the last generation's secrets.

`next` refuses, with nothing changed, unless: the environments `dev-boot-signing` (runs of `main` and `base/*`) and `dev-image-signing` (`main`) are there with exactly those branch rules; the checkout's workflows read the secrets that it writes; nothing under the image's policy and the notices is changed and not committed; and the checkout is at `main`'s generation. It says which secrets of the new generation GitHub holds already. After a stop it can be started again from whatever was left; started again after it ended well, it refuses.

For whoever adds a secret later: a workflow that builds a secret's name (`secrets[format(…)]`) hands its job every secret of its environment, of the repository and of the organization, so a secret added to any of those three is within that job's reach.

`next` renews the boot key, the module key and the image key, and writes the notice that withdraws the last boot key. It writes the certificates, `gen-N` in the image's policy and the notice into the checkout. Those files are one commit.

- An image carries the notice. Sealed with other keys (the tests, the arm64 development image, a variant's) the notice is left out: it is for computers that hold our keys.
- A computer on the last generation takes the new image (its key names every generation up to its own), and from then on refuses images that the last key signed.
- A variant's image is published after `main`'s: a run of the variant alone fails until `main` has published an image signed with the new key.

### The first raise (T2576): from `lab-signing` to `dev-boot-signing`

1. Coordinator: make the environment `dev-boot-signing` with the branch rule `main` and `base/*`. It is empty and nothing on `main` names it. This comes before any run of a workflow that names it: GitHub would make it with no rule.
2. Coordinator: the branch with the new names, on `main`'s newest commit, in a worktree. It is not merged: `main` would find no secrets.
3. Owner: the four steps at the top, with that worktree as `CHECKOUT`.
4. Coordinator: commit what `next` wrote, on that branch, with `[skip ci]`; push; start `base` by hand on the branch with `dev-seal`. It seals with the new boot and module keys from `dev-boot-signing` and checks them against the certificates. The image key can be tried on `main` only.
5. Coordinator: merge to `main` and push at once. A run of `main` in progress is not cancelled: it ends with the last generation, and the merge's run waits for it. Its job `signing keys` says in the first minute if a secret is missing. From here go forward only: a computer that took the new image refuses an older one.
6. Coordinator: the test PC (below), then the Mac's image.
7. Coordinator, when the test PC runs the new image and no run of an older commit of `main` is queued or in progress: delete the environment `lab-signing` (its secrets go with it) and the secret `DEV_SIGN_KEY` of `dev-image-signing`. A run of an old commit cannot be repeated after that.

### On the test PC

Secure Boot is off there and its firmware holds only the maker's keys, so this shows the update half. Before the first step, check that `lab/plug.sh watts` answers and `lab/kvm.sh shot` gives a picture.

| Step | What must be seen | Way back |
| --- | --- | --- |
| `lab/update.sh --status`; `grep -o 'gen-[0-9]*' /etc/containers/policy.json`; note the version tag of the last image of the old generation | `gen-1`, the old signer | nothing changes |
| `lab/update.sh` (the machine may have taken it by its timer already) | the new image runs; `gen-2`; the signer differs; accounts, the machine area and the SSH host key as before; no failed unit; `ls /usr/lib/rouge/update/dbx` holds the notice | a start that fails: the script cuts the power and the last version starts. A version that runs badly: `rouge-update back`, then restart |
| `bootc switch ghcr.io/rougeos/rouge-dev:<the noted tag>` | refused (`Required email "gen-2@rouge-dev.invalid" not found`), nothing staged, `bootc status` unchanged | if something is staged, run `rouge-update` before any restart: it stages the newest over it |
| `rouge-update status` | nothing about older keys asks anything of the person; the notice is not given to a firmware with Secure Boot off | nothing changes |

That a start file of the withdrawn key is refused by firmware is shown in a virtual machine under Secure Boot (update tests, rows K1 to K5). On the test PC it needs our keys enrolled, with somebody beside it.
