/** `YYYY-MM-DD` 的本地日期,与 `@zerx-ui/core/date` 和 `date-picker` 里的同名函数同义。 */
export function addDays(date: string, days: number): string {
  const [year = 0, month = 1, day = 1] = date.split("-").map(Number);
  return format(new Date(year, month - 1, day + days));
}

export function todayDate(): string {
  return format(new Date());
}

/** 下一个周六到周日;今天是周六就从今天起。 */
export function weekendRange(today: string): { from: string; to: string } {
  const [year = 0, month = 1, day = 1] = today.split("-").map(Number);
  const from = addDays(today, (6 - new Date(year, month - 1, day).getDay() + 7) % 7);
  return { from, to: addDays(from, 1) };
}

function format(date: Date): string {
  const two = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
}
