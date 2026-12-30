/**
 * AskUserQuestions 的框架无关部分。样式在 `styles/ask-user-questions.css`,手感记录在
 * `components/ask-user-questions/craft.md`。高亮、选中底合并与焦点环和 checkbox-group 用同一套实现。
 *
 * 状态:框架持有 `currentIndex`、`answers`(都可受控)和校验错误 `error`;其余归行为。
 * `view = askView(questions, currentIndex, answers)`,为 `null` 时只渲染空卡片。
 *
 * ```
 * <div {...askAttrs({ size })}>                                ← askBehavior
 *   view 为空:<p data-part="empty">No questions.</p>,否则:
 *   <div data-part="counter">{view.counter}</div>
 *   <div data-part="region">                                   ← layout 的 regionBehavior { open: true, tier: "slow" }
 *     <div data-part="region-content">
 *       <div data-part="question" key={view.id}>               换题整块重建
 *         <h3 data-part="title" id={titleId}>{question.title}</h3>
 *         view.mode === "text":
 *           <div {...askFreeAttrs(view)}>
 *             <textarea {...askFieldAttrs(view, errorId)} />     不绑值和事件,归行为
 *           </div>
 *         否则:
 *           <div {...askRowsAttrs(view, titleId)}>
 *             <div data-part="highlight" aria-hidden="true" />
 *             <div data-part="merge-layer" aria-hidden="true" />
 *             逐个选项:
 *             <div {...askRowAttrs(view, index)}>
 *               chipLeft:<span data-part="slot">{序号}</span>
 *               <span data-part="text">
 *                 <span data-part="label"><span aria-hidden="true">{title}</span><span>{title}</span></span>
 *                 [" " <span data-part="description">{description}</span>]
 *               </span>
 *               chipLeft 且单选:<span data-part="end">{箭头}</span>
 *               非 chipLeft:<span data-part="slot">{序号}[单选:{箭头}]</span>
 *             </div>
 *             序号:<span data-part="chip" aria-hidden="true">{index + 1}</span>
 *             箭头:<span data-part="arrow" aria-hidden="true">glyphs.arrowRight</span>
 *             [allowOther:同样结构的 <div {...askOtherAttrs(view)}>,文字处是
 *               <textarea {...askFieldAttrs(view)} />;单选的箭头是
 *               <button type="button" data-part="arrow" data-submit tabindex="-1" aria-label="Submit answer">]
 *             <div data-part="focus-ring" aria-hidden="true" />
 *           </div>
 *       </div>
 *     </div>
 *   </div>
 *   <div data-part="footer">
 *     <div data-part="footer-start" data-zx-layout="">          ← layout 的 behavior
 *       [back] [error && <span data-part="error" role="alert" id={errorId}>{error}</span>]
 *     </div>
 *     <div data-part="footer-end" data-zx-layout="">            ← layout 的 behavior
 *       [skip] [submit]
 *     </div>
 *   </div>
 * </div>
 * 按钮:<span data-part="action">  ← itemBehavior(askActionItem),退场期间带 data-exiting
 *         <Button size="compact" data-action="back|skip|submit">
 * back:ghost,前置 arrowLeft;skip:ghost,后置 arrowRight;
 * submit:primary,disabled={!view.canSubmit},文字后跟 <span data-part="key" aria-hidden="true">⌘↵ 或 ⌃↵</span>
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { part } from "../primitives/dom";
import * as highlight from "../primitives/highlight";
import type { ItemOptions } from "../primitives/layout";
import * as merge from "../primitives/merge";
import { lastInput, trackModality } from "../primitives/modality";
import { focusRing, focusRowOnPress } from "./focus-ring";
import { isMacPlatform } from "./kbd";

export type AskUserQuestionsSize = "default" | "compact";

export interface AskUserOption {
  id?: string | undefined;
  title: string;
  description?: string | undefined;
}

export interface AskUserQuestion {
  id?: string | undefined;
  title: string;
  options?: readonly AskUserOption[] | undefined;
  multiSelect?: boolean | undefined;
  allowOther?: boolean | undefined;
  otherPlaceholder?: string | undefined;
  /** 默认 `true`。 */
  skippable?: boolean | undefined;
  nextLabel?: string | undefined;
  /** 默认 `inline`。 */
  layout?: "inline" | "stacked" | undefined;
  /** 默认 `right`。 */
  chipPosition?: "left" | "right" | undefined;
  freeText?: boolean | undefined;
  freeTextPlaceholder?: string | undefined;
  /** 默认 `true`。 */
  freeTextMultiline?: boolean | undefined;
  freeTextValidate?: ((value: string) => string | null) | undefined;
}

export interface AskUserAnswer {
  questionId: string;
  selectedIds: string[];
  otherText?: string | undefined;
  skipped: boolean;
}

