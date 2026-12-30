import { todayDate, utcTodayDate } from "@zerx-ui/core/date";

/** 今天的日期:服务端与水合时按 UTC,挂载后换成本地日期。在组件初始化时调用。 */
export function createToday(): { readonly current: string } {
  let mounted = $state(false);
  $effect(() => {
    mounted = true;
  });
  return {
    get current() {
      return mounted ? todayDate() : utcTodayDate();
    },
  };
}
