import { Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator, ToolbarToggle } from "@zerx-ui/solid";

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
      <path d={props.d} />
    </svg>
  );
}

export default function Vertical() {
  return (
    <Toolbar label="Drawing tools" orientation="vertical">
      <ToolbarGroup type="single" defaultValue="select" label="Tool">
        <ToolbarToggle value="select" label="Select" shortcut="v">
          <Icon d="M5 4l6 16 2.5-6.5L20 11z" />
        </ToolbarToggle>
        <ToolbarToggle value="draw" label="Draw" shortcut="p">
          <Icon d="M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3" />
        </ToolbarToggle>
        <ToolbarToggle value="shape" label="Shape" shortcut="r">
          <Icon d="M7 5h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z" />
        </ToolbarToggle>
        <ToolbarToggle value="text" label="Text" shortcut="t">
          <Icon d="M5 7V5h14v2M12 5v14M9 19h6" />
        </ToolbarToggle>
      </ToolbarGroup>
      <ToolbarSeparator />
      <ToolbarButton label="Pick color" shortcut="i">
        <Icon d="M12.5 6.5l5 5M14.5 8.5l3-3a2.12 2.12 0 0 1 3 3l-3 3M13.5 7.5L5 16v3h3l8.5-8.5" />
      </ToolbarButton>
    </Toolbar>
  );
}
