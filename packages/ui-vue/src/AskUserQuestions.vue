<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/ask-user-questions.css";
import {
  ASK_BACK_LABEL,
  ASK_EMPTY_TEXT,
  askAttrs,
  askBehavior,
  askFieldAttrs,
  askFreeAttrs,
  askOtherAttrs,
  askRowAttrs,
  askRowsAttrs,
  askView,
  type AskUserAnswers,
} from "@zerx-ui/core/ask-user-questions";
import { arrowLeft, arrowRight } from "@zerx-ui/core/glyphs";
import * as layout from "@zerx-ui/core/primitives/layout";
import { computed, shallowRef, useId } from "vue";
import { useBehavior, useControllable, useRenderedBehavior } from "./adapter.ts";
import AskFooterGroup from "./AskFooterGroup.vue";
import { askUserQuestionsProps } from "./ask-user-questions.props.ts";
import Button from "./Button.vue";
import Icon from "./Icon.vue";
import { useMac } from "./kbd.props.ts";

const props = defineProps(askUserQuestionsProps);
const emit = defineEmits<{
  "update:currentIndex": [index: number];
  currentIndexChange: [index: number];
  "update:answers": [answers: AskUserAnswers];
  answersChange: [answers: AskUserAnswers];
  complete: [answers: AskUserAnswers];
  skip: [questionId: string, index: number];
}>();

const index = useControllable(
  () => props.currentIndex,
  props.defaultCurrentIndex,
  (next) => {
    emit("update:currentIndex", next);
    emit("currentIndexChange", next);
  },
);
const values = useControllable(
  () => props.answers,
  props.defaultAnswers ?? {},
  (next) => {
    emit("update:answers", next);
    emit("answersChange", next);
  },
);
const error = shallowRef<string | null>(null);
const errorId = useId();
const titleId = useId();
const mac = useMac();
const view = computed(() => askView(props.questions, index.value, values.value));

const card = useRenderedBehavior(askBehavior, () => ({
  questions: props.questions,
  currentIndex: index.value,
  answers: values.value,
  onCurrentIndexChange: (next: number) => (index.value = next),
  onAnswersChange: (next: AskUserAnswers) => (values.value = next),
  onErrorChange: (next: string | null) => (error.value = next),
  onComplete: (answers: AskUserAnswers) => emit("complete", answers),
  onSkip: (questionId: string, at: number) => emit("skip", questionId, at),
}));
const region = useBehavior(layout.regionBehavior, () => ({ open: true, tier: "slow" as const }));
</script>

<template>
  <div v-bind="askAttrs({ size: props.size })" :ref="card.ref">
    <template v-if="view">
      <div data-part="counter">{{ view.counter }}</div>
      <div data-part="region" :ref="region.ref">
        <div data-part="region-content">
          <div :key="view.id" data-part="question">
            <h3 data-part="title" :id="`${titleId}-${view.index}`">{{ view.question.title }}</h3>
            <div v-if="view.mode === 'text'" v-bind="askFreeAttrs(view)">
              <textarea v-bind="askFieldAttrs(view, error ? errorId : null)"></textarea>
            </div>
            <div v-else v-bind="askRowsAttrs(view, `${titleId}-${view.index}`)">
              <div data-part="highlight" aria-hidden="true"></div>
              <div data-part="merge-layer" aria-hidden="true"></div>
              <div v-for="(option, at) in view.options" :key="option.id ?? at" v-bind="askRowAttrs(view, at)">
                <span v-if="view.question.chipPosition === 'left'" data-part="slot">
                  <span data-part="chip" aria-hidden="true">{{ at + 1 }}</span>
                </span>
                <span data-part="text">
                  <span data-part="label">
                    <span aria-hidden="true">{{ option.title }}</span>
                    <span>{{ option.title }}</span>
                  </span>
                  <template v-if="option.description">{{ " " }}<span data-part="description">{{ option.description }}</span></template>
                </span>
                <span v-if="view.question.chipPosition === 'left' && view.mode === 'single'" data-part="end">
                  <span data-part="arrow" aria-hidden="true"><Icon :glyph="arrowRight" /></span>
                </span>
                <span v-if="view.question.chipPosition !== 'left'" data-part="slot">
                  <span data-part="chip" aria-hidden="true">{{ at + 1 }}</span>
                  <span v-if="view.mode === 'single'" data-part="arrow" aria-hidden="true"><Icon :glyph="arrowRight" /></span>
                </span>
              </div>
              <div v-if="view.question.allowOther" v-bind="askOtherAttrs(view)">
                <span v-if="view.question.chipPosition === 'left'" data-part="slot">
                  <span data-part="chip" aria-hidden="true">{{ view.options.length + 1 }}</span>
                </span>
                <span data-part="text">
                  <textarea v-bind="askFieldAttrs(view)"></textarea>
                </span>
                <span v-if="view.question.chipPosition === 'left' && view.mode === 'single'" data-part="end">
                  <button type="button" data-part="arrow" data-submit="" tabindex="-1" aria-label="Submit answer">
                    <Icon :glyph="arrowRight" />
                  </button>
                </span>
                <span v-if="view.question.chipPosition !== 'left'" data-part="slot">
                  <span data-part="chip" aria-hidden="true">{{ view.options.length + 1 }}</span>
                  <button v-if="view.mode === 'single'" type="button" data-part="arrow" data-submit="" tabindex="-1" aria-label="Submit answer">
                    <Icon :glyph="arrowRight" />
                  </button>
                </span>
              </div>
              <div data-part="focus-ring" aria-hidden="true"></div>
            </div>
          </div>
        </div>
      </div>
      <div data-part="footer">
        <AskFooterGroup part="footer-start" :names="view.back ? ['back'] : []">
          <template #back>
            <Button variant="ghost" size="compact" data-action="back"><template #leadingIcon><Icon :glyph="arrowLeft" /></template>{{ ASK_BACK_LABEL }}</Button>
          </template>
          <template #end>
            <span v-if="error" data-part="error" role="alert" :id="errorId">{{ error }}</span>
          </template>
        </AskFooterGroup>
        <AskFooterGroup part="footer-end" :names="[...(view.skip ? ['skip'] : []), ...(view.submit ? ['submit'] : [])]">
          <template #skip>
            <Button variant="ghost" size="compact" data-action="skip"><template #trailingIcon><Icon :glyph="arrowRight" /></template>{{ props.skipLabel }}</Button>
          </template>
          <template #submit>
            <Button size="compact" data-action="submit" :disabled="!view.canSubmit">{{ view.submitLabel }}<span data-part="key" aria-hidden="true">{{ mac ? "⌘↵" : "⌃↵" }}</span></Button>
          </template>
        </AskFooterGroup>
      </div>
    </template>
    <p v-else data-part="empty">{{ ASK_EMPTY_TEXT }}</p>
  </div>
</template>
