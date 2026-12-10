# The qualification image for gnosix on the private forge (git.lab.local).
#
# `cargo xtask ci` is the repository-hermetic profile: tests, clippy, fmt,
# the non-native builds, the Python tools and the source rules. It needs the
# pinned Rust toolchain, Python 3 and git, and nothing of the native desktop
# (GPUI, Wayland, PipeWire): those belong to `cargo xtask native` on the
# qualified host. The image must not impersonate that host.
#
# Build (on the forge host):  docker build -t forge/gnosix-ci:1 -f .gitlab/ci.Dockerfile .gitlab
FROM rust:1.97.0-bookworm

RUN apt-get update && apt-get install -y --no-install-recommends python3 \
  && rm -rf /var/lib/apt/lists/* \
  && rustup component add rustfmt clippy

WORKDIR /builds
