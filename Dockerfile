FROM rust:1.99-bookworm

# Node LTS for the Vite Plus frontend build, taken from the official image.
COPY --from=node:24-bookworm-slim /usr/local/bin/node /usr/local/bin/node
COPY --from=node:24-bookworm-slim /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
 && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

# The base image ships only cargo and rustc; the project lints and formats in CI,
# and rust-analyzer needs the standard library sources.
RUN rustup component add rustfmt clippy rust-src

# Same uid/gid as the host user, so files in the bind mount stay editable.
ARG UID=1000
ARG GID=1000
RUN groupadd -g "$GID" dev \
 && useradd -m -u "$UID" -g "$GID" -s /bin/bash dev \
 && mkdir -p /home/dev/.cargo/registry /home/dev/.cargo/git /cargo-target /workspace \
 && chown -R dev:dev /home/dev /cargo-target /workspace

USER dev
# Toolchain binaries stay in /usr/local/cargo/bin; the registry and git
# caches go to a writable home that compose mounts as a named volume.
ENV CARGO_HOME=/home/dev/.cargo \
    PATH=/home/dev/.laravel/bin:/usr/local/cargo/bin:$PATH

RUN curl -fsSL https://laravel.com/install.sh \
  | LARAVEL_CLI_NO_MODIFY_PATH=1 LARAVEL_CLI_DISABLE_UPDATE=1 sh

WORKDIR /workspace
CMD ["sleep", "infinity"]
