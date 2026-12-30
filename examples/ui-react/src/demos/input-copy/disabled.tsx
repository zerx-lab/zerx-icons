import { InputCopy } from "@zerx-ui/react";

export default function Disabled() {
  return (
    <div style={{ width: 288, maxWidth: "100%" }}>
      <InputCopy label="Invite code" value="ABCD-1234-EFGH" disabled />
    </div>
  );
}
