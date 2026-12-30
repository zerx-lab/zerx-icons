import { DatePicker } from "zerx-ui-nsh";

export default function SingleTime() {
  return <DatePicker ariaLabel="Reminder" step={30} defaultTime={null} />;
}
