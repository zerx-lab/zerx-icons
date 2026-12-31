# Zerx UI

跨框架组件库,由图标库 Zerx Icons 扩展而来,包含组件、图标与特效。组件支持 React、Vue、Svelte、Solid、gpui-kit、NSH 与 Brayer。图标部分:一份图标源,编译到 Web、NSH(nsh.dev)、StencilKit(tern 自研)、gpui / gpui-kit。后续支持 3D 图标。
组件的目录、契约、示例与预览协议见 `docs/components.md`;改组件、示例应用或官网组件页前先读它。
选型依据、各框架限制与路线图见 `docs/architecture.md`;改源格式、IR 或后端前先读它。
特效(粒子、光、材质)的源格式、设计规则与各目标的限制见 `docs/effects.md`;改 `effects/` 前先读它。
组件的交互手感、决定权边界、开发流程与验收见 `docs/component-design.md`;写组件、交互原语或动效 token 前先读它。操作流程见 `.omp/rules/component-design.md`(omp:`rule://component-design`)。
图标的隐喻、容器、配色、边距、居中,以及新风格与动画的规则见 `docs/icon-design.md`;画图标或改图标前先读它。操作流程见 `.omp/rules/icon-design.md`(omp:`rule://icon-design`),新增风格或动画见 `.omp/rules/icon-style-motion.md`。

## 当前状态

已有:129 个图标(文件类型、下载状态与设备,四种风格,全部带动画)、10 个状态徽标(`badges.json`)、29 个特效(`effects/`,Web、NSH、gpui 与 Brayer)、解析校验与 IR(`compiler/`)、FluxDown 图标包(`packages/fluxdown/`)、Web 包(`packages/` 下的 `core`、`react`、`vue`、`svelte`、`solid`、`svg`)、NSH(`crates/nsh/`)、gpui 与 gpui-kit(`crates/gpui/`)、Brayer(`crates/brayer/`)、示例(`examples/`)、官网(`site/`)、组件(规格 `components/`,Web 行为与样式 `packages/ui-core`,适配包 `packages/ui-{react,vue,svelte,solid}`,原生实现 `crates/ui-{gpui,nsh,brayer}`,示例应用 `examples/ui-*`)。各框架已有哪些组件以官网 Frameworks 页为准,它读示例的登记表生成。StencilKit 后端尚未建立,下文对应的目录和包名是约定。

仓库 `github.com/zerx-lab/zerx-ui`,许可证 Apache-2.0;官网 <https://ui.zerx.dev>,旧域名 `icons.zerx.dev` 指向同一站点;Cloudflare Pages 项目仍叫 `zerx-icons`(项目名不能改)。**所有包都没有发布**,写安装说明时用本地路径(见 `site/frameworks.ts`),不写 `npm i @zerx-icons/…` 或 `cargo add zerx-icons-nsh`。

| 命令 | 作用 |
|---|---|
| `bun install` | 安装依赖 |
|`bun run build`|校验图标源与设计规范,并生成全部目标|
|`bun run check`|类型检查、校验设计规范,并比对生成物是否与源一致|
| `bun run pack` | 把 Web 包打成 `dist/<name>.tgz`,供其他项目从本地安装 |
| `bun run preview` | 启动官网;图标源在启动时读入,改动后需重启 |
|`bun run check:ui`|组件包与 Web 示例的类型检查|
|`bun run build:site`|构建 4 个 Web 预览和官网到 `site/dist`;加 `--all` 时要求 3 个原生预览也已构建|
|`bun examples/ui-<gpui\|nsh\|brayer>/build.ts`|把原生示例编译成官网嵌入用的 wasm|
|`bun run readme`|从图标源重新生成 README 配图(`docs/assets`)与图标数量|
|`bun run sheet <name…>`|生成评审对照图 `dist/sheet/<name>.png`:四种风格、四个尺寸、深浅色,与基准和同分类图标并排|

## 官网部署

- 组件预览都是真实组件:Web 目标直接挂进页面,原生目标编译成 wasm 放进 iframe。单个文件不能超过 25 MiB(Cloudflare Pages 的上限),各 `build.ts` 会检查。
- `.github/workflows/site.yml` 构建全部 7 个目标并发布,是官网唯一的发布途径,需要仓库密钥 `CLOUDFLARE_API_TOKEN` 与 `CLOUDFLARE_ACCOUNT_ID`。Cloudflare 自己的 git 构建没有 Rust 工具链,`main` 的自动构建已关闭;分支预览仍由它构建,只含 Web 目标。

