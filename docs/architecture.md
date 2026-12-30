# 架构与选型

调研日期 2026-12-29。标注"推断"的结论尚未编译验证,落地时先做最小验证。

## 结论

采用编译器结构:一份 SVG + 元数据 → IR → 每个框架一个 emitter。Lucide 用同样的结构从一份源生成十来个框架包,`nsh-icon` 用它同时生成 Rust 与 TSX。

```mermaid
flowchart LR
  S["icons/ 源"] --> P[解析与校验]
  P --> IR[IR]
  IR --> W[Web]
  IR --> N[NSH]
  IR --> K[StencilKit]
  IR --> G[gpui]
  IR --> B[Brayer]
```

放弃的方案:

| 方案 | 放弃原因 |
|---|---|
| 图标字体 | 不支持多色和部件动画,小尺寸渲染受字体光栅化影响 |
| 各框架各自维护 | 图标数 × 框架数,必然漂移 |
| 运行时加载 SVG 目录 | 无法按需打包,缺失的图标到运行时才暴露 |
| 统一用 Lottie 或 Rive | 四个目标中只有 Web 有现成播放器可直接用;对界面图标过重,主题色难以跟随 |

## 各框架的接入点与限制

| 目标 | 接入点 | 单色跟随 | 多色 |
|---|---|---|---|
| Web | 内联 `<svg>` 组件 | `currentColor` | 直接支持 |
| NSH | `nsh_icon::Icon::new(name, data_uri)`,TSX 复用 `<Icon>` | `svg()` 取文字颜色 | 直接支持(已在 macOS 截图确认) |
| StencilKit | `stencil_icons_build::extend(&[dir], "Icon")` | 按根属性判定 Stroke / Fill | Mixed / Color |
| gpui | `ZerxIcon` 元素 | 文字颜色 | 直接支持(已在 macOS 离屏截图确认) |
| gpui-kit | 单色实现 `IconNamed`,交给 `Icon`;其余用 `ZerxIcon` | 同 gpui | 同 gpui |
| Brayer | 四种风格都实现 `IconSet`,框架里收图标的组件直接用;动画与徽标用 `ZerxIcon` | 描边与文字颜色,由组件的 `.ico` 样式决定 | 直接支持(已在 macOS 无窗口截图确认) |
| FluxDown | `fluxdown.icon-pack` v2 JSON,每种风格一份 | `mode: "mask"` | `mode: "color"` |

### NSH

- `svg()` 把 SVG 转为画布矢量操作:忽略 mask 和 filter,不画 pattern、text、image,渐变里的 `currentColor` 变黑(`nsh-core/src/svg/drawing.rs`)。源规范的禁用清单主要由此而来。
- `nsh-icon` 已解决 `currentColor`、线宽、无障碍和按需打包。我们只发布一个依赖它的图标集,Rust 关联常量与 TSX 导出常量使用同一份 data URI。
- 其实测:链接 2 个图标增加 640 B,全量 1818 个增加 1.24 MiB。按需打包因此是硬性要求。
- 每种风格一个 Rust 类型(`ZerxLine::Folder`)和一个 TSX 入口(`zerx-icons-nsh/line`),图标名与 Web 包一致。默认边长沿用 `nsh-icon` 的 16,Web 是 24。
- data URI 里的属性用单引号:`nsh-icon` 靠查找 `stroke-width='` 改线宽。
- TSX 侧没有 `Svg` 元素(0.11 类型声明),所以不能绕开 `nsh-icon` 的 Rust 组件,除非用 `Canvas` + `Path2D`。

### StencilKit

- **线宽陷阱**:`stencil-icons` 对描边图标强制 `stroke-width: 1.45px`,单位是 viewBox 单位。24 网格原样送入会明显偏细。emitter 必须把几何缩放到 16 网格,tern 自己的 `tools/icons/lucide.ts` 也是这样做的。
- **重名会 panic**:`extend` 不允许与内置图标同名,而内置集多来自 Lucide。输出文件统一加 `zx-` 前缀,标记写作 `<i:zx-search/>`。
- **不能依赖 stencil 的 crate**:它们 `publish = false`,且在 tern 内是 path 依赖。我们若以 git 依赖,tern 会得到两份不兼容的类型。因此适配包不依赖 stencil,只作为 build-dependency 提供 SVG 和选择函数(推断):

```rust
// 应用的 build.rs;API 为设计草案
let dir = zerx_icons_stencil::select(&["search", "trash"]);
stencil_icons_build::extend(&[&dir], "Icon");
```

- `extend` 会嵌入目录内全部文件,所以必须先选择再传入。

