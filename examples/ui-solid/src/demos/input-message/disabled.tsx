import { InputMessage } from "@zerx-ui/solid";

export default function Disabled() {
  return (
    <div style={{ width: "100%", "max-width": "520px" }}>
      <InputMessage disabled defaultValue="This conversation has been archived." />
    </div>
  );
}
