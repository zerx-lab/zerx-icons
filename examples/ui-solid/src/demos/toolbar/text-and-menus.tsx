import {
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  MenuItem,
  Toolbar,
  ToolbarButton,
  ToolbarSeparator,
} from "@zerx-ui/solid";

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
      <path d={props.d} />
    </svg>
  );
}

export default function TextAndMenus() {
  return (
    <Toolbar label="Document actions">
      <ToolbarButton shortcut="mod+z">Undo</ToolbarButton>
      <ToolbarSeparator />
      <ToolbarButton leadingIcon={<Icon d="M5 5h14v10H10l-5 4z" />}>Comment</ToolbarButton>
      <DropdownMenu>
        <DropdownTrigger>
          <ToolbarButton trailingIcon={<Icon d="M6 9l6 6 6-6" />}>Export</ToolbarButton>
        </DropdownTrigger>
        <DropdownContent width={200}>
          <MenuItem value="pdf" label="PDF document" />
          <MenuItem value="markdown" label="Markdown" />
          <MenuItem value="html" label="Web page" />
        </DropdownContent>
      </DropdownMenu>
    </Toolbar>
  );
}
