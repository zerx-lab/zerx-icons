import { InputField, InputGroup } from "@zerx-ui/solid";

function MailIcon() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3.5 7.5L12 13l8.5-5.5" />
    </svg>
  );
}

export default function MultipleFields() {
  return (
    <InputGroup>
      <InputField label="Name" placeholder="Your name" autoComplete="name" />
      <InputField label="Email" type="email" placeholder="you@example.com" autoComplete="email" icon={<MailIcon />} />
    </InputGroup>
  );
}
