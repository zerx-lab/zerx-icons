import { View } from "nsh";
import { Textarea } from "zerx-ui-nsh";

interface Props {
  size?: "default" | "compact";
  placeholder?: string;
  invalid?: boolean;
  disabled?: boolean;
  readOnly?: boolean;
}

export default function Playground(props: Props) {
  return (
    <View class="w-96 max-w-full">
      <Textarea
        size={props.size ?? "default"}
        placeholder={props.placeholder ?? "Type your message here."}
        invalid={props.invalid ?? false}
        disabled={props.disabled ?? false}
        readOnly={props.readOnly ?? false}
        ariaLabel="Message"
      />
    </View>
  );
}
