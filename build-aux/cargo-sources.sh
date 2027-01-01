#!/bin/sh
# Lists the crates of Cargo.lock as Flatpak sources, so that the build needs no network.
set -eu
cd "$(dirname "$0")/.."
# renovate: datasource=git-refs depName=https://github.com/flatpak/flatpak-builder-tools currentValue=master
commit=9d86d336a39b9af38b86f114b6ce5820fe260f91
uv run "https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/$commit/cargo/flatpak-cargo-generator.py" \
	Cargo.lock -o build-aux/cargo-sources.json
