# Reefgraph

> Visual WYSIWYG editor for Mermaid diagrams for Linux. Built with GTK, Rust and LibAdwaita.

[![CI](https://img.shields.io/github/actions/workflow/status/brpaz/reefgraph/ci.yml?branch=main&label=CI&logo=github&style=for-the-badge)](https://github.com/brpaz/reefgraph/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=for-the-badge)](LICENSE)
[![Flatpak](https://img.shields.io/badge/flatpak-ready-4A90D9?style=for-the-badge&logo=flatpak&logoColor=white)](https://flatpak.org)
[![Vibe coded](https://img.shields.io/badge/vibe%20coded-Claude%20Opus%205.5-D97757?style=for-the-badge&logo=claude&logoColor=white)](#reefgraph)

> [!WARNING]
> **AI usage notice:** this project was fully vibe coded in a weekend with Claude Opus 5.5 to scratch a personal itch. The code has had little human review. Use it at your own risk, and keep backups of diagrams you care about.

<div align="center">

![Flowchart in Reefgraph](data/resources/screenshots/flowchart.png "Flowchart")

</div>

<table>
  <tr>
    <td><img src="data/resources/screenshots/class-diagram.png" alt="Class diagram in Reefgraph"></td>
    <td><img src="data/resources/screenshots/mindmap.png" alt="Mindmap in Reefgraph"></td>
  </tr>
</table>

## ✨ Features

- Edit diagrams on a canvas: drag shapes from a palette, link them by dragging, edit text in place.
- Diagram types: flowchart, sequence, state, class, entity relationship, C4, use case and mindmap.
- The Mermaid source updates as you edit, and edits to the source update the canvas.
- Files stay plain Mermaid; manual positions are stored as Mermaid comments.
- Open and save Mermaid blocks inside Markdown files.
- Start a diagram from Mermaid text on the clipboard.
- Export as SVG or PNG.

## 🚀 Getting started

Download the package for your system from the [latest release](https://github.com/brpaz/reefgraph/releases/latest):

```bash
# Flatpak
flatpak install --user ./dev.brunopaz.Reefgraph-*-x86_64.flatpak
flatpak run dev.brunopaz.Reefgraph

# Ubuntu 26.04 or newer
sudo apt install ./reefgraph_*_amd64.deb

# Fedora
sudo dnf install ./reefgraph-*.x86_64.rpm
```

Each package comes with a `.sha256` file and a build attestation:

```bash
sha256sum --check reefgraph_*_amd64.deb.sha256
gh attestation verify reefgraph_*_amd64.deb --repo brpaz/reefgraph
```

### Build from source

```bash
git clone https://github.com/brpaz/reefgraph
cd reefgraph
task run
```

Full prerequisites, running tests, building the Flatpak/`.deb`/`.rpm`, and the Taskfile reference: [CONTRIBUTING.md](CONTRIBUTING.md).

## 🤝 Contributing

All contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md). Report vulnerabilities as described in [SECURITY.md](SECURITY.md).

## 🫶 Support

If this project is useful to you, you can help by:

- Giving it a ⭐ on GitHub
- [Reporting bugs and suggesting features](https://github.com/brpaz/reefgraph/issues)
- [Contributing a pull request](CONTRIBUTING.md)
- Sponsoring its development

<div align="center">

[![Sponsor on GitHub](https://img.shields.io/badge/Sponsor-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/brpaz)
[![Buy Me A Coffee](https://img.shields.io/badge/Buy_Me_A_Coffee-ffdd00?style=for-the-badge&logo=buymeacoffee&logoColor=black)](https://www.buymeacoffee.com/Z1Bu6asGV)

</div>

## 📃 License

This project is licensed under the MIT license - see the [LICENSE](LICENSE) file for details.

## 📩 Contact

- **Email:** [oss@brunopaz.dev](mailto:oss@brunopaz.dev)
- **Issues:** [GitHub Issues](https://github.com/brpaz/reefgraph/issues)
- **Source:** [https://github.com/brpaz/reefgraph](https://github.com/brpaz/reefgraph)
