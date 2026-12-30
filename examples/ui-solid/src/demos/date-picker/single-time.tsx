import { DatePicker } from "@zerx-ui/solid";

export default function SingleTime() {
  return <DatePicker ariaLabel="Reminder" step={30} defaultTime={null} />;
}
