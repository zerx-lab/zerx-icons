import { AccordionContent, AccordionGroup, AccordionItem, AccordionTrigger } from "@zerx-ui/solid";
import { For } from "solid-js";

const questions = [
  ["plan", "Can I change plans later?", "Yes. Upgrades apply right away and downgrades take effect at the next billing date."],
  ["trial", "Is there a free trial?", "Every paid plan starts with 14 days free. No card is required."],
  ["seats", "How are seats counted?", "A seat is anyone who can edit. Viewers and guests are free."],
  ["cancel", "How do I cancel?", "Cancel from billing settings at any time. Your data stays readable for 30 days."],
] as const;

export default function SingleExpand() {
  return (
    <AccordionGroup defaultValue="plan">
      <For each={questions}>
        {([value, title, answer]) => (
          <AccordionItem value={value}>
            <AccordionTrigger>{title}</AccordionTrigger>
            <AccordionContent>{answer}</AccordionContent>
          </AccordionItem>
        )}
      </For>
    </AccordionGroup>
  );
}
