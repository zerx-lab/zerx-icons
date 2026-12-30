import { Textarea } from "@zerx-ui/solid";

export default function Disabled() {
  return (
    <div style={{ width: "384px", "max-width": "100%" }}>
      <Textarea placeholder="Comments are closed." ariaLabel="Comment" disabled />
    </div>
  );
}
