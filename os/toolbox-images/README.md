# Toolbox images

The Linux images that a new dev environment can start from (spec 43, task T3103), built by us from
copies of their upstream definitions so that we can tune them.

| Folder | Image | Made from | Licence of the files |
| --- | --- | --- | --- |
| `debian/` | `ghcr.io/rougeos/rouge-toolbox-debian:13` | devcontainers/images, base-debian | MIT |
| `ubuntu/` | `ghcr.io/rougeos/rouge-toolbox-ubuntu:26.04` | devcontainers/images, base-ubuntu | MIT |
| `fedora/` | `ghcr.io/rougeos/rouge-toolbox-fedora:45` | Fedora's image description | GPL-3.0-or-later |

`features/` holds the devcontainers feature that the first two run. Each folder's `upstream` says
where its files come from, what we changed and how to pull changes.

## Publishing

The workflow `toolbox images` builds each image for x86_64 and arm64 and runs `test-image.py` on
both. On `main` it publishes, on a change here, each week and by hand: one manifest list for the two,
under the tag above and under a dated one (`:13-20270108`). An image whose test failed on either
processor is not published; the others are. A dated tag is moved only by a second publish of the
same day. An environment that exists keeps the image it has.

The base images are pinned by digest. The packages that `apt` and `dnf` install cannot be: each
build takes what the distribution offers that day, which is how security updates arrive.

## Building one

    cd os/toolbox-images
    podman build -f debian/Dockerfile -t toolbox-debian .
    python3 -I test-image.py debian toolbox-debian

Fedora's is built with `--squash-all` too, as the workflow does.

## Adding something

Add it in the folder's Dockerfile (Fedora: a line in `fedora/packages`), marked as ours. Anything
downloaded at build time is pinned by version or commit and checked against a checksum.

## The licences of what is in an image

The files here are only the build's definition. A published image holds the packages of its
distribution, each under its own licence. The texts are in the image: `/usr/share/doc/*/copyright`
(Debian, Ubuntu), `/usr/share/licenses` (Fedora). Their sources:

- Debian: `apt-get source PACKAGE` with `deb-src` lines, https://sources.debian.org, and every
  version at https://snapshot.debian.org.
- Ubuntu: `apt-get source PACKAGE` with `deb-src` lines, and https://launchpad.net/ubuntu.
- Fedora: `dnf download --source PACKAGE`, https://src.fedoraproject.org and
  https://koji.fedoraproject.org.

Debian, Ubuntu and Fedora are trademarks of their owners. These images are changed versions that
we build; they are not the distributions' official images and are not endorsed by them.
