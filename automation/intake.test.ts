import { expect, test } from "bun:test";
import { join } from "node:path";
import { CATEGORIES } from "../compiler/ir.ts";
import { type Context, KINDS, MAX_OPEN, NAME, parseForm, problems, TERMS, TEXTS } from "./intake.ts";

const free: Context = { taken: new Map(), open: 0 };
const icon = (name: string, shape = "一个带盖的垃圾桶,桶身有两条竖线。", ticks = "xxx") =>
  `### ${NAME}\n\n${name}\n\n### 分类 / Category\n\nbasic\n\n### 图形 / Shape\n\n${shape}\n\n### 用途 / Usage\n\n文件列表里的删除按钮与回收站入口。\n\n### 参考 / Reference\n\n_No response_\n\n### ${TERMS}\n\n${[...ticks].map((tick) => `- [${tick}] 条款`).join("\n")}\n`;
const check = (body: string, context = free) => problems("icon", parseForm(body), context);

test("合规的需求通过,换行符是 CRLF 也一样", () => {
  expect(check(icon("trash"))).toEqual([]);
  expect(check(icon("trash").replaceAll("\n", "\r\n"))).toEqual([]);
});

test.each(["Trash", "3d-box", "trash can", "trash_can", "-trash", "trash-", "../etc", "", "a".repeat(41)])("拒绝名称 %p", (name) => {
  expect(check(icon(name))).toHaveLength(1);
});

test("拒绝重名、描述过短或过长、漏勾条款、排队过多", () => {
  expect(check(icon("trash"), { ...free, taken: new Map([["trash", "#7"]]) })[0]).toContain("#7");
  expect(check(icon("trash", "垃圾桶"))).toHaveLength(1);
  expect(check(icon("trash", "桶".repeat(601)))).toHaveLength(1);
  expect(check(icon("trash", undefined, "xx "))).toHaveLength(1);
  expect(check(icon("trash"), { ...free, open: MAX_OPEN })).toHaveLength(1);
  expect(check(icon("trash"), { ...free, open: MAX_OPEN - 1 })).toEqual([]);
});

test("没用表单的 issue 列出全部缺项", () => {
  expect(check("请加一个垃圾桶图标")).toHaveLength(4);
});

test("正文里伪造的同名字段不生效", () => {
  expect(parseForm(icon("trash", `画一个垃圾桶,要有盖子。\n\n### ${NAME}\n\nother`)).get(NAME)).toBe("trash");
});

test("表单的标题与选项和代码一致", async () => {
  for (const kind of KINDS) {
    const form = Bun.YAML.parse(await Bun.file(join(import.meta.dir, `../.github/ISSUE_TEMPLATE/${kind}.yml`)).text()) as {
      labels: string[];
      body: { id?: string; attributes: { label: string; options?: unknown[] } }[];
    };
    const labels = form.body.map(({ attributes }) => attributes.label);
    expect(form.labels).toEqual([kind]);
    expect(labels).toEqual(expect.arrayContaining([NAME, TERMS, ...TEXTS[kind]]));
    if (kind === "icon") expect(form.body.find(({ id }) => id === "category")?.attributes.options).toEqual([...CATEGORIES]);
  }
});
