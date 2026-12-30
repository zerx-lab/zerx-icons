import { View } from "nsh";
import {
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  Icon,
  MenuItem,
  Toolbar,
  ToolbarButton,
  ToolbarSeparator,
} from "zerx-ui-nsh";

export default function TextAndMenus() {
  return (
    <View class="flex-1 items-center">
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
    </View>
  );
}