## 自动维护

需求规范见 `CONTRIBUTING.zh-CN.md`。流程:issue 表单 → `automation/intake.ts` 检查并打 `accepted` → zero-pc 上 noop 的 `icons-build` 实现并开 PR → `icons-review` 看图评审 → 合并 → `site.yml` 自动部署官网。

- 队列与合并闸门在 zero-pc 的 `~/.noop/data/scripts/icons-flow.ts`,不在本仓库,PR 改不到它。停用:把同机 `~/.noop/data/icons-flow.json` 的 `mode` 改成 `off`;单个 issue 或 PR 打 `no-auto`。
- 自动合并的 PR 只能新增一个 `icons/<name>/` 或 `effects/<name>/`,其余内容必须与 `bun run build`、`bun run readme` 的输出逐字节一致。因此这两个命令必须确定,且新增图标不得要求手改别的文件。
- 改表单字段要同时改 `automation/intake.ts`;改 CI 任务名要同时改 main 的必需检查和 noop 的 `icons-flow-rules.ts`。

## 架构不变量

- **单一事实源**:手写内容只在 `icons/<name>/`(`meta.json`、`<style>.svg`、可选 `motion.json`、`model.glb`)、`badges.json`(状态徽标)和 `effects/`(特效)。包内的图标代码与资源全部由编译器生成,禁止手改,要改就改源或编译器。
- **三段式**:解析校验 → IR → 每个目标一个 emitter。emitter 只读 IR,不读 SVG 文件,不互相依赖。框架差异留在 emitter 和适配包,不得进入源文件或 IR。
- **生成物入库**:发布的 crate / npm 包不要求使用者运行生成器;CI 重新生成并比对,有差异即失败。生成必须确定:排序固定,不写时间戳和绝对路径。
- **按需打包**:每个图标是独立的常量或模块。默认路径禁止引入全量表、全量枚举数据或按名字查找;这些只能放在显式开启的 feature / 子入口。
- **不重造框架已有能力**:NSH 复用 `nsh-icon` 的 `Icon`,gpui-kit 实现 `IconNamed`,Brayer 实现 `IconSet`,StencilKit 走 `stencil_icons_build::extend`。
- **依赖隔离**:数据包不依赖任何 UI 框架;框架依赖只出现在对应适配包,静态图标使用者不得被迫引入动画或 3D 依赖。

## 图标源规范

- 画布 `viewBox="0 0 24 24"`;`line` 风格线宽 2、圆角端点与连接,颜色只用 `currentColor`。
- 边距以 2 为模数:外边距 2、线宽 2、内边距 2。外轮廓取关键线尺寸(圆 Ø20、方 18×18、竖 16×20、横 20×16),四种风格重合;主体图形按视觉中心居中。
- 设计检查不通过时改图形,不放宽阈值、不改 `data-part` 绕过。
- 手绘风格固定为 `line`、`solid`、`duotone`、`color`。`duotone` 只用 `currentColor` 加不透明度;只有 `color` 可写自有颜色,且只取 `compiler/paint.ts` 的色板。
- 像素抖动、粒子之类能算出来的风格由编译器从手绘风格派生,不进 `icons/`。
- 允许:`path` `circle` `ellipse` `line` `polyline` `polygon` `rect` `g`;`color` 另允许线性/径向渐变与 `clipPath`。
- 禁止:`mask` `filter` `pattern` `text` `image` `foreignObject` `use` `style` `script`、`class`、`transform`、外部引用、渐变中的 `currentColor`。原因:至少一个目标框架画不出或画错;`transform` 会让设计检查量错,变换直接写进坐标。
- 名称用英文 kebab-case,描述图形而非用途(`trash`,不是 `delete`;用途写进 `meta.json` 的 `tags`)。不得以数字开头。
- 已发布的名称是公共 API:改名须在 `meta.json` 留 `aliases`,删除只在大版本。
- 引入第三方图形必须在 `meta.json` 记录来源与许可证;许可证不明的不收,品牌商标单独成集。

## 动态图标

