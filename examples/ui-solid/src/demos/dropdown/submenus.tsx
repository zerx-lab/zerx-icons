import {
  Button,
  DropdownContent,
  DropdownMenu,
  DropdownSeparator,
  DropdownSub,
  DropdownSubContent,
  DropdownSubTrigger,
  DropdownTrigger,
  MenuItem,
} from "@zerx-ui/solid";

export default function Submenus() {
  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "308px" }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">File</Button>
        </DropdownTrigger>
        <DropdownContent>
          <MenuItem value="new" label="New file" />
          <DropdownSub>
            <DropdownSubTrigger value="share" label="Share" />
            <DropdownSubContent>
              <MenuItem value="link" label="Copy link" />
              <MenuItem value="email" label="Email" />
              <MenuItem value="message" label="Message" />
            </DropdownSubContent>
          </DropdownSub>
          <DropdownSub>
            <DropdownSubTrigger value="export" label="Export as" />
            <DropdownSubContent>
              <MenuItem value="pdf" label="PDF" />
              <MenuItem value="markdown" label="Markdown" />
              <MenuItem value="html" label="HTML" />
            </DropdownSubContent>
          </DropdownSub>
          <DropdownSeparator />
          <MenuItem value="close" label="Close" />
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
