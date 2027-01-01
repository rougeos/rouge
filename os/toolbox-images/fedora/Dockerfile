# SPDX-License-Identifier: GPL-3.0-or-later
# ghcr.io/rougeos/rouge-toolbox-fedora: our own Dockerfile. Fedora builds its toolbox image with
# KIWI and not from a Dockerfile; this installs its package list on Fedora's official base image.
# See `upstream` beside this file. Built with os/toolbox-images as the context.

# The official image fedora:45, pinned by the digest of the list for all architectures.
FROM docker.io/library/fedora:45@sha256:a7d72ba2745b100a3351087472e5ee7b2450af7cf331e7673007e3817612839c

LABEL com.github.containers.toolbox="true"
ENV container=oci PATH=/usr/local/bin:/usr/bin

COPY fedora/packages /tmp/packages

# The base image leaves out documentation and other languages; Fedora's toolbox image has both, so
# the two settings go and what is there already is installed again.
RUN rm -f /etc/rpm/macros.image-language-conf \
    && sed -i '/tsflags=nodocs/d' /etc/dnf/dnf.conf \
    && dnf -y upgrade \
    && dnf -y reinstall '*' \
    && dnf -y install --allowerasing \
        --exclude="$(sed -n 's/^ignore //p' /tmp/packages | paste -sd,)" \
        $(sed -n 's/^install //p' /tmp/packages) \
    && for name in $(sed -n 's/^remove //p' /tmp/packages); do \
        if rpm -q "$name" > /dev/null; then rpm -e --nodeps "$name" || exit 1; fi; done \
    && rpm --import "/usr/share/pki/rpm-gpg/RPM-GPG-KEY-fedora-$(rpm -E %fedora)-primary" \
    && echo 'LANG="C.UTF-8"' > /etc/locale.conf \
    && dnf clean all \
    && rm -rf /tmp/* /var/log/dnf5.log*

CMD ["/bin/bash"]
