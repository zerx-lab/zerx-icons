import {
  AccordionContent,
  AccordionGroup,
  AccordionItem,
  AccordionTrigger,
  type AccordionHighlight,
  type AccordionType,
} from "@zerx-ui/react";

interface Props {
  type?: AccordionType;
  collapsible?: boolean;
  highlight?: AccordionHighlight;
}

export default function Playground({ type = "single", collapsible = true, highlight = "item" }: Props) {
  return (
    // 换展开方式时重建,让初始展开项重新生效。
    <AccordionGroup
      key={type}
      type={type}
      collapsible={collapsible}
      highlight={highlight}
      defaultValue={type === "single" ? "overview" : ["overview"]}
    >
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
  );
}
