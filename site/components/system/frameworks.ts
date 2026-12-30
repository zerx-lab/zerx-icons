// 框架支持表:内容按构建时各示例应用登记的组件生成,不手写。
import type { Bilingual, Component } from "../meta.ts";
import { type Target, TARGETS } from "../options.ts";
import type { SystemPage } from "./types.ts";

/** 组件名到已经支持它的目标。 */
export type Support = Record<string, Target[]>;

const same = (text: string): Bilingual => ({ en: text, zh: text });

const PACKAGES: Record<Target, string> = {
  react: "@zerx-ui/react",
  vue: "@zerx-ui/vue",
  svelte: "@zerx-ui/svelte",
  solid: "@zerx-ui/solid",
  gpui: "zerx-ui-gpui",
  nsh: "zerx-ui-nsh",
  brayer: "zerx-ui-brayer",
};

export function frameworks(components: Component[], support: Support): SystemPage {
  return {
    id: "frameworks",
    title: { en: "Frameworks", zh: "框架" },
    description: {
      en: "Seven frameworks share one set of tokens, motion and behavior. Every preview on this site runs the real component of the framework you picked.",
      zh: "7 个框架共用同一套 token、动效与行为。本站的每个预览,运行的都是所选框架的真实组件。",
    },
    sections: [
      {
        id: "setup",
        title: { en: "Add it to your app", zh: "接入你的应用" },
        blocks: [
          {
            kind: "text",
            text: {
              en: "Pick your framework. The packages are not published yet, so they install from a local copy of the repository.",
              zh: "选择你的框架。软件包尚未发布,从本地仓库安装。",
            },
          },
          { kind: "setup" },
        ],
      },
      {
        id: "previews",
        title: { en: "How the previews run", zh: "预览怎么运行" },
        blocks: [
          {
            kind: "table",
            head: [{ en: "Framework", zh: "框架" }, { en: "Package", zh: "包" }, { en: "Components", zh: "组件数" }, { en: "Preview", zh: "预览" }],
            rows: TARGETS.map(({ id, name, web }) => [
              same(name),
              PACKAGES[id],
              same(`${components.filter((component) => support[component.name]?.includes(id)).length} / ${components.length}`),
              web ? { en: "Mounted in the page", zh: "直接挂载在页面里" } : { en: "Rust compiled to WebAssembly, in an iframe", zh: "Rust 编译成 WebAssembly,放在 iframe 里" },
            ]),
          },
        ],
      },
      {
        id: "support",
        title: { en: "Component support", zh: "组件支持情况" },
        blocks: [
          {
            kind: "table",
            head: [{ en: "Component", zh: "组件" }, ...TARGETS.map(({ name }) => same(name))],
            rows: components.map(({ name, title }) => [same(title), ...TARGETS.map(({ id }) => (support[name]?.includes(id) ? { en: "Yes", zh: "有" } : same("–")))]),
          },
        ],
      },
    ],
  };
}
