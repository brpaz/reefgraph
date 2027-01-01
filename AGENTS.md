# AGENTS.md

Visual WYSIWYG editor for Mermaid diagrams

GTK4 and libadwaita application in Rust, built with Meson. UI is written in Blueprint.

## Commands

Run inside the devenv shell: `devenv shell -- <command>`. `task --list` shows all tasks.

- `task run`: build and run
- `task test`: Meson tests, which include the Cargo tests
- `task fmt` / `task clippy`: format and lint
- `task blueprint:format`: format Blueprint files
- `task update-po`: update translations

Before finishing a change, run `task ci`.

## Layout

- `src/app/`: application, window and app-wide features
- `src/canvas/`: canvas shared by the diagram editors
- `src/diagrams/<type>/`: model, parser, serializer, layout and editor of one diagram type
- `src/shared/`: helpers used across diagram types
- `data/resources/ui/`: Blueprint files
- `po/`: translations
- `build-aux/`: Flatpak manifests and packaging scripts

## Conventions

- User-facing strings are translatable.

## Boundaries

- Commits and PR titles follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).
- Renovate updates dependency versions. Do not bump them unless asked.
- Never commit secrets or `.env` files with real values.

## Docs

- [Contributing](CONTRIBUTING.md): setup, workflow, releases
- [Architecture decisions](docs/adr/README.md): record significant decisions here
- [Architecture](docs/ARCHITECTURE.md)
