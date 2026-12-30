/** `Accordion` 与 `AccordionGroup` 共用的状态、上下文与行为;两者只差 `group`。 */
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/accordion.css";
import {
  accordionBehavior,
  accordionEmit,
  accordionToggle,
  accordionValues,
  type AccordionHighlight,
  type AccordionType,
} from "@zerx-ui/core/accordion";
import { provide } from "vue";
import { accordionKey } from "./accordion.props.ts";
import { useBehavior, useControllable, type BehaviorBinding } from "./adapter.ts";

interface RootProps {
  type: AccordionType;
  collapsible: boolean;
  value?: string | readonly string[] | undefined;
  defaultValue?: string | readonly string[] | undefined;
  highlight?: AccordionHighlight | undefined;
}

export function useAccordionRoot(
  props: RootProps,
  onChange: (value: string | string[]) => void,
  group: boolean,
): BehaviorBinding<unknown>["ref"] {
  const open = useControllable<readonly string[]>(
    () => (props.value === undefined ? undefined : accordionValues(props.value)),
    accordionValues(props.defaultValue),
    (next) => onChange(accordionEmit(next, props.type)),
  );
  provide(accordionKey, {
    open: () => open.value,
    toggle: (value) => {
      const next = accordionToggle(open.value, value, { type: props.type, collapsible: props.collapsible });
      if (next) open.value = next;
    },
    highlight: () => (group ? (props.highlight ?? "item") : undefined),
  });
  return useBehavior(accordionBehavior, () => ({ group })).ref;
}
