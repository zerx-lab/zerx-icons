import { CheckboxGroup, CheckboxItem } from "@zerx-ui/solid";

interface Props {
  size?: "default" | "compact";
}

export default function Playground(props: Props) {
  return (
    <CheckboxGroup
      ariaLabel="Notification channels"
      defaultValue={["email"]}
      size={props.size === "compact" ? "compact" : undefined}
    >
      <CheckboxItem value="email" label="Email" />
      <CheckboxItem value="push" label="Push" />
      <CheckboxItem value="sms" label="SMS" />
      <CheckboxItem value="in-app" label="In-app" />
    </CheckboxGroup>
  );
}
