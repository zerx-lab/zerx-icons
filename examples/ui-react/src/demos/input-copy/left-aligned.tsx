import { InputCopy } from "@zerx-ui/react";

const command = "npm i ../zerx-ui/dist/ui-core.tgz ../zerx-ui/dist/ui-react.tgz";

export default function LeftAligned() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 16, width: 288, maxWidth: "100%" }}>
      <InputCopy align="left" value={command} />
      <InputCopy align="left" variant="button" value={command} />
    </div>
  );
}
