<p align="center">
  <a href="https://ui.zerx.dev">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.svg">
      <img src="docs/assets/hero-light.svg" alt="Zerx UI" width="100%">
    </picture>
  </a>
</p>

<p align="center">
  <b>One source, compiled to every framework you use.</b><br>
  A cross-framework UI library: components, icons and effects with one look and feel in React, Vue, Svelte, Solid, GPUI Kit, NSH and Brayer.
</p>

<p align="center">
  <a href="https://ui.zerx.dev"><img src="https://img.shields.io/badge/browse-ui.zerx.dev-2F6BFF?style=flat-square" alt="Browse at ui.zerx.dev"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-2EA56F?style=flat-square" alt="License: Apache-2.0"></a>
  <img src="https://img.shields.io/badge/icons-129-F27A1A?style=flat-square" alt="129 icons">
  <img src="https://img.shields.io/badge/styles-4-8A5CF6?style=flat-square" alt="4 styles">
</p>

<p align="center">
  <a href="https://ui.zerx.dev/icons/">Icons</a> ·
  <a href="https://ui.zerx.dev/docs/">Docs</a> ·
  <b>English</b> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

## Four styles, one shape

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/styles-dark.svg">
  <img src="docs/assets/styles-light.svg" alt="The same ten icons in line, solid, duotone and color" width="100%">
</picture>

| Style | Look | Color |
|---|---|---|
| `line` | 2 px stroke, round caps | Follows text |
| `solid` | Filled shapes, cut-out details | Follows text |
| `duotone` | A stroke over a light fill | Follows text |
| `color` | Gradients and depth | Its own palette |

## Why Zerx UI

- **Only what you use.** Each icon is its own module or constant, so the rest stays out of your bundle.
- **The same everywhere.** Names, styles and options match across frameworks.
- **Motion built in.** Every icon has a hover animation that respects the system's reduced-motion setting.
- **Live effects.** 29 shader-drawn particles, lights and materials for loading, thinking and listening, on the Web, NSH, gpui and Brayer. Each has adjustable color, motion, shape and a glass shell, and can follow sound. [Browse them](https://ui.zerx.dev/effects/).
- **Status badges.** Add one of ten badges, such as `check`, `lock` or `alert`, to any icon.
- **Checked by the compiler.** Margins, keylines, centering and colors are validated on every build.
- **Accessible.** An icon is hidden from screen readers until you give it a `label`.

## Frameworks

| Target | Package |
|---|---|
| React 18+ | [`@zerx-icons/react`](packages/react) |
| Vue 3.5+ | [`@zerx-icons/vue`](packages/vue) |
| Svelte 5.20+ | [`@zerx-icons/svelte`](packages/svelte) |
| Solid 1.9 | [`@zerx-icons/solid`](packages/solid) |
| JavaScript | [`@zerx-icons/core`](packages/core) |
| Static SVG | [`@zerx-icons/svg`](packages/svg) |
| [NSH](https://nsh.dev) 0.7+, TSX and Rust | [`zerx-icons-nsh`](crates/nsh) |
| gpui and gpui-kit 1.1+ | [`zerx-icons-gpui`](crates/gpui) |
| [Brayer](https://github.com/zerx-lab/brayer) 0.1.0 | [`zerx-icons-brayer`](crates/brayer) |

## Quick start

> [!NOTE]
> The packages are not on npm or crates.io yet. Install them from a local clone, which needs [Bun](https://bun.sh).

Clone the repository next to your app:

```sh
git clone https://github.com/zerx-lab/zerx-ui.git
cd zerx-ui
bun install
```

Then, in your app's folder:

```sh
bun run --cwd ../zerx-ui pack
npm i ../zerx-ui/dist/react.tgz
```

```jsx
import { FileImage } from "@zerx-icons/react/color";

<FileImage size={32} label="Image" />
```

Every other framework is covered in the [docs](https://ui.zerx.dev/docs/).

## All icons

<a href="https://ui.zerx.dev/icons/">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/gallery-dark.svg">
    <img src="docs/assets/gallery-light.svg" alt="All 129 icons in the color style" width="100%">
  </picture>
</a>

## Development

```mermaid
flowchart LR
  S["icons/"] --> C["compiler<br>parse and validate"] --> IR
  IR --> W["Web packages"]
  IR --> N["NSH crate"]
  IR --> G["gpui crate"]
  IR --> B["Brayer crate"]
  IR --> F["FluxDown pack"]
```

| Command | What it does |
|---|---|
| `bun run build` | Validates the sources and generates every target |
| `bun run check` | Type-checks, validates the design rules and compares generated files with the sources |
| `bun run preview` | Starts the website locally |
| `bun run readme` | Redraws the images on this page |

Draw in `icons/<name>/` and never edit generated files. Before drawing, read the [icon design guide](docs/icon-design.md); before changing the compiler, read the [architecture notes](docs/architecture.md). Both are in Chinese.

## Request an icon

Open an [issue](https://github.com/zerx-lab/zerx-ui/issues/new/choose) with the icon or effect form. Requests that follow the [rules](CONTRIBUTING.md) are drawn, reviewed and merged automatically.

## License

[Apache License 2.0](LICENSE). Parts of the effect shaders are adapted from MIT-licensed work, see [effects/NOTICE](effects/NOTICE).