export type AskUserAnswers = Record<string, AskUserAnswer>;

export const ASK_EMPTY_TEXT = "No questions.";
export const ASK_BACK_LABEL = "Back";

export interface AskView {
  question: AskUserQuestion;
  id: string;
  index: number;
  counter: string;
  mode: "single" | "multi" | "text";
  options: readonly AskUserOption[];
  answer: AskUserAnswer;
  /** 自定义回答或自由输入里有非空白文字。 */
  filled: boolean;
  /** 行组唯一的 Tab 停靠行。 */
  tabStop: number;
  back: boolean;
  skip: boolean;
  submit: boolean;
  submitLabel: string;
  canSubmit: boolean;
}

export function askOptionId(option: AskUserOption, index: number): string {
  return option.id ?? `o-${index}`;
}

export function askView(
  questions: readonly AskUserQuestion[],
  currentIndex: number,
  answers: AskUserAnswers,
): AskView | null {
  const count = questions.length;
  const index = Math.max(0, Math.min(Math.trunc(currentIndex) || 0, count - 1));
  const question = questions[index];
  if (!question) return null;
  const id = question.id ?? `q-${index}`;
  const answer = answers[id] ?? { questionId: id, selectedIds: [], skipped: false };
  const mode = question.freeText ? "text" : question.multiSelect ? "multi" : "single";
  const options = mode === "text" ? [] : (question.options ?? []);
  const filled = Boolean(answer.otherText?.trim());
  return {
    question,
    id,
    index,
    counter: `Question ${index + 1} of ${count}`,
    mode,
    options,
    answer,
    filled,
    tabStop: Math.max(
      0,
      options.findIndex((option, i) => answer.selectedIds.includes(askOptionId(option, i))),
    ),
    back: count > 1 && index > 0,
    skip: count > 1 && question.skippable !== false,
    submit: mode !== "single",
    submitLabel: question.nextLabel ?? (index === count - 1 ? "Finish" : "Continue"),
    canSubmit: mode === "text" ? filled : answer.selectedIds.length > 0 || filled,
  };
}

export function askAttrs({ size }: { size?: AskUserQuestionsSize | undefined } = {}): Attrs {
  return { class: "zx-ask-user-questions", "data-zx-size": size };
}

export function askRowsAttrs(view: AskView, titleId: string): Attrs {
  return {
    "data-part": "rows",
    role: view.mode === "multi" ? "group" : "radiogroup",
    "aria-labelledby": titleId,
    "data-mode": view.mode,
    "data-layout": view.question.layout ?? "inline",
    "data-chip": view.question.chipPosition ?? "right",
  };
}

export function askRowAttrs(view: AskView, index: number): Attrs {
  const option = askOptionId(view.options[index] as AskUserOption, index);
  const selected = view.answer.selectedIds.includes(option);
  return {
    "data-part": "item",
    "data-zx-item": "",
    "data-option": option,
    "data-selected": flag(selected),
    role: view.mode === "multi" ? "checkbox" : "radio",
    "aria-checked": selected ? "true" : "false",
    tabindex: index === view.tabStop ? 0 : -1,
  };
}

export function askOtherAttrs(view: AskView): Attrs {
  return { "data-part": "item", "data-zx-item": "", "data-other": "", "data-selected": flag(view.filled) };
}

export function askFreeAttrs(view: AskView): Attrs {
  return {
    "data-part": "free",
    "data-filled": flag(view.filled),
    "data-multiline": flag(view.question.freeTextMultiline !== false),
  };
}

export function askFieldAttrs(
  view: AskView,
  errorId?: string | null,
): Attrs & { rows: number; placeholder: string } {
  const { question } = view;
  const placeholder =
    view.mode === "text"
      ? (question.freeTextPlaceholder ?? "Type your answer…")
      : (question.otherPlaceholder ?? "Type your own answer…");
  return {
    "data-part": "field",
    rows: 1,
    placeholder,
    "aria-label": view.mode === "text" ? question.title : placeholder,
    "aria-invalid": errorId ? "true" : undefined,
    "aria-describedby": errorId ?? undefined,
  };
}

export const askActionItem: ItemOptions = { hidden: { opacity: 0, scale: 0.85 } };

export interface AskBehaviorOptions {
  questions: readonly AskUserQuestion[];
  currentIndex: number;
  answers: AskUserAnswers;
  onCurrentIndexChange: (index: number) => void;
  onAnswersChange: (answers: AskUserAnswers) => void;
  onErrorChange: (error: string | null) => void;
  onComplete?: ((answers: AskUserAnswers) => void) | undefined;
  onSkip?: ((questionId: string, index: number) => void) | undefined;
}

/** 挂载顺序;数字键只由其中一个实例响应。 */
const instances: HTMLElement[] = [];