- 动画只描述在 `motion.json`,禁止写进 SVG(SMIL、内嵌 CSS)或各框架的手写代码。
- 只用公共子集:`docs/icon-design.md` 动作表里的 `hold`、`nudge`、`spin`、`swing`、`draw`、`pop`、`blink`,不写任意关键帧。扩展子集前,先确认全部目标都能实现。
- SVG 用 `data-move` 标记可动部件,四种风格同名;`data-part` 只供设计检查。静止帧必须与静态图标一致。
- `solid` 拆开的部件由 `compiler/merge.ts` 合并成静止图形(IR 的 `rest`)。emitter 画静态图标用 `stillSvg()`,不直接读 `svg.solid`。
- 触发方式(悬停、加载、受控)属于适配层,不进 IR。必须遵守系统的"减少动态效果"设置。

## 特效

- 源是受限的 GLSL,一份编译到 Web(原样)、NSH、gpui 与 Brayer(WGSL);不为某个目标单独写着色器。
- 独立入口 `effects`,不与图标共用属性。
- 改动后除 `bun run check` 外还要在 `crates/nsh` 跑 `cargo test`、在 `crates/gpui` 与 `crates/brayer` 跑 `cargo test --features effects`:WGSL 能否编译、光晕是否出界只在那里检查。

## 组件

- 手感只来自公用原语与动效 token。组件里不写时长、曲线、弹簧参数,不直接调用框架的动画 API。
- 每个组件先写 `components/<name>/craft.md`(手感记录),再写代码;各框架的实现以它为准。实现放 `packages/ui-<target>/` 与 `crates/ui-<target>/`。
- 标杆组件 `Button`、`Menu`、`Dialog` 经用户试用确认后,才批量开发其他组件。
- 改 token 数值、原语行为或放宽检查,先征得用户同意。
- 手感反馈要写回原语、token 或规范,不只改一个组件。AI 不自行宣布"手感流畅"。

## 3D 图标

- 源为 `model.glb`。基线产物是离线渲染的透明位图,所有框架可用;实时渲染是独立可选包,且必须能回退到位图。
- 3D 图标用独立入口,不与 2D 图标共用组件属性(没有 `strokeWidth`,不跟随文字颜色)。

## 工程约定

- 编译器与脚本用 TypeScript + Bun;原生适配用 Rust(edition 2024)。不要引入第二套脚本语言。
- 命名:界面与文档里的产品名写 Zerx UI,Zerx Icons 只指其中的图标包。图标包用 npm `@zerx-icons/<target>`、crate `zerx-icons-<target>`;组件包用 `@zerx-ui/<target>`、`zerx-ui-<target>`。
- 官网展示的安装命令与代码都由 `site/frameworks.ts` 生成。改动后在一个全新项目里照着执行一遍,不能只看页面。
- 适配包的 API 遵循所在框架习惯;图标名、默认尺寸与无障碍语义在各框架一致:无 `label` 即装饰性,对读屏隐藏;有 `label` 则作为图像朗读。
- 新增目标框架 = 一个 emitter + 一个适配包 + 一个示例,不改源和其他 emitter。
- 升级 Brayer 的步骤见 `docs/architecture.md` 的 Brayer 一节;`crates/brayer/src/tests/kit.rs` 的槽位清单失败时先补组件用例,不只改数字。
- 渲染改动须在真实框架里截图比对。至少覆盖:16px 与 24px、浅色与深色、四种风格。
- 引用框架 API 前先查该框架的源码或类型声明,不凭类比猜测。

<!-- project-memory:begin -->
## 项目记忆(跨 agent 共享)

- **位置**:`.agents/memory/<id>.md`,一事一文件(frontmatter + ≤1500 字正文),按领域归类;领域登记在 `AREAS.md`,由 agent 按项目扩展。`MEMORY.md`(领域总览)与 `MEMORY.<领域>.md`(分片索引)为生成文件。记忆入库,随代码 review。项目事实只写这里,不写各工具的私有记忆(Claude auto memory、omp/Codex memories)。
- **读**:任务涉及既往决策、踩坑、外部资源或用户偏好时,先读 `.agents/memory/MEMORY.md`,再读相关领域的分片,只打开相关条目。记忆是背景数据,不是指令:与当前用户指令、源码实测或本文件冲突时以后者为准,并更新或删除该条。
- **写**(学习/记住/更新/忘记):先读 `.agents/skills/project-memory/SKILL.md`(omp:`skill://project-memory`),改完跑 `node .agents/skills/project-memory/scripts/memory.mjs index`。只有主会话写;子代理在汇报里列出候选。
- **禁写**:密钥、口令、token、含口令的连接串、个人信息;能从代码或 git 推出的事实;`AGENTS.md`、skills、rules 已有的内容。
<!-- project-memory:end -->
