# Rouge: ghcr.io/rougeos/rouge-toolbox-ubuntu. The note `upstream` beside this file says where the
# upstream lines come from and what "Rouge" lines change. Built with os/toolbox-images as the
# context.

ARG VARIANT="resolute"
# Rouge: pinned by the digest of the list for all architectures.
FROM docker.io/library/buildpack-deps:${VARIANT}-curl@sha256:67639ca52d052e9bae8cd9688295d33c11e9ce42c80d1058383da6efa3a70a3b

LABEL dev.containers.features="common"

ARG VARIANT
RUN if [ "$VARIANT" = "noble" ] || [ "$VARIANT" = "resolute" ]; then \
    if id "ubuntu" &>/dev/null; then \
        echo "Deleting user 'ubuntu'  for $VARIANT" && userdel -f -r ubuntu || echo "Failed to delete ubuntu user for $VARIANT"; \
    else \
         echo "User 'ubuntu' does not exist for $VARIANT"; \
    fi; \
    fi

# Set locale so Unicode characters render correctly in locale-aware tools (e.g. tmux).
ENV LANG=C.UTF-8

# [Optional] Uncomment this section to install additional OS packages.
# RUN apt-get update && export DEBIAN_FRONTEND=noninteractive \
#     && apt-get -y install --no-install-recommends <your-package-list-here>

# Local fix for issue with timezone data at 'buildpack-deps'. Ref# https://github.com/devcontainers/images/issues/1709
RUN apt-get update \
    && export DEBIAN_FRONTEND=noninteractive \
    && apt-get -y reinstall --no-install-recommends tzdata \
    && echo "Etc/UTC" > /etc/timezone \
    && rm -rf /var/lib/apt/lists/*

# Rouge: from here on. The feature common-utils that upstream's devcontainer.json names, with its
# options there (installOhMyZsh is ours: Oh My Zsh is a download at build time, and left out).
COPY features/common-utils /tmp/common-utils
RUN INSTALLZSH=true INSTALLOHMYZSH=false USERNAME=vscode USERUID=1000 USERGID=1000 \
    UPGRADEPACKAGES=true _CONTAINER_USER=root _REMOTE_USER=vscode \
    sh /tmp/common-utils/install.sh \
    && rm -rf /tmp/common-utils

# Rouge: what upstream's feature git leaves behind when it builds git from source (its install.sh),
# so gcc, make and the headers are there as before. git itself is Ubuntu's, which gets security
# updates. The empty .zshrc keeps zsh from asking its first questions.
RUN apt-get update && export DEBIAN_FRONTEND=noninteractive \
    && apt-get -y install --no-install-recommends build-essential tar gettext libssl-dev \
        zlib1g-dev libcurl4-openssl-dev libexpat1-dev libpcre2-dev libpcre2-posix3 \
    && apt-get -y clean \
    && rm -rf /var/lib/apt/lists/* \
    && touch /root/.zshrc
