import {
  ASK_BACK_LABEL,
  ASK_EMPTY_TEXT,
  askActionItem,
  askAttrs,
  askBehavior,
  askFieldAttrs,
  askFreeAttrs,
  askOtherAttrs,
  askRowAttrs,
  askRowsAttrs,
  askView,
  type AskUserAnswer,
  type AskUserAnswers,
  type AskUserOption,
  type AskUserQuestion,
  type AskUserQuestionsSize,
  type AskView,
} from "@zerx-ui/core/ask-user-questions";
import { cx } from "@zerx-ui/core/attrs";
import { arrowLeft, arrowRight } from "@zerx-ui/core/glyphs";
import * as layout from "@zerx-ui/core/primitives/layout";
import { createSignal, createUniqueId, For, Show, splitProps, type JSX } from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs } from "./adapter.ts";
import { Button } from "./button.tsx";
import { Icon } from "./icon.tsx";
import { createShortcutMac } from "./kbd.tsx";
import { createExiting } from "./list.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/ask-user-questions.css";

export type { AskUserAnswer, AskUserAnswers, AskUserOption, AskUserQuestion, AskUserQuestionsSize };

export type AskUserQuestionsProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onSubmit" | "children"> & {
  questions: readonly AskUserQuestion[];
  currentIndex?: number;
  defaultCurrentIndex?: number;
  onCurrentIndexChange?: (index: number) => void;
  answers?: AskUserAnswers;
  defaultAnswers?: AskUserAnswers;
  onAnswersChange?: (answers: AskUserAnswers) => void;
  onComplete?: (answers: AskUserAnswers) => void;
  onSkip?: (questionId: string, index: number) => void;
  skipLabel?: string;
  size?: AskUserQuestionsSize;
};

const NO_ANSWERS: AskUserAnswers = {};

/** 一行的内容:序号在左时控件单独放行尾,否则和序号叠在同一格。 */
function Row(props: { index: number; left: boolean; single: boolean; control: JSX.Element; children: JSX.Element }): JSX.Element {
  const chip = () => (
    <span data-part="chip" aria-hidden="true">
      {props.index + 1}
    </span>
  );
  return (
    <Show
      when={props.left}
      fallback={
        <>
          {props.children}
          <span data-part="slot">
            {chip()}
            <Show when={props.single}>{props.control}</Show>
          </span>
        </>
      }
    >
      <span data-part="slot">{chip()}</span>
      {props.children}
      <Show when={props.single}>
        <span data-part="end">{props.control}</span>
      </Show>
    </Show>
  );
}

function Question(props: { view: AskView; error: string | null; errorId: string }): JSX.Element {
  const titleId = createUniqueId();
  const question = () => props.view.question;
  const left = () => question().chipPosition === "left";
  const single = () => props.view.mode === "single";

  return (
    <div data-part="question">
      <h3 data-part="title" id={titleId}>
        {question().title}
      </h3>
      <Show
        when={props.view.mode !== "text"}
        fallback={
          <div {...domAttrs(askFreeAttrs(props.view))}>
            <textarea {...domAttrs(askFieldAttrs(props.view, props.error ? props.errorId : null))} />
          </div>
        }
      >
        <div {...domAttrs(askRowsAttrs(props.view, titleId))}>
          <div data-part="highlight" aria-hidden="true" />
          <div data-part="merge-layer" aria-hidden="true" />
          <For each={props.view.options}>
            {(option, index) => (
              <div {...domAttrs(askRowAttrs(props.view, index()))}>
                <Row
                  index={index()}
                  left={left()}
                  single={single()}
                  control={
                    <span data-part="arrow" aria-hidden="true">
                      <Icon glyph={arrowRight} />
                    </span>
                  }
                >
                  <span data-part="text">
                    <span data-part="label">
                      <span aria-hidden="true">{option.title}</span>
                      <span>{option.title}</span>
                    </span>
                    <Show when={option.description}>
                      {" "}
                      <span data-part="description">{option.description}</span>
                    </Show>
                  </span>
                </Row>
              </div>
            )}
          </For>
          <Show when={question().allowOther}>
            <div {...domAttrs(askOtherAttrs(props.view))}>
              <Row
                index={props.view.options.length}
                left={left()}
                single={single()}
                control={
                  <button type="button" data-part="arrow" data-submit="" tabindex={-1} aria-label="Submit answer">
                    <Icon glyph={arrowRight} />
                  </button>
                }
              >
                <span data-part="text">
                  <textarea {...domAttrs(askFieldAttrs(props.view))} />
                </span>
              </Row>
            </div>
          </Show>
          <div data-part="focus-ring" aria-hidden="true" />
        </div>
      </Show>
    </div>
  );
}

