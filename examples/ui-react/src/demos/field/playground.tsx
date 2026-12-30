import {
  Field,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  Input,
  type FieldOrientation,
} from "@zerx-ui/react";
import { useId } from "react";

interface Props {
  orientation?: FieldOrientation;
  invalid?: boolean;
}

export default function Playground({ orientation = "vertical", invalid = false }: Props) {
  const id = useId();
  const help = <FieldDescription>Choose a unique username for your account.</FieldDescription>;
  const error = invalid && <FieldError>That username is taken</FieldError>;
  return (
    <div style={{ width: 448, maxWidth: "100%" }}>
      <FieldGroup>
        <Field orientation={orientation} invalid={invalid}>
          {orientation === "vertical" ? (
            <>
              <FieldLabel htmlFor={id}>Username</FieldLabel>
              <Input id={id} placeholder="ada" invalid={invalid} />
              {help}
              {error}
            </>
          ) : (
            <>
              <FieldContent>
                <FieldLabel htmlFor={id}>Username</FieldLabel>
                {help}
                {error}
              </FieldContent>
              <Input id={id} placeholder="ada" invalid={invalid} style={{ width: 176 }} />
            </>
          )}
        </Field>
      </FieldGroup>
    </div>
  );
}