/** 含焦点的实例;焦点在包住若干实例的容器上时取其中最后挂载的,否则取最后挂载的。 */
function responder(): HTMLElement | undefined {
  const active = document.activeElement;
  // 使用方的 `lib` 可能只到 ES2022,不用 findLast。
  const newest = [...instances].reverse();
  return newest.find((root) => root.contains(active)) ?? newest.find((root) => active?.contains(root)) ?? newest[0];
}

const DIGIT = /^[1-9]$/;

export function askBehavior(root: HTMLElement, initial: AskBehaviorOptions): Behavior<AskBehaviorOptions> {
  trackModality();
  let options = initial;
  // 事件之间框架可能还没重新渲染,写入以这里的最新值为准。
  let index = initial.currentIndex;
  let answers = initial.answers;
  let shown: string | undefined;
  let restore = false;
  let bound: { rows: HTMLElement; destroy(): void } | null = null;
  const events = new AbortController();
  const listen = { signal: events.signal };

  const view = () => askView(options.questions, index, answers);
  const field = () => root.querySelector<HTMLTextAreaElement>('[data-part="field"]');

  function write(answer: AskUserAnswer): void {
    answers = { ...answers, [answer.questionId]: answer };
    options.onAnswersChange(answers);
  }

  function go(next: number): void {
    // 只有焦点环正显示着(键盘操作)才把焦点带到新题。
    const active = document.activeElement;
    restore = lastInput() === "keyboard" && active !== null && Boolean(bound?.rows.contains(active));
    index = next;
    options.onErrorChange(null);
    options.onCurrentIndexChange(next);
  }

  function advance(from: number): void {
    if (from < options.questions.length - 1) go(from + 1);
    else options.onComplete?.(answers);
  }

  function select(option: string): void {
    const current = view();
    if (!current || current.mode === "text") return;
    const { id, answer } = current;
    if (current.mode === "multi") {
      const selectedIds = answer.selectedIds.includes(option)
        ? answer.selectedIds.filter((other) => other !== option)
        : [...answer.selectedIds, option];
      write({ ...answer, selectedIds, skipped: false });
      return;
    }
    write({
      questionId: id,
      selectedIds: [option],
      ...(current.filled && { otherText: answer.otherText }),
      skipped: false,
    });
    advance(current.index);
  }

  function submit(): void {
    const current = view();
    if (!current) return;
    const { id, answer, mode } = current;
    const text = answer.otherText?.trim();
    if (mode === "multi") {
      if (!current.canSubmit) return;
      write({ questionId: id, selectedIds: answer.selectedIds, ...(text && { otherText: text }), skipped: false });
    } else {
      if (!text) return;
      const error = mode === "text" ? current.question.freeTextValidate?.(text) : null;
      if (error) {
        options.onErrorChange(error);
        return;
      }
      write({ questionId: id, selectedIds: [], otherText: text, skipped: false });
    }
    advance(current.index);
  }

  function skip(): void {
    const current = view();
    if (!current || !current.skip) return;
    write({ ...current.answer, skipped: true });
    options.onSkip?.(current.id, current.index);
    advance(current.index);
  }

  function back(): void {
    const current = view();
    if (current?.back) go(current.index - 1);
  }

  function type(value: string): void {
    const current = view();
    if (!current) return;
    const { answer, mode } = current;
    const replaces = mode === "single" && value.trim() !== "";
    write({ ...answer, otherText: value, selectedIds: replaces ? [] : answer.selectedIds, skipped: false });
    if (mode === "text") options.onErrorChange(null);
  }

  /** 高度先置 0 再取内容高;超过 1.5 行时行改为顶对齐。 */
  function resize(area: HTMLTextAreaElement): void {
    area.style.height = "0";
    const height = area.scrollHeight;
    area.style.height = `${height}px`;
    const line = parseFloat(getComputedStyle(area).lineHeight);
    area.closest('[data-part="item"]')?.toggleAttribute("data-multiline", height > line * 1.5);
  }

  function move(row: HTMLElement): void {
    if (row.hasAttribute("data-other")) field()?.focus({ preventScroll: true });
    else row.focus({ preventScroll: true });
  }

  function bind(): void {
    const rows = root.querySelector<HTMLElement>('[data-part="rows"]');
    if (rows === bound?.rows) return;
    bound?.destroy();
    bound = null;
    if (!rows) return;
    const press = new AbortController();
    // 选中行不画高亮(样式隐藏),但仍记为当前行,提交箭头跟着它。
    const hover = highlight.behavior(rows, {
      highlight: part(rows, "highlight"),
      isSelected: () => false,
    });
    const merging = merge.behavior(rows, { fadeIn: false });
    const ring = focusRing(rows);
    focusRowOnPress(rows, press.signal);
    bound = {
      rows,
      destroy() {
        press.abort();
        ring.destroy();
        merging.destroy();
        hover.destroy();
      },
    };
  }

  function sync(): void {
    bind();
    const current = view();
    const area = field();
    if (area && current) {
      const value = current.answer.otherText ?? "";
      if (area.value !== value) area.value = value;
      resize(area);
    }
    if (current?.id === shown) return;
    shown = current?.id;
    if (current?.mode === "text") area?.focus({ preventScroll: true });
    else if (restore && bound) {
      const first = bound.rows.querySelector<HTMLElement>("[data-zx-item]");
      if (first) move(first);
    }
    restore = false;
  }

  function onRowsKey(event: KeyboardEvent, target: Element): void {
    const row = target.closest<HTMLElement>("[data-zx-item]");
    if (!row || !bound) return;
    const area = target instanceof HTMLTextAreaElement ? target : null;
    const rows = [...bound.rows.querySelectorAll<HTMLElement>("[data-zx-item]")];
    const at = rows.indexOf(row);
    const { key } = event;
    let next: HTMLElement | undefined;
    if (key === "ArrowDown") {
      if (area && (area.selectionStart !== area.value.length || area.selectionEnd !== area.value.length)) return;
      next = rows[(at + 1) % rows.length];
    } else if (key === "ArrowUp") {
      if (area && (area.selectionStart !== 0 || area.selectionEnd !== 0)) return;
      next = rows[(at - 1 + rows.length) % rows.length];
    } else if (area) {
      // 单选的自定义行:Enter 提交,Shift+Enter 换行;多选的 Enter 就是换行。
      if (key !== "Enter" || event.shiftKey || view()?.mode !== "single") return;
      event.preventDefault();
      submit();
      return;
    } else if (key === "Home") next = rows[0];
    else if (key === "End") next = rows[rows.length - 1];
    else if (key === "ArrowLeft" || key === "ArrowRight") {
      const forward = (key === "ArrowRight") !== (getComputedStyle(root).direction === "rtl");
      if (forward) skip();
      else back();
    } else if (key === " " || key === "Enter") {
      if (event.metaKey || event.ctrlKey) return;
      if (row.hasAttribute("data-other")) field()?.focus({ preventScroll: true });
      else if (!event.repeat) select(row.dataset.option as string);
    } else return;
    event.preventDefault();
    event.stopPropagation();
    if (next) move(next);
  }

  // ⌘/Ctrl+Enter 在卡内任意处提交,捕获阶段拦下,聚焦的按钮和行不再响应。
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.key !== "Enter" || event.isComposing || !(isMacPlatform() ? event.metaKey : event.ctrlKey)) return;
      if (view()?.submit !== true) return;
      event.preventDefault();
      event.stopPropagation();
      submit();
    },
    { capture: true, signal: events.signal },
  );
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.defaultPrevented || event.isComposing || event.keyCode === 229 || event.altKey) return;
      const target = event.target as Element;
      if (bound?.rows.contains(target)) onRowsKey(event, target);
      else if (target.matches('[data-part="field"]') && event.key === "Enter" && !event.shiftKey) {
        // 自由输入:单行时 Enter 直接提交。
        if (view()?.question.freeTextMultiline !== false) return;
        event.preventDefault();
        submit();
      }
    },
    listen,
  );
  document.addEventListener(
    "keydown",
    (event) => {
      if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
      if (!DIGIT.test(event.key) || responder() !== root) return;
      if ((event.target as Element).closest?.("input, textarea, select, [contenteditable]")) return;
      const current = view();
      if (!current || current.mode === "text") return;
      const at = Number(event.key) - 1;
      const option = current.options[at];
      if (option) select(askOptionId(option, at));
      else if (at === current.options.length && current.question.allowOther) field()?.focus({ preventScroll: true });
      else return;
      event.preventDefault();
    },
    listen,
  );
  root.addEventListener(
    "click",
    (event) => {
      const target = event.target as Element;
      const action = target.closest<HTMLElement>("[data-action]")?.dataset.action;
      if (action === "back") back();
      else if (action === "skip") skip();
      else if (action === "submit" || target.closest("[data-submit]")) submit();
      else {
        const row = target.closest<HTMLElement>('[data-part="rows"] [data-zx-item]');
        if (row?.dataset.option !== undefined) select(row.dataset.option);
        else if (row || target.closest('[data-part="free"]')) field()?.focus({ preventScroll: true });
      }
    },
    listen,
  );
  root.addEventListener(
    "input",
    (event) => {
      const area = event.target as HTMLTextAreaElement;
      if (area.dataset.part !== "field") return;
      resize(area);
      type(area.value);
    },
    listen,
  );

  instances.push(root);
  sync();

  return {
    update(next) {
      options = next;
      index = next.currentIndex;
      answers = next.answers;
      sync();
    },
    destroy() {
      events.abort();
      bound?.destroy();
      instances.splice(instances.indexOf(root), 1);
    },
  };
}
