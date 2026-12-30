import { InputCopy } from "@zerx-ui/solid";

export default function Disabled() {
  return (
    <div style={{ width: "288px", "max-width": "100%" }}>
      <InputCopy label="Invite code" value="ABCD-1234-EFGH" disabled />
    </div>
  );
}
