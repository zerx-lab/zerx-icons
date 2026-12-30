import { signal, Text, View } from "nsh";
import {
  Button,
  Checkbox,
  Field,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
  Input,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  Textarea,
} from "zerx-ui-nsh";

const stages = ["Pre-seed", "Seed", "Series A", "Series B", "Series C+", "Public"];

interface Errors {
  company?: string;
  email?: string;
  agreed?: string;
}

export default function Form() {
  const company = signal("");
  const email = signal("");
  const agreed = signal(false);
  const errors = signal<Errors>({});
  const sent = signal(false);

  function submit() {
    const next: Errors = {};
    if (!company().trim()) next.company = "Company is required";
    if (!email().trim()) next.email = "Work email is required";
    else if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email())) next.email = "Enter a valid email address";
    if (!agreed()) next.agreed = "Required to join the event";
    errors.set(next);
    sent.set(Object.keys(next).length === 0);
  }

  return (
    <View class="w-96 max-w-full">
      <FieldSet>
        <FieldLegend>Request to join</FieldLegend>
        <FieldDescription>We read every request before the event.</FieldDescription>
        <FieldGroup>
          <Field invalid={Boolean(errors().company)}>
            <FieldLabel htmlFor="field-form-company">Company *</FieldLabel>
            <Input
              id="field-form-company"
              value={company()}
              onValueChange={(event) => company.set(event.value)}
              onSubmit={submit}
              invalid={Boolean(errors().company)}
            />
            <FieldError>{errors().company ?? ""}</FieldError>
          </Field>
          <Field invalid={Boolean(errors().email)}>
            <FieldLabel htmlFor="field-form-email">Work email address *</FieldLabel>
            <Input
              id="field-form-email"
              type="email"
              placeholder="you@company.com"
              value={email()}
              onValueChange={(event) => email.set(event.value)}
              onSubmit={submit}
              invalid={Boolean(errors().email)}
            />
            <FieldError>{errors().email ?? ""}</FieldError>
          </Field>
          <Field>
            <FieldLabel htmlFor="field-form-stage">What stage is your company at?</FieldLabel>
            <Select>
              <SelectTrigger id="field-form-stage" placeholder="Select an option" />
              <SelectContent>
                {stages.map((stage) => (
                  <SelectItem value={stage} label={stage} />
                ))}
              </SelectContent>
            </Select>
          </Field>
          <Field orientation="horizontal" invalid={Boolean(errors().agreed)}>
            <Checkbox
              id="field-form-agreed"
              checked={agreed()}
              onCheckedChange={(event) => agreed.set(event.checked)}
              invalid={Boolean(errors().agreed)}
            />
            <FieldContent>
              <FieldLabel htmlFor="field-form-agreed">I agree to the code of conduct *</FieldLabel>
              <FieldError>{errors().agreed ?? ""}</FieldError>
            </FieldContent>
          </Field>
          <Field>
            <FieldLabel htmlFor="field-form-more">Is there anything else you’d like us to know?</FieldLabel>
            <Textarea id="field-form-more" />
          </Field>
        </FieldGroup>
      </FieldSet>
      <View class="mt-6">
        <Button onClick={submit}>Request to Join</Button>
      </View>
      <If when={sent()}>
        <Text class="mt-2 text-center text-xs text-muted-foreground" accessibilityLiveRegion="polite">
          Request sent.
        </Text>
      </If>
    </View>
  );
}
