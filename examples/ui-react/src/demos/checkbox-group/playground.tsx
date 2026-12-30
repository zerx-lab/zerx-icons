import { CheckboxGroup, CheckboxItem } from "@zerx-ui/react";

interface Props {
  size?: "default" | "compact";
}

export default function Playground({ size = "default" }: Props) {
  return (
    <CheckboxGroup
      ariaLabel="Notification channels"
      defaultValue={["email"]}
      size={size === "default" ? undefined : size}
    >
      <CheckboxItem value="email" label="Email" />
      <CheckboxItem value="push" label="Push" />
      <CheckboxItem value="sms" label="SMS" />
      <CheckboxItem value="in-app" label="In-app" />
    </CheckboxGroup>
  );
}