### gpui 与 gpui-kit

两者共用 `crates/gpui`(`zerx-icons-gpui`)。

- `svg()` 只把图形当作单色蒙版,`img()` 不能变换,且按 SVG 自身尺寸的两倍栅格化,放大会糊。所以 `color`、徽标与动画由 `ZerxIcon` 按设备像素栅格化整张 SVG(`App::svg_renderer`),渐变、裁剪与叠放都和源一致。静止的单色图标仍走引擎的蒙版,与 `Icon` 画法相同。
- 栅格结果按图标、颜色与尺寸缓存,最多 256 张;动画的帧不进缓存,换帧时释放上一张。
- 不要在每帧用 `Svg::data`:它每次构造都会复制字节并计算哈希。`ZerxIcon` 用常量路径直接调 `Window::paint_svg`,只在第一次绘制时读 SVG。
- gpui-kit 的 `Icon` 只认路径,用到的图标要列在 `ZerxAssets::new(&[…])`,其余路径回退到应用原有的资源源。常量自带路径与内容,不需要宏。路径统一以 `zerx/` 开头。
- 引擎用 feature 选择,名称同 gpui-kit:默认 `gpui-pre`(官方 `gpui`),或 `gpui-fast`;都开时用后者。`IconNamed` 放在可选的 `kit` feature,只依赖 `gpui-kit-assets` 里的 trait,不带它的图标。
- `gpui-fast` 的库名也是 `gpui`,`Cargo.toml` 里要写 `package = "gpui-fast"` 才能以 `gpui_fast` 引入。
- 特效 `EffectIcon` 在可选的 `effects` feature 里,wgpu 只随它引入;实现与限制见 `docs/effects.md`。
- 使用 gpui-kit 的 fork 时须用 `[patch.crates-io]` 统一来源,否则 `IconNamed` 是两个不同的 trait。

### Brayer

Brayer(`zerx-lab/brayer`)包装 StencilKit 的 fork,以 git tag 发布,应用只依赖 `brayer` 一个 crate。所以适配包可以直接依赖它,不受上面 StencilKit 一节的限制。

- **接入 `IconSet`,不逐个适配组件**。`kit` 的组件收 `impl IconSet` 或 `AnyIcon`,主题自带的图形也是 `AnyIcon`,实现这一个 trait 就覆盖全部。`base` 的组件不收图标,由应用把图标放进去。
- **槽位清单**:`crates/brayer/src/tests/kit.rs` 逐个挂载收图标的组件,并扫描 `Cargo.lock` 锁定的框架源码。升级后收图标的地方有增减,测试就失败并列出文件,补上用例再改清单。
- 图标是常量,不走 `stencil_icons_build::extend`:那需要应用写 `build.rs`,而且会嵌入目录里的全部文件。没用到的常量不进二进制。
- 图形由 emitter 换算到 16 网格,原因同 StencilKit 的线宽陷阱;另外框架只让 16×16 的图标跟随组件给的尺寸。
- `ZerxIcon::any()` 把带徽标的静止图形交给只收 `AnyIcon` 的组件。每种组合生成一次,留到进程结束。
- 媒体查询只认 `prefers-reduced-motion: reduce`,所以动作规则常开,再在这个查询里关掉。
- **tag 要一致**:应用与适配包的 Brayer tag 不同,就是两份不相容的类型。`effects` 还要直接依赖 `stencil-gfx` 来打开 `custom-gpu`,它的 `rev` 必须等于该 tag 的 `Cargo.toml` 里那个。
- 框架要求固定的 nightly,`crates/brayer` 与 `examples/brayer` 各带一份 `rust-toolchain.toml` 和 `.cargo/config.toml`。

升级 Brayer:改 `crates/brayer/Cargo.toml` 的 `tag` 与 `rev`、`examples/brayer/Cargo.toml` 的 `tag`,同步两处工具链文件,在 `crates/brayer` 跑 `cargo test --features effects`,再在 `examples/brayer` 跑 `cargo run -- shot --theme both gallery` 看图。

### FluxDown

- 图标、扩展名、文件名与大类的对应关系写在各图标 `meta.json` 的 `match`,emitter 汇总成包;同一个扩展名归两个图标时生成失败。`match` 为空的图标(设备、下载状态、进制)不进包。
- 包内图标名加 `zx-` 前缀。FluxDown 移动端遇到与内置 Lucide 同名的单色图标(`file`、`folder`)会改画自己的图形。
- 设置页只列内置包,没有导入自定义包的入口。接入方式是把 JSON 放进其 `assets/icon-packs/`,并在桌面(`crates/icon_pack/src/registry.rs`)、Web(`web/src/lib/icon-pack/registry.ts`)和移动端(`app/src/ui/filePacks.ts`)三处注册表登记。

