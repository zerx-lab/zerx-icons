import { View } from "nsh";
import { Input } from "zerx-ui-nsh";

interface Props {
  type?: "text" | "email" | "password" | "number" | "file";
  size?: "default" | "compact";
  placeholder?: string;
  invalid?: boolean;
  disabled?: boolean;
  readOnly?: boolean;
}

export default function Playground(props: Props) {
  return (
    <View class="w-80 max-w-full">
      {/* type 只在创建时读,换了要重建 */}
      <Each of={[props.type ?? "text"]}>
        {(type) => (
          <Input
            type={type()}
            size={props.size ?? "default"}
            placeholder={props.placeholder ?? "Type something"}
            invalid={props.invalid ?? false}
            disabled={props.disabled ?? false}
            readOnly={props.readOnly ?? false}
            ariaLabel="Playground"
          />
        )}
      </Each>
    </View>
  );
}