function Action(props: {
  exiting: boolean;
  name: string;
  onExited: (name: string) => void;
  children: JSX.Element;
}): JSX.Element {
  const behavior = createBehavior(layout.itemBehavior, () => ({
    ...askActionItem,
    exiting: props.exiting,
    onExitComplete: () => props.onExited(props.name),
  }));
  return (
    <span data-part="action" data-exiting={props.exiting ? "" : undefined} ref={behavior.ref}>
      {props.children}
    </span>
  );
}

const actionKey = (name: string) => name;

function FooterGroup(props: {
  part: string;
  names: readonly string[];
  render: (name: string) => JSX.Element;
  children?: JSX.Element;
}): JSX.Element {
  const list = createExiting(() => props.names, actionKey);
  const behavior = createBehavior(layout.behavior, () => ({}));
  return (
    <div data-part={props.part} data-zx-layout="" ref={behavior.ref}>
      <For each={list.keys()}>
        {(key) => {
          const entry = list.entry(key);
          return (
            <Action name={key} exiting={entry().exiting} onExited={list.remove}>
              {props.render(key)}
            </Action>
          );
        }}
      </For>
      {props.children}
    </div>
  );
}

function Region(props: { children: JSX.Element }): JSX.Element {
  const behavior = createBehavior(layout.regionBehavior, () => ({ open: true, tier: "slow" as const }));
  return (
    <div data-part="region" ref={behavior.ref}>
      <div data-part="region-content">{props.children}</div>
    </div>
  );
}

export function AskUserQuestions(props: AskUserQuestionsProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "questions",
    "currentIndex",
    "defaultCurrentIndex",
    "onCurrentIndexChange",
    "answers",
    "defaultAnswers",
    "onAnswersChange",
    "onComplete",
    "onSkip",
    "skipLabel",
    "size",
    "class",
    "ref",
  ]);
  const [index, setIndex] = createControllable(
    () => local.currentIndex,
    local.defaultCurrentIndex ?? 0,
    (next) => local.onCurrentIndexChange?.(next),
  );
  const [values, setValues] = createControllable(
    () => local.answers,
    local.defaultAnswers ?? NO_ANSWERS,
    (next) => local.onAnswersChange?.(next),
  );
  const [error, setError] = createSignal<string | null>(null);
  const errorId = createUniqueId();
  const mac = createShortcutMac();
  const behavior = createBehavior(askBehavior, () => ({
    questions: local.questions,
    currentIndex: index(),
    answers: values(),
    onCurrentIndexChange: setIndex,
    onAnswersChange: setValues,
    onErrorChange: setError,
    onComplete: local.onComplete,
    onSkip: local.onSkip,
  }));
  const view = () => askView(local.questions, index(), values());

  function action(name: string): JSX.Element {
    if (name === "back") {
      return (
        <Button variant="ghost" size="compact" data-action="back" leadingIcon={<Icon glyph={arrowLeft} />}>
          {ASK_BACK_LABEL}
        </Button>
      );
    }
    if (name === "skip") {
      return (
        <Button variant="ghost" size="compact" data-action="skip" trailingIcon={<Icon glyph={arrowRight} />}>
          {local.skipLabel ?? "Skip"}
        </Button>
      );
    }
    return (
      <Button size="compact" data-action="submit" disabled={!view()?.canSubmit}>
        {view()?.submitLabel}
        <span data-part="key" aria-hidden="true">
          {mac() ? "⌘↵" : "⌃↵"}
        </span>
      </Button>
    );
  }

  return (
    <div
      {...rest}
      {...domAttrs(askAttrs({ size: local.size }))}
      class={cx("zx-ask-user-questions", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <Show when={view()} fallback={<p data-part="empty">{ASK_EMPTY_TEXT}</p>}>
        {(current) => (
          <>
            <div data-part="counter">{current().counter}</div>
            <Region>
              {/* 换题整块重建。 */}
              <Show when={current().id} keyed>
                {(_id) => <Question view={current()} error={error()} errorId={errorId} />}
              </Show>
            </Region>
            <div data-part="footer">
              <FooterGroup part="footer-start" names={current().back ? ["back"] : []} render={action}>
                <Show when={error()}>
                  <span data-part="error" role="alert" id={errorId}>
                    {error()}
                  </span>
                </Show>
              </FooterGroup>
              <FooterGroup
                part="footer-end"
                names={[...(current().skip ? ["skip"] : []), ...(current().submit ? ["submit"] : [])]}
                render={action}
              />
            </div>
          </>
        )}
      </Show>
    </div>
  );
}
