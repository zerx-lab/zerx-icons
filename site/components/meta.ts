// 读取并校验 components/<name>/meta.json。只在生成页面时用。
import { dirname, join, basename } from "node:path";
import { z } from "zod";
import { ROOT } from "../../compiler/ir.ts";

const bilingual = z.object({ en: z.string(), zh: z.string() });
/** `disabledWhen`:另一个控件取这个值时,本控件不起作用,置灰禁用。 */
const identified = { prop: z.string(), label: bilingual, disabledWhen: z.object({ prop: z.string(), equals: z.union([z.string(), z.number(), z.boolean()]) }).optional() };
const control = z.discriminatedUnion("control", [
  z.object({ ...identified, control: z.literal("switch"), default: z.boolean() }),
  z.object({ ...identified, control: z.literal("select"), options: z.array(z.string()).min(1), default: z.string() }),
  z.object({ ...identified, control: z.literal("text"), default: z.string() }),
  z.object({ ...identified, control: z.literal("number"), default: z.number() }),
]);
const schema = z.object({
  title: z.string(),
  group: z.string(),
  description: bilingual,
  parts: z.array(
    z.object({
      name: z.string(),
      props: z.array(z.object({ name: z.string(), type: z.string(), default: z.string().optional(), description: bilingual })),
    }),
  ),
  demos: z.array(z.object({ id: z.string(), title: bilingual, description: bilingual.optional(), height: z.number().positive() })),
  playground: z.array(control),
  showcase: z.object({ demo: z.string(), span: z.union([z.literal(1), z.literal(2)]) }),
});

export type Bilingual = z.infer<typeof bilingual>;
export type Control = z.infer<typeof control>;
export type Component = z.infer<typeof schema> & { name: string };

/** 按标题排序;`components/` 下新增目录即自动出现。 */
export async function loadComponents(): Promise<Component[]> {
  const files = await Array.fromAsync(new Bun.Glob("components/*/meta.json").scan({ cwd: ROOT }));
  const components = await Promise.all(
    files.map(async (file) => {
      const parsed = schema.safeParse(await Bun.file(join(ROOT, file)).json());
      if (!parsed.success) throw new Error(`${file} 不符合 docs/components.md 的格式:\n${z.prettifyError(parsed.error)}`);
      return { ...parsed.data, name: basename(dirname(file)) };
    }),
  );
  return components.sort((a, b) => a.title.localeCompare(b.title, "en"));
}