### Web

- `core` 只含图标数据、类型和 `toSvg`,各框架包是薄组件;`svg` 是静态文件。运行时手写在各包的 `index`,随图标变化的清单由 `compiler/emit/web.ts` 生成。
- 根元素的颜色与描边放在内层 `<g>`,线宽留在 `<svg>` 上,使用者才能改。
- 渐变 id 由各框架的 `useId` 之类生成:同一图标出现多次时,引用到被隐藏的副本会画不出来。
- Solid 只支持 1.9:`vite-plugin-solid` 正式版还不支持 Solid 2(2026-12)。组件用 `Dynamic` 而不是 JSX,发布的就是普通 JS。
- Svelte 的图标是数据,由 `<Icon icon={…}>` 绘制,不必为每个图标生成一个 `.svelte` 文件。
- 未发布期间用 `bun run pack` 打成 tgz 安装。不能直接装 `packages/` 里的目录:`workspace:*` 在外面解析不到,软链还会带进第二份 React。
- 每个图标一个 ES 模块,`sideEffects: false`。

## 文件类型图标的图形语言

边距、关键线与居中规则见 [图标设计规范](icon-design.md)。

- **轮廓表示大类,图形表示格式**。折角纸只给文档和代码;视频是横幅画框,音频是方形封面,压缩包是带拉链的箱子,镜像是光盘或硬盘,手机应用是手机。列表里先看轮廓就能分类。
- **色相按大类**,与 FluxDown 的 `kind-*` 一致:视频紫、音频粉、图片橙、文件夹蓝、压缩包褐、程序与镜像青。办公格式例外,用大家已熟悉的颜色(PDF 红、表格绿、演示橙红);平台应用与下载状态也例外,靠颜色互相区分。
- **字母只用于名称本身就是辨识点的格式**(PDF、GIF、Word 的 W、Markdown 的 M),并画成路径。线性风格放不下时断开外框,不缩小线宽。
- 不使用品牌商标,平台应用用中性图形区分:apk 与 ipa 是打孔屏和药丸屏,鸿蒙是带圆环的手机,Windows 是层叠窗口,macOS 是带程序坞的窗口,Linux 是自绘的企鹅。不画机器人、苹果和四格窗。
- **成组的图标用同一规则**:进制写该进制的首尾数字(`01`、`07`、`09`、`0F`);下载状态都用折角纸,只换中间的符号。
- 设备(电脑、手机、U 盘等)直接画物件,名称不带 `file-` 前缀。
- `solid.svg` 的镂空是描边转出的轮廓,改图形时要与 `line.svg` 一起改。

## 目录

```
effects/<name>/   特效源:meta.json、effect.glsl
icons/<name>/       手写源:meta.json、line.svg、solid.svg、motion.json、model.glb
compiler/           解析、校验、IR、emitters(TypeScript + Bun)
packages/<target>/  npm 包
crates/<target>/    Rust crate
examples/<target>/  每个目标一个可运行示例,兼作截图比对
site/               官网:首页、图标与文档
docs/
```

## 官网

- 面向整个图标库,不为某个使用方写内容。文案只说是什么,不解释限制。
- **按几万个图标设计**。首页只内联抽样的图标,体积不随总数增长。「全部图标」先取一份文字索引用于搜索,SVG 每 64 个一片按需加载,网格只渲染视口附近的行。
- 数据由 `site/data.ts` 生成,预览与构建共用;切片放在以内容哈希命名的目录,索引与切片不会错配。
- 筛选条件和选中的图标写在地址里。

## 动态图标

IR 只描述"哪个部件的哪个属性如何随时间变化",由各后端用本框架的机制播放:

| 目标 | 实现 | 描边进度 |
|---|---|---|
| Web | `motion.css`:CSS transition 与 keyframes,`data-zx-play` 可受控播放 | `pathLength="1"` + `stroke-dashoffset` |
| StencilKit | 内联 `<svg>` 子元素 + `@keyframes`(推断) | `stroke-dashoffset` 可动画 |
| NSH | `MotionIcon`:图层叠放,每层的变换与不透明度绑定动画值;`hover` 可受控,省略则跟随鼠标 | `Canvas` 描边,虚线偏移绑定动画值 |
| Brayer | `ZerxIcon`:内联 `<svg>` 子元素,`motion.css` 与 Web 出自同一份规则(`compiler/motion-css.ts`),`play()` 可受控播放 | 同 Web |
| gpui | `ZerxIcon::animated`:Rust 求值器(`crates/gpui/src/motion.rs`)逐帧改写部件的 `transform`、`opacity`,再栅格化整张 SVG | `stroke-dashoffset`,由栅格器处理 |

