# 特效

调研日期 2026-12-29。粒子、光与材质,用着色器实时绘制,给加载、思考、聆听、说话这类持续的状态用。

特效不是图标的一种风格:它一直在动,没有四种风格、线宽与徽标,所以有自己的源目录(`effects/`)、入口(`…/effects`)和属性。

## 为什么用着色器

| 做法 | 放弃原因 |
|---|---|
| CSS 渐变加模糊 | 做不出折射、液面与上百颗粒子;NSH 没有对应能力 |
| Canvas 2D 逐帧画点 | 只适合粒子,材质画不了;每个框架要各写一遍 |
| Lottie、帧序列 | 体积大,颜色与活跃度不能在运行时改 |
| 各目标各写着色器 | 同一效果必然漂移 |

源写成**受限的 GLSL**:类型都在明处,Web 直接用,其他目标由 `toWgsl()`(`compiler/effects.ts`)逐行替换。反过来不行,WGSL 的类型可以省略,转成 GLSL 要做类型推导。

## 源

```
effects/lib.glsl             共用函数,只有用到的进产物
effects/stage.glsl           每个特效外面的一层:形变、玻璃罩、明暗、外发光、空闲与声音
effects/<name>/meta.json     名称、分组、三种颜色、起始时刻、参数、关键词
effects/<name>/effect.glsl   定义 vec4 effect(vec2 p)
effects/NOTICE               第三方版权声明,由编译器复制进带着色器的包
```

- `p` 的原点在中心,短边为 -1..1,y 向下。返回**预乘透明度**的颜色,背景透明。
- 可读的输入:`TIME`(秒)、`LEVEL`(活跃度 0..1)、`PX`(一个设备像素的长度)、`DETAIL`(20 点以下为 0,64 点以上为 1)、`C1` `C2` `C3`。
- 自己的参数写在 `meta.json` 的 `knobs`,着色器里用大写名读取(`warp` → `WARP`);没有用到的参数会报错。共用参数与空闲、声音由 `stage.glsl` 处理,特效里不用管。
- 顶层只写常量与函数,函数以行首的 `}` 收尾,一行一个声明,参数不得改写,`atan` 只用两个参数的写法。
- 不能用:三元运算、`mod`(用 `wrap`)、屏幕导数(用 `cover`)、预处理指令、没有花括号的 `if`、数组。标量与向量的 `min`、`max`、`clamp` 不能混用。编译器检查前五项,其余由 `crates/nsh`、`crates/gpui` 与 `crates/brayer` 的测试编译。
- 循环次数写成常量,实际数量用 `break` 控制,不超过 170 次。

## 参数

共 20 个参数槽(5 个 `vec4`):前 14 个是共用参数,登记在 `compiler/effects.ts` 的 `STAGE_PARAMS`,次序就是槽的次序,只能在末尾追加;其余 6 个留给特效自己的 `knobs`。

| 分组 | 参数 |
|---|---|
| 形状 | `scale` `deform` `breathe` `twist` |
| 颜色 | `brightness` `saturation` `shade` `glow` |
| 玻璃罩 | `glass` `refraction` `highlight` `dispersion` `lens` `rim` |

`meta.json` 里与参数有关的可选项:

- `defaults`:共用参数里与众不同的默认值,例如默认就开着玻璃罩。
- `knobs`:自己的参数,每个有中英文名称、范围、步长与默认值。
- `shell`:玻璃罩的半边长与圆角半径,默认是主体的圆;`glow-frame` 用圆角方。
- `fit`:开启玻璃罩时内容缩小的倍数。环、边框这类画在边缘的图形要大于 1,否则落在折射区里看不见。

**状态**:`idle` 为真时放慢、收敛并褪色,由 `activation` 与 `settle` 决定过渡的秒数。

**声音**:`sound` 是低、中、高三个频段的音量,各 0 到 1,低频推动形变,中频推动流动,高频推动高光。Web 传每帧调用的函数,`@zerx-icons/<框架>/sound` 的 `createSound()` 把麦克风或媒体元素变成这样的函数;NSH、gpui 与 Brayer 传三个数,采集由应用负责。

## 设计规则

