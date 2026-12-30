import { Toolbar, ToolbarButton, ToolbarSeparator, ToolbarToggle } from "@zerx-ui/solid";

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
      <path d={props.d} />
    </svg>
  );
}

export default function Ghost() {
  return (
    <Toolbar label="Message formatting" variant="ghost">
      <ToolbarToggle label="Bold" shortcut="mod+b">
        <Icon d="M7 5h6a3.5 3.5 0 0 1 0 7H7zM7 12h7a3.5 3.5 0 0 1 0 7H7z" />
      </ToolbarToggle>
      <ToolbarToggle label="Italic" shortcut="mod+i">
        <Icon d="M11 5h6M7 19h6M14 5l-4 14" />
      </ToolbarToggle>
      <ToolbarSeparator />
      <ToolbarButton label="Attach file">
        <Icon d="M19 11.5l-6.8 6.8a4.2 4.2 0 0 1-6-6L13 5.5a2.8 2.8 0 0 1 4 4l-6.8 6.8a1.4 1.4 0 0 1-2-2L14.5 8" />
      </ToolbarButton>
      <ToolbarButton label="Add emoji">
        <Icon d="M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM8.5 14a4.5 4.5 0 0 0 7 0M9 9.5h.01M15 9.5h.01" />
      </ToolbarButton>
    </Toolbar>
  );
}
