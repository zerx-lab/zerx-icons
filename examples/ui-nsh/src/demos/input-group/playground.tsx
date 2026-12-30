import { Icon, InputField, InputGroup } from "zerx-ui-nsh";

const mail = "M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3.5 7.5L12 13l8.5-5.5";

interface Props {
  size?: "default" | "compact";
  label?: string;
  placeholder?: string;
  error?: string;
  labelHidden?: boolean;
  disabled?: boolean;
}

export default function Playground(props: Props) {
  return (
    <InputGroup size={props.size ?? "default"}>
      <InputField
        label={props.label ?? "Email"}
        labelHidden={props.labelHidden ?? false}
        placeholder={props.placeholder ?? "you@example.com"}
        error={props.error ?? ""}
        disabled={props.disabled ?? false}
        icon={<Icon d={mail} />}
      />
    </InputGroup>
  );
}
