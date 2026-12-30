import { InputMessage } from "@zerx-ui/react";

export default function Disabled() {
  return (
    <div style={{ width: "100%", maxWidth: 520 }}>
      <InputMessage disabled defaultValue="This conversation has been archived." />
    </div>
  );
}
