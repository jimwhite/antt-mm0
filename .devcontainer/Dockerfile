# Keep the base image and AnTT toolchain aligned with upstream.lock.
FROM rust:1.100-bookworm@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        gcc \
        git \
        python3 \
        sudo \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 1000 vscode \
    && useradd --uid 1000 --gid vscode --create-home --shell /bin/bash vscode \
    && echo 'vscode ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/vscode \
    && chmod 0440 /etc/sudoers.d/vscode

RUN rustup component add clippy rustfmt rust-analyzer \
    && rustup toolchain install nightly-2026-08-15 --profile minimal

ENV CARGO_BUILD_JOBS=1 \
    CARGO_TARGET_DIR=/cargo-target \
    MM0_ROOT=/workspaces/antt-mm0/build/mm0/src \
    MM0_BIN=/workspaces/antt-mm0/build/mm0/bin \
    MM0_C=/workspaces/antt-mm0/build/mm0/bin/mm0-c \
    MM0_RS=/workspaces/antt-mm0/build/mm0/bin/mm0-rs

RUN mkdir -p /cargo-target /usr/local/cargo/registry /usr/local/cargo/git /workspaces/antt-mm0 \
    && chown -R vscode:vscode /cargo-target /usr/local/cargo /usr/local/rustup /workspaces

USER vscode
WORKDIR /workspaces/antt-mm0
