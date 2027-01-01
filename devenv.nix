{ pkgs, ... }:

{
  # https://devenv.sh/packages/
  packages = with pkgs; [
    actionlint
    appstream
    blueprint-compiler
    cargo-deny
    commitlint-rs
    desktop-file-utils
    flatpak-builder
    gettext
    gitleaks
    glib
    go-task
    gtk4
    gtksourceview5
    jq
    lefthook
    libadwaita
    meson
    nfpm
    ninja
    pkg-config
    uv
    zizmor
  ];

  # https://devenv.sh/languages/
  languages.rust = {
    enable = true;
    toolchainFile = ./rust-toolchain.toml;
  };

  enterShell = ''
    lefthook install
  '';

  enterTest = ''
    meson setup _build -Dprofile=development
    meson test -C _build --print-errorlogs
  '';
}
