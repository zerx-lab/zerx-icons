<script lang="ts">
  import {
    ASK_BACK_LABEL,
    ASK_EMPTY_TEXT,
    askAttrs,
    askBehavior,
    askView,
    type AskUserAnswers,
  } from "@zerx-ui/core/ask-user-questions";
  import { arrowLeft, arrowRight } from "@zerx-ui/core/glyphs";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/ask-user-questions.css";
  import { behavior, controllable } from "./adapter.svelte";
  import type { AskUserQuestionsProps } from "./ask-user-questions";
  import AskUserFooterGroup from "./AskUserFooterGroup.svelte";
  import AskUserQuestionView from "./AskUserQuestionView.svelte";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { useMacPlatform } from "./shortcut.svelte";

  const NO_ANSWERS: AskUserAnswers = {};

  let {
    questions,
    currentIndex = $bindable(),
    defaultCurrentIndex = 0,
    onCurrentIndexChange,
    answers = $bindable(),
    defaultAnswers = NO_ANSWERS,
    onAnswersChange,
    onComplete,
    onSkip,
    skipLabel = "Skip",
    size,
    class: className,
    ref = $bindable(),
    ...rest
  }: AskUserQuestionsProps = $props();

  const uid = $props.id();
  const errorId = `zx-${uid}-error`;
  const mac = useMacPlatform();
  const index = controllable(
    () => currentIndex,
    (next) => (currentIndex = next),
    () => defaultCurrentIndex,
    (next) => onCurrentIndexChange?.(next),
  );
  const values = controllable(
    () => answers,
    (next) => (answers = next),
    () => defaultAnswers,
    (next) => onAnswersChange?.(next),
  );
  let error = $state<string | null>(null);

  const view = $derived(askView(questions, index.current, values.current));
  const attrs = $derived(askAttrs({ size }));

  const asking = behavior(askBehavior, () => {
    // 题目内容变了 DOM 也变,这时同样要 update。
    void view;
    return {
      questions,
      currentIndex: index.current,
      answers: values.current,
      onCurrentIndexChange: (next) => (index.current = next),
      onAnswersChange: (next) => (values.current = next),
      onErrorChange: (next) => (error = next),
      onComplete,
      onSkip,
    };
  });
  const region = behavior(layout.regionBehavior, () => ({ open: true, tier: "slow" as const }));
</script>

{#snippet back()}<Icon glyph={arrowLeft} />{/snippet}

{#snippet forward()}<Icon glyph={arrowRight} />{/snippet}

{#snippet action(name: string)}
  {#if name === "back"}
    <Button variant="ghost" size="compact" data-action="back" leadingIcon={back}>{ASK_BACK_LABEL}</Button>
  {:else if name === "skip"}
    <Button variant="ghost" size="compact" data-action="skip" trailingIcon={forward}>{skipLabel}</Button>
  {:else}
    <Button size="compact" data-action="submit" disabled={!view?.canSubmit}>
      {view?.submitLabel}<span data-part="key" aria-hidden="true">{mac.current ? "⌘↵" : "⌃↵"}</span>
    </Button>
  {/if}
{/snippet}

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach asking}>
  {#if view}
    <div data-part="counter">{view.counter}</div>
    <div data-part="region" {@attach region}>
      <div data-part="region-content">
        {#key view.id}
          <AskUserQuestionView {view} {error} {errorId} />
        {/key}
      </div>
    </div>
    <div data-part="footer">
      <AskUserFooterGroup part="footer-start" names={view.back ? ["back"] : []} render={action}>
        {#if error}<span data-part="error" role="alert" id={errorId}>{error}</span>{/if}
      </AskUserFooterGroup>
      <AskUserFooterGroup
        part="footer-end"
        names={[...(view.skip ? ["skip"] : []), ...(view.submit ? ["submit"] : [])]}
        render={action}
      />
    </div>
  {:else}
    <p data-part="empty">{ASK_EMPTY_TEXT}</p>
  {/if}
</div>
