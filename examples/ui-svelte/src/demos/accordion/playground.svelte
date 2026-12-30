<script lang="ts">
  import {
    AccordionContent,
    AccordionGroup,
    AccordionItem,
    AccordionTrigger,
    type AccordionHighlight,
    type AccordionType,
  } from "@zerx-ui/svelte";

  let {
    type = "single",
    collapsible = true,
    highlight = "item",
  }: {
    type?: AccordionType;
    collapsible?: boolean;
    highlight?: AccordionHighlight;
  } = $props();
</script>

<!-- 换展开方式时重建,让初始展开项重新生效。 -->
{#key type}
  <AccordionGroup {type} {collapsible} {highlight} defaultValue={type === "single" ? "overview" : ["overview"]}>
    <AccordionItem value="overview">
      <AccordionTrigger>Overview</AccordionTrigger>
      <AccordionContent>What the project does and who it is for.</AccordionContent>
    </AccordionItem>
    <AccordionItem value="members">
      <AccordionTrigger>Members</AccordionTrigger>
      <AccordionContent>Invite people and set what each of them can change.</AccordionContent>
    </AccordionItem>
    <AccordionItem value="archive" disabled>
      <AccordionTrigger>Archive</AccordionTrigger>
      <AccordionContent>Archived projects are read only.</AccordionContent>
    </AccordionItem>
  </AccordionGroup>
{/key}
