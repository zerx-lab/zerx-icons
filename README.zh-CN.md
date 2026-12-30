<p align="center">
  <a href="https://ui.zerx.dev">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.svg">
      <img src="docs/assets/hero-light.svg" alt="Zerx UI" width="100%">
    </picture>
  </a>
</p>

<p align="center">
  <b>一份源，编译到你使用的每个框架。</b><br>
  跨框架组件库：组件、图标与特效，在 React、Vue、Svelte、Solid、GPUI Kit、NSH 与 Brayer 里外观和手感一致。
</p>

<p align="center">
  <a href="https://ui.zerx.dev"><img src="https://img.shields.io/badge/浏览-ui.zerx.dev-2F6BFF?style=flat-square" alt="在 ui.zerx.dev 浏览"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/许可证-Apache--2.0-2EA56F?style=flat-square" alt="许可证：Apache-2.0"></a>
  <img src="https://img.shields.io/badge/图标-129-F27A1A?style=flat-square" alt="129 个图标">
  <img src="https://img.shields.io/badge/风格-4-8A5CF6?style=flat-square" alt="4 种风格">
</p>

<p align="center">
  <a href="https://ui.zerx.dev/icons/">图标</a> ·
  <a href="https://ui.zerx.dev/docs/">文档</a> ·
  <a href="README.md">English</a> ·
  <b>简体中文</b>
</p>

## 同一个图形，四种风格

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/styles-dark.svg">
  <img src="docs/assets/styles-light.svg" alt="同样十个图标的线性、实心、双色与彩色风格" width="100%">
</picture>

| 风格 | 外观 | 颜色 |
|---|---|---|
| `line` 线性 | 2 px 线宽，圆角端点 | 跟随文字 |
| `solid` 实心 | 整块填充，细节镂空 | 跟随文字 |
| `duotone` 双色 | 线条之下，一层淡底 | 跟随文字 |
| `color` 彩色 | 渐变与层次 | 自带色板 |

## 特点

- **按需打包**：每个图标是独立的模块或常量，没用到的不进产物。
- **各处一致**：名称、风格与属性在各框架里相同。
- **自带动画**：每个图标都有悬停动画，并遵守系统的“减少动态效果”设置。
- **实时特效**：29 个由着色器绘制的粒子、光与材质，用于加载、思考与聆听，支持 Web、NSH、gpui 与 Brayer。颜色、动态、形状与玻璃罩均可调节，并可跟随声音。[浏览](https://ui.zerx.dev/effects/)
- **状态徽标**：任意图标可叠加十种徽标之一，例如 `check`、`lock`、`alert`。
- **编译器把关**：每次构建都校验边距、外轮廓、居中与配色。
- **无障碍**：图标默认对读屏隐藏，设置 `label` 后才会朗读。

## 框架

| 目标 | 包 |
|---|---|
| React 18+ | [`@zerx-icons/react`](packages/react) |
| Vue 3.5+ | [`@zerx-icons/vue`](packages/vue) |
| Svelte 5.20+ | [`@zerx-icons/svelte`](packages/svelte) |
| Solid 1.9 | [`@zerx-icons/solid`](packages/solid) |
| JavaScript | [`@zerx-icons/core`](packages/core) |
| 静态 SVG | [`@zerx-icons/svg`](packages/svg) |
| [NSH](https://nsh.dev) 0.7+，TSX 与 Rust | [`zerx-icons-nsh`](crates/nsh) |
| gpui 与 gpui-kit 1.1+ | [`zerx-icons-gpui`](crates/gpui) |
| [Brayer](https://github.com/zerx-lab/brayer) 0.1.0 | [`zerx-icons-brayer`](crates/brayer) |

## 快速开始

> [!NOTE]
> 软件包还没有发布到 npm 和 crates.io，需要从本地仓库安装，并依赖 [Bun](https://bun.sh)。

把仓库克隆到应用旁边：

```sh
git clone https://github.com/zerx-lab/zerx-ui.git
cd zerx-ui
bun install
```

再到应用目录运行：

```sh
bun run --cwd ../zerx-ui pack
npm i ../zerx-ui/dist/react.tgz
```

```jsx
import { FileImage } from "@zerx-icons/react/color";

<FileImage size={32} label="图片" />
```

其他框架的用法见[文档](https://ui.zerx.dev/docs/)。

## 全部图标

<a href="https://ui.zerx.dev/icons/">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/gallery-dark.svg">
    <img src="docs/assets/gallery-light.svg" alt="全部 129 个图标的彩色风格" width="100%">
  </picture>
</a>

## 开发

```mermaid
flowchart LR
  S["icons/"] --> C["编译器<br>解析与校验"] --> IR
  IR --> W["Web 包"]
  IR --> N["NSH crate"]
  IR --> G["gpui crate"]
  IR --> B["Brayer crate"]
  IR --> F["FluxDown 图标包"]
```

| 命令 | 作用 |
|---|---|
| `bun run build` | 校验图标源并生成全部目标 |
| `bun run check` | 类型检查、校验设计规范，并比对生成物与源是否一致 |
| `bun run preview` | 在本地启动官网 |
| `bun run readme` | 重新生成本页配图 |

图形只在 `icons/<name>/` 里修改，不手改生成物。画图标前先读[图标设计规范](docs/icon-design.md)，改编译器前先读[架构与选型](docs/architecture.md)。

## 申请图标

用图标或特效表单提一个 [issue](https://github.com/zerx-lab/zerx-ui/issues/new/choose)。符合[规范](CONTRIBUTING.zh-CN.md)的需求会自动实现、评审并合并。

## 许可证

[Apache License 2.0](LICENSE)。部分特效着色器改写自 MIT 许可的作品，见 [effects/NOTICE](effects/NOTICE)。