- gpui 不逐层叠放:`with_transformation` 只对单色蒙版有效,`paint_path` 画不了裁剪,边缘也与静止图不同。逐帧栅格化只发生在正在播放的图标上。
- `solid` 的部件互相重叠,半透明的文字色会在重叠处叠深。编译器把它们连同 `draw` 的描边合并成一条填充路径(`compiler/merge.ts`,IR 的 `rest`):静态产物只用它,会动的产物静止时画它、播放时换成部件。播放期间与 `line` 的描边交叉处仍会叠深,要淡化图标应设 `opacity`,不用半透明的颜色。gpui 例外:透明度乘在整张图上,不会叠深。
- 首版不做路径变形:各框架要求不一,且需要源路径段数一致。
- 每种含义对应哪个动作、幅度与时长,见 [图标设计规范](icon-design.md#动画)。
- StencilKit 内置的图标组件把整个图标录制为一份绘制,不能单独驱动部件,动态图标需要另一条渲染路径。

## 派生风格

像素抖动(`dither`)与粒子(`particle`)由编译器在解析之后、emitter 之前算出,作为普通风格写进 IR。emitter 不知道哪些风格是派生的,各框架无需改动。参数见 [图标设计规范](icon-design.md#新增风格)。

- 输出只含 `path`(抖动)或 `circle`(粒子),每个 `data-part` 一组。
- 体积是 `line` 的十倍以上,各风格因此必须能单独引入。

## 特效

粒子、光与材质不进 `icons/`:它们持续播放,由着色器绘制。源、规则与各目标的做法见 [特效](effects.md)。

## 3D 图标

| 层级 | 做法 | 覆盖 |
|---|---|---|
| 基线 | `model.glb` 离线渲染为透明位图,多倍率,浅色 / 深色 | 全部 |
| 增强 | 预渲染旋转帧序列 | 全部 |
| 实时 | 独立可选包 | Web、StencilKit、Brayer |

- Web 实时渲染用 WebGL / WebGPU 库,作为 peer dependency。
- StencilKit 有 `stencil-mesh`(读取 glTF)和 `custom-gpu` 的 `RenderNode`,可以画真实模型。
- NSH 的 `Shader` 只有一个片元函数 `shade(uv)`,没有顶点阶段,不适合网格模型,只适合光泽、倾斜之类的效果。
- gpui 0.3.0 的公开绘制接口中没有找到自定义着色器,只用位图。
- 位图体积大,按图标单独分包或由应用按需复制,不进入 2D 包。

## 路线

1. **静态闭环**:源格式与校验器、IR、约 20 个覆盖四种风格的图标,打通 Web、NSH、StencilKit、gpui 四个后端及示例。先用这批图标暴露框架差异,再扩充数量。
2. **规模化**:更多图标与 Web 框架、预览站点、别名与弃用流程、发布流程。
3. **派生风格**:`dither` 与 `particle`,一次覆盖全部图标。
4. **动态图标**:Web、NSH、gpui 与 Brayer 已覆盖全部图标;StencilKit 随它的后端实现。
5. **3D 图标**:离线渲染管线与位图分发,之后再做实时渲染。

第 1 步就在 SVG 里保留 `data-part`,第 3、4 步不必返工源文件。

## 待定

- 图形来源:完全自绘,还是以 Lucide 等开源集为底。影响许可证声明和视觉辨识度;源规范与 Lucide 网格一致,两条路都可行。
- npm 组织 `@zerx-ui` 与 `@zerx-icons` 是否可注册。2026-12-30 查询时,npm 上没有 `zerx-ui`、`@zerx-ui/core`、`@zerx-ui/react`,crates.io 上没有 `zerx-ui` 与 `zerx-icons`。
- 3D 离线渲染工具(Blender 无界面模式或其他)。

## 参考

- [Lucide 构建管线](https://deepwiki.com/lucide-icons/lucide/4.1-icon-build-pipeline)
- [nsh-icon](https://github.com/huacnlee/nsh-icon)
- [nshm 打包格式](https://nsh.dev/docs/nshm)、[Canvas](https://nsh.dev/docs/canvas)、[Shader](https://nsh.dev/elements/shader)
- [gpui-kit 图标与资源](https://gpui-kit.com/docs/assets)
- StencilKit:tern 仓库的 `lib/icons`、`lib/icons-build`、`tools/icons/lucide.ts`
