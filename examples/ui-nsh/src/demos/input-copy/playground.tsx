import { View } from "nsh";
import { InputCopy } from "zerx-ui-nsh";

interface Props {
  value?: string;
  label?: string;
  variant?: "icon" | "button";
  align?: "right" | "left";
  size?: "default" | "compact";
  disabled?: boolean;
}

export default function Playground(props: Props) {
  return (
    <View class="w-72 max-w-full">
      {/* variant 只在创建时读,换了要重建 */}
      <Each of={[props.variant ?? "icon"]}>
        {(variant) => (
          <InputCopy
            value={props.value ?? "npm install @zerx-ui/react"}
            label={props.label ?? "Install command"}
            variant={variant()}
            align={props.align ?? "right"}
            size={props.size ?? "default"}
            disabled={props.disabled ?? false}
          />
        )}
      </Each>
    </View>
  );
}
