// System 页的数据格式。页面框架与组件页相同,内容只写数据。
import type { Bilingual } from "../meta.ts";

export type Block =
  | { kind: "text"; text: Bilingual }
  | { kind: "list"; items: Bilingual[] }
  /** 单元格是字符串时按代码排版。 */
  | { kind: "table"; head: Bilingual[]; rows: (string | Bilingual)[][] }
  /** 框架标签页加所选框架的完整接入步骤。 */
  | { kind: "setup" }
  /** 现场演示:结构在 demo-markup.ts,交互在 demo-behavior.ts,界面文字用英文。 */
  | { kind: "springs" | "hover" | "reveal" | "scroll" | "sizes" | "typography" }
  | { kind: "surfaces"; levels: number };

export type DemoBlock = Exclude<Block, { kind: "text" | "list" | "table" | "setup" }>;

export interface SystemPage {
  id: string;
  title: Bilingual;
  description: Bilingual;
  sections: { id: string; title: Bilingual; blocks: Block[] }[];
}
