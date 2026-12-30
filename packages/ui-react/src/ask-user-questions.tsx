import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/ask-user-questions.css";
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
  type AskUserAnswers,
  type AskUserQuestion,
  type AskUserQuestionsSize,
  type AskView,
} from "@zerx-ui/core/ask-user-questions";
import { cx } from "@zerx-ui/core/attrs";
import { arrowLeft, arrowRight } from "@zerx-ui/core/glyphs";
import * as layout from "@zerx-ui/core/primitives/layout";
import { useId, useState, type HTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Button } from "./button.tsx";
import { Icon } from "./icon.tsx";
import { useShortcutMac } from "./kbd.tsx";
import { useExiting } from "./list.ts";

export type {
  AskUserAnswer,
  AskUserAnswers,
  AskUserOption,
  AskUserQuestion,
  AskUserQuestionsSize,
} from "@zerx-ui/core/ask-user-questions";

export interface AskUserQuestionsProps extends Omit<HTMLAttributes<HTMLDivElement>, "onSubmit"> {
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
  ref?: Ref<HTMLDivElement>;
}

const NO_ANSWERS: AskUserAnswers = {};

function Question({ view, error, errorId }: { view: AskView; error: string | null; errorId: string }): ReactNode {
  const titleId = useId();
  const { question, mode, options } = view;
  const left = question.chipPosition === "left";
  const single = mode === "single";
  const arrow = (
    <span data-part="arrow" aria-hidden="true">
      <Icon glyph={arrowRight} />
    </span>
  );
  const row = (index: number, content: ReactNode, control: ReactNode) => {
    const chip = (
      <span data-part="chip" aria-hidden="true">
        {index + 1}
      </span>
    );
    return left ? (
      <>
        <span data-part="slot">{chip}</span>
        {content}
        {single && <span data-part="end">{control}</span>}
      </>
    ) : (
      <>
        {content}
        <span data-part="slot">
          {chip}
          {single && control}
        </span>
      </>
    );
  };

  return (
    <div data-part="question">
      <h3 data-part="title" id={titleId}>
        {question.title}
      </h3>
      {mode === "text" ? (
        <div {...reactProps(askFreeAttrs(view))}>
          <textarea {...reactProps(askFieldAttrs(view, error ? errorId : null))} />
        </div>
      ) : (
        <div {...reactProps(askRowsAttrs(view, titleId))}>
          <div data-part="highlight" aria-hidden="true" />
          <div data-part="merge-layer" aria-hidden="true" />
          {options.map((option, index) => (
            <div key={option.id ?? index} {...reactProps(askRowAttrs(view, index))}>
              {row(
                index,
                <span data-part="text">
                  <span data-part="label">
                    <span aria-hidden="true">{option.title}</span>
                    <span>{option.title}</span>
                  </span>
                  {option.description && (
                    <>
                      {" "}
                      <span data-part="description">{option.description}</span>
                    </>
                  )}
                </span>,
                arrow,
              )}
            </div>
          ))}
          {question.allowOther && (
            <div {...reactProps(askOtherAttrs(view))}>
              {row(
                options.length,
                <span data-part="text">
                  <textarea {...reactProps(askFieldAttrs(view))} />
                </span>,
                <button type="button" data-part="arrow" data-submit="" tabIndex={-1} aria-label="Submit answer">
                  <Icon glyph={arrowRight} />
                </button>,
              )}
            </div>
          )}
          <div data-part="focus-ring" aria-hidden="true" />
        </div>
      )}
    </div>
  );
}

function Action({ exiting, name, onExited, children }: { exiting: boolean; name: string; onExited: (name: string) => void; children: ReactNode }): ReactNode {
  const [ref] = useBehavior(layout.itemBehavior, {
    ...askActionItem,
    exiting,
    onExitComplete: () => onExited(name),
  });
  return (
    <span data-part="action" data-exiting={exiting ? "" : undefined} ref={ref}>
      {children}
    </span>
  );
}

const actionKey = (name: string) => name;

function FooterGroup({ part, names, render, children }: {
  part: string;
  names: readonly string[];
  render: (name: string) => ReactNode;
  children?: ReactNode;
}): ReactNode {
  const [entries, remove] = useExiting(names, actionKey);
  const [ref] = useBehavior(layout.behavior, {});
  return (
    <div data-part={part} data-zx-layout="" ref={ref}>
      {entries.map((entry) => (
        <Action key={entry.key} name={entry.key} exiting={entry.exiting} onExited={remove}>
          {render(entry.key)}
        </Action>
      ))}
      {children}
    </div>
  );
}

function Region({ children }: { children: ReactNode }): ReactNode {
  const [ref] = useBehavior(layout.regionBehavior, { open: true, tier: "slow" });
  return (
    <div data-part="region" ref={ref}>
      <div data-part="region-content">{children}</div>
    </div>
  );
}

export function AskUserQuestions({
  questions,
  currentIndex,
  defaultCurrentIndex = 0,
  onCurrentIndexChange,
  answers,
  defaultAnswers = NO_ANSWERS,
  onAnswersChange,
  onComplete,
  onSkip,
  skipLabel = "Skip",
  size,
  className,
  ref,
  ...props
}: AskUserQuestionsProps): ReactNode {
  const [index, setIndex] = useControllable(currentIndex, defaultCurrentIndex, onCurrentIndexChange);
  const [values, setValues] = useControllable(answers, defaultAnswers, onAnswersChange);
  const [error, setError] = useState<string | null>(null);
  const errorId = useId();
  const mac = useShortcutMac();
  const [behaviorRef] = useBehavior(askBehavior, {
    questions,
    currentIndex: index,
    answers: values,
    onCurrentIndexChange: setIndex,
    onAnswersChange: setValues,
    onErrorChange: setError,
    onComplete,
    onSkip,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(askAttrs({ size }));
  const view = askView(questions, index, values);

  function action(name: string): ReactNode {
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
          {skipLabel}
        </Button>
      );
    }
    return (
      <Button size="compact" data-action="submit" disabled={!view?.canSubmit}>
        {view?.submitLabel}
        <span data-part="key" aria-hidden="true">
          {mac ? "⌘↵" : "⌃↵"}
        </span>
      </Button>
    );
  }

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      {view ? (
        <>
          <div data-part="counter">{view.counter}</div>
          <Region>
            <Question key={view.id} view={view} error={error} errorId={errorId} />
          </Region>
          <div data-part="footer">
            <FooterGroup part="footer-start" names={view.back ? ["back"] : []} render={action}>
              {error && (
                <span data-part="error" role="alert" id={errorId}>
                  {error}
                </span>
              )}
            </FooterGroup>
            <FooterGroup
              part="footer-end"
              names={[...(view.skip ? ["skip"] : []), ...(view.submit ? ["submit"] : [])]}
              render={action}
            />
          </div>
        </>
      ) : (
        <p data-part="empty">{ASK_EMPTY_TEXT}</p>
      )}
    </div>
  );
}