- **主体半径 0.8333**(`R`),即 24 网格里的 Ø20,与图标并排时大小一致。光晕在画布边缘前淡出到 0,不能被切断。
- **一个特效讲一件事**:一种材质,或一种粒子的运动。
- **小尺寸另行取舍**:`DETAIL` 减少粒子、加粗线条、去掉火星;圆点不小于 0.85 像素(`dot_size`)。16 点下要认得出。
- **浅色与深色都成立**:不靠纯加色发光,颜色不超过自身的透明度。
- **颜色全部来自 `C1`–`C3`**,默认值取色板,相邻色系依次过渡。发光的材质用 `lift()` 处理近黑色,`currentColor` 在浅色主题下才有明暗。
- **`LEVEL` 只改幅度与亮度**,不改相位速度,否则音量变化时画面会跳。
- **`still` 选最有代表性的一刻**:它是起始帧,也是减少动态效果时停住的那一帧。
- 每秒闪烁不超过 3 次。
- **默认参数下的样子就是成品**:参数用来微调,不靠它补救。每个参数调到两端都要看得出变化,`crates/gpui` 的测试会检查。

## 各目标

| 目标 | 实现 |
|---|---|
| Web | `packages/core/effect.js`:WebGL 2。全页共用一个上下文,画完拷进各自的 2D 画布;浏览器只允许约 16 个上下文。没有 WebGL 2 时画静止的渐变球 |
| NSH | `crates/nsh/src/effect`:`Shader` 元素,WGSL。同一个特效只编译一次。没有着色器的环境画纯色圆 |
| gpui、gpui-kit | `crates/gpui/src/effect`,feature `effects`:WGSL,wgpu 离屏绘制后读回,作为图像交给 gpui。没有 GPU 时画纯色圆;不支持 wasm |
| Brayer | `crates/brayer/src/effect`,feature `effects`:WGSL,作为框架的 `RenderNode` 直接画进自己的图层,不读回 |
| FluxDown、静态 SVG | 不适用 |

- gpui 没有公开自定义着色器,所以要读回。绘制、编译与等待都在后台线程;画好后通知视图,重绘时显示这一帧并开始下一帧,画面因此晚一帧。gpui 的图像要**直通**透明度的 BGRA。Apple 芯片、120 Hz、48 点、发布构建实测:一个特效约多占单核 5%,18 个约 65%,都保持 120 fps(加入 `stage.glsl` 之前测得)。
- gpui 的测试模式会立即重绘脏窗口。时刻没有前进就不能再要新的一帧,否则使用者的 `run_until_parked` 不会返回。
- 离开视口、标签页在后台、`paused`、系统要求减少动态效果时都不再重画。
- `currentColor` 只有 Web 支持;NSH 与 gpui 传主题色,Brayer 用 `text_color()`,绘制时取元素的文字颜色。Web 上继承的文字颜色没有变化事件,运行时给画布一个 1 ms 的 `color` 过渡,靠 `transitionend` 得知主题切换。
- Svelte 组件里不能有名为 `effect` 的变量,否则 `$effect` 会被当成 store 订阅。
- 一个 NSH crate 只能注册一个原生模块,所以 `<EffectIcon>` 与 `<MotionIcon>` 都从 `zerx-icons-nsh/motion` 引入。

## 新增一个特效

1. 写 `meta.json` 与 `effect.glsl`,运行 `bun run build`。
2. 在官网「特效」页看:20、48、128 px,浅色与深色,活跃度 0 与 1,文字颜色,空闲与思考中,玻璃罩开与关。
3. 运行 `bun run check`、`cargo test`(在 `crates/nsh`)与 `cargo test --features effects`(在 `crates/gpui` 与 `crates/brayer`;前者同时检查光晕没有被画布边缘切断)。

## 参考

- [thinking-orbs](https://github.com/Jakubantalik/thinking-orbs):每个状态一种动作,大小两套分别调校。
- [Siri Glass Orb](https://www.z1han.com/works/siri27):用到边缘的距离控制折射,光强按 `w / (d + w)` 衰减。
- [openlive 的 waveOrb](https://github.com/katipally/openlive/blob/main/apps/web/src/lib/waveOrb.ts):全页共用一个 WebGL 上下文。
- [NSH Shader](https://nsh.dev/elements/shader)

以上只参考做法。

- [LerSent001/orb](https://github.com/LerSent001/orb)(MIT):参数面板、空闲与思考中两种状态、声音响应与玻璃罩的构成;`voice-membrane` 等 11 个特效的画面参考它的预设,按本项目的规则重写。`stage.glsl` 的轮廓形变与折射曲线改写自它的着色器,版权声明见 `effects/NOTICE`。
