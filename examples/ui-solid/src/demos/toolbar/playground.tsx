import {
  Toolbar,
  ToolbarButton,
  ToolbarGroup,
  ToolbarSeparator,
  ToolbarToggle,
  type ToolbarOrientation,
  type ToolbarVariant,
} from "@zerx-ui/solid";

interface Props {
  orientation?: ToolbarOrientation;
  variant?: ToolbarVariant;
  loop?: boolean;
}

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
      <path d={props.d} />
    </svg>
  );
}

export default function Playground(props: Props) {
  return (
    <Toolbar
      label="Text formatting"
      orientation={props.orientation ?? "horizontal"}
      variant={props.variant ?? "outline"}
      loop={props.loop ?? true}
    >
      <ToolbarButton label="Undo" shortcut="mod+z">
        <Icon d="M8 5L4 9l4 4M4 9h10.5a5.5 5.5 0 0 1 0 11H11" />
      </ToolbarButton>
      <ToolbarSeparator />
      <ToolbarToggle label="Bold" shortcut="mod+b">
        <Icon d="M7 5h6a3.5 3.5 0 0 1 0 7H7zM7 12h7a3.5 3.5 0 0 1 0 7H7z" />
      </ToolbarToggle>
      <ToolbarToggle label="Italic" shortcut="mod+i">
        <Icon d="M11 5h6M7 19h6M14 5l-4 14" />
      </ToolbarToggle>
      <ToolbarSeparator />
      <ToolbarGroup type="single" defaultValue="left" label="Alignment">
        <ToolbarToggle value="left" label="Align left">
          <Icon d="M4 6h16M4 12h10M4 18h13" />
        </ToolbarToggle>
        <ToolbarToggle value="right" label="Align right">
          <Icon d="M4 6h16M10 12h10M7 18h13" />
        </ToolbarToggle>
      </ToolbarGroup>
    </Toolbar>
  );
}
