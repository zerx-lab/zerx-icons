import {
  AccordionContent,
  AccordionGroup,
  AccordionItem,
  AccordionTrigger,
  type AccordionHighlight,
  type AccordionType,
} from "zerx-ui-nsh";

interface Props {
  type?: AccordionType;
  collapsible?: boolean;
  highlight?: AccordionHighlight;
}

export default function Playground(props: Props) {
  return (
    <AccordionGroup
      type={props.type ?? "single"}
      collapsible={props.collapsible ?? true}
      highlight={props.highlight ?? "item"}
      defaultValue={props.type === "multiple" ? ["overview"] : "overview"}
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
