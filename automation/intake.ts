// 检查图标与特效需求是否符合 CONTRIBUTING.md,由 .github/workflows/intake.yml 在 issue 新建、编辑、重开时运行。
// 只按表单字段判断,不用 AI。通过的打 `accepted`,noop 只实现带这个标签的 issue。
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
export const KINDS = ["icon", "effect"] as const;
export type Kind = (typeof KINDS)[number];

/** 每个作者同时排队的需求上限;维护者不限。 */
export const MAX_OPEN = 3;
const LENGTH = [10, 600] as const;
const MAX_NAME = 40;

/** 表单里必填的长文本,键是标题。 */
export const TEXTS: Record<Kind, readonly string[]> = {
  icon: ["图形 / Shape", "用途 / Usage"],
  effect: ["画面 / Look", "运动 / Motion", "用途 / Usage"],
};
export const NAME = "名称 / Name";
export const TERMS = "确认 / Confirm";
const TERM_COUNT = 3;

/** GitHub 把表单渲染成 `### 标题` 加正文。同名标题只认第一个,避免正文里伪造字段。 */
export function parseForm(body: string): Map<string, string> {
  const fields = new Map<string, string>();
  for (const section of `\n${body.replaceAll("\r", "")}`.split("\n### ").slice(1)) {
    const end = section.indexOf("\n");
    const title = (end < 0 ? section : section.slice(0, end)).trim();
    const value = end < 0 ? "" : section.slice(end).trim();
    if (!fields.has(title)) fields.set(title, value === "_No response_" ? "" : value);
  }
  return fields;
}

export interface Context {
  /** 已占用的名称 → 占用者。 */
  taken: ReadonlyMap<string, string>;
  /** 该作者其他已接受、未关闭的需求数。 */
  open: number;
}

/** 列出全部不合规之处;空数组即通过。 */
export function problems(kind: Kind, fields: ReadonlyMap<string, string>, { taken, open }: Context): string[] {
  const found: string[] = [];
  const name = fields.get(NAME) ?? "";
  if (!/^[a-z][a-z0-9]*(-[a-z0-9]+)*$/.test(name) || name.length > MAX_NAME) {
    found.push(`**${NAME}**:要用英文 kebab-case,以字母开头,不超过 ${MAX_NAME} 个字符。 / Use kebab-case, start with a letter, at most ${MAX_NAME} characters.`);
  } else if (taken.has(name)) {
    found.push(`**${NAME}**:\`${name}\` 已被占用(${taken.get(name)})。 / This name is taken.`);
  }
  for (const title of TEXTS[kind]) {
    const { length } = [...(fields.get(title) ?? "")];
    if (length < LENGTH[0] || length > LENGTH[1]) found.push(`**${title}**:需要 ${LENGTH[0]}–${LENGTH[1]} 字,现在是 ${length} 字。 / Needs ${LENGTH[0]}–${LENGTH[1]} characters, has ${length}.`);
  }
  const ticked = (fields.get(TERMS) ?? "").match(/^- \[x\] /gim)?.length ?? 0;
  if (ticked < TERM_COUNT) found.push(`**${TERMS}**:${TERM_COUNT} 项都要勾选。 / Tick all ${TERM_COUNT} boxes.`);
  if (open >= MAX_OPEN) found.push(`你已有 ${open} 个需求在排队,上限 ${MAX_OPEN} 个。等其中一个完成后,编辑本 issue 即可重新检查。 / You already have ${open} requests queued; edit this issue once one is done.`);
  return found;
}

/** 源目录里的名称与别名。 */
async function existing(kind: Kind): Promise<Map<string, string>> {
  const directory = join(ROOT, `${kind}s`);
  const taken = new Map<string, string>();
  if (!existsSync(directory)) return taken;
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (!entry.isDirectory()) continue;
    taken.set(entry.name, "已有 / exists");
    const { aliases = [] } = (await Bun.file(join(directory, entry.name, "meta.json")).json()) as { aliases?: string[] };
    for (const alias of aliases) taken.set(alias, `\`${entry.name}\` 的别名 / alias`);
  }
  return taken;
}

function gh(...args: string[]): string {
  const { exitCode, stdout, stderr } = Bun.spawnSync(["gh", ...args]);
  if (exitCode !== 0) throw new Error(`gh ${args.slice(0, 2).join(" ")}:${stderr.toString().trim()}`);
  return stdout.toString();
}

interface Issue {
  number: number;
  title: string;
  body: string | null;
  state: string;
  user: { login: string };
  author_association: string;
  labels: { name: string }[];
}

async function main() {
  const { issue } = (await Bun.file(process.env.GITHUB_EVENT_PATH ?? "").json()) as { issue: Issue };
  const labels = new Set(issue.labels.map(({ name }) => name));
  const kind = KINDS.find((candidate) => labels.has(candidate));
  if (!kind || issue.state !== "open") return;

  const fields = parseForm(issue.body ?? "");
  const queued = JSON.parse(gh("issue", "list", "--state", "open", "--label", "accepted", "--label", kind, "--limit", "200", "--json", "number,title,author")) as {
    number: number;
    title: string;
    author: { login: string };
  }[];
  const others = queued.filter(({ number }) => number !== issue.number);
  const taken = await existing(kind);
  for (const { number, title } of others) taken.set(title.slice(kind.length + 2), `#${number}`);
  const trusted = issue.author_association === "OWNER" || issue.author_association === "MEMBER";
  const open = trusted ? 0 : others.filter(({ author }) => author.login === issue.user.login).length;

  const found = problems(kind, fields, { taken, open });
  const id = String(issue.number);
  const [add, remove] = found.length > 0 ? ["needs-info", "accepted"] : ["accepted", "needs-info"];
  const edit = ["issue", "edit", id, "--add-label", add];
  for (const label of [remove, "declined"]) if (labels.has(label)) edit.push("--remove-label", label);
  // 标题统一成 `icon: trash`,上面的重名检查靠它
  if (found.length === 0) edit.push("--title", `${kind}: ${fields.get(NAME)}`);
  gh(...edit);

  const comment =
    found.length > 0
      ? `还不能接受,请直接编辑本 issue,保存后会重新检查。14 天没有更新会自动关闭。\nNot accepted yet. Edit this issue to run the check again; it closes after 14 days without an update.\n\n${found.map((line) => `- ${line}`).join("\n")}`
      : "已接受,进入实现队列。完成后会有 PR 关联到这里,合并时自动关闭。\nAccepted and queued. A pull request will be linked here and closes this issue when merged.";
  if (labels.has(add)) gh("issue", "comment", id, "--edit-last", "--create-if-none", "--body", comment);
  else gh("issue", "comment", id, "--body", comment);
  console.log(`#${id} ${add}`);
}

if (import.meta.main) await main();
