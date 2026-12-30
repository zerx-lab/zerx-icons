// 生成静态 HTML 的小工具。中英两份都写进页面,由根元素的 lang 决定显示哪一份,不靠脚本替换,因此没有闪烁。
import { MESSAGES, type MessageKey } from "../i18n.ts";
import type { Bilingual } from "./meta.ts";

const ENTITIES: Record<string, string> = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" };
export const escape = (text: string) => text.replace(/[&<>"]/g, (character) => ENTITIES[character] ?? character);

/** 反引号里的内容写成行内代码。 */
const prose = (text: string) => escape(text).replace(/`([^`]+)`/g, "<code>$1</code>");

export const both = ({ en, zh }: Bilingual) => `<span class="l-en" lang="en">${prose(en)}</span><span class="l-zh" lang="zh-CN">${prose(zh)}</span>`;

export const message = (key: MessageKey): Bilingual => ({ en: MESSAGES.en[key], zh: MESSAGES.zh[key] });
export const say = (key: MessageKey) => both(message(key));

/** 只能放纯文本的属性(aria-label 等):写中文初值,脚本按语言改写。 */
export const labelled = (key: MessageKey) => `aria-label="${escape(MESSAGES.zh[key])}" data-i18n-label="${key}"`;

/** 放进 `<script type="application/json">` 的数据。 */
export const json = (value: unknown) => JSON.stringify(value).replace(/</g, "\\u003c");
