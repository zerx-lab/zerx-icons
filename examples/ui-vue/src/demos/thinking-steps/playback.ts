/** 按时间点推进的回放:`step` 是已经过去的时间点个数。 */
import { computed, onMounted, onWatcherCleanup, shallowRef, watch } from "vue";

export function usePlayback(times: readonly number[]) {
  const step = shallowRef(0);
  const playing = shallowRef(true);
  const run = shallowRef(0);
  const mounted = shallowRef(false);
  let clock = { elapsed: 0 };

  onMounted(() => (mounted.value = true));
  watch([mounted, step, playing, run], () => {
    const current = clock;
    const next = times[step.value];
    if (!playing.value || next === undefined) return;
    const from = performance.now() - current.elapsed;
    const timer = setTimeout(() => step.value++, next - current.elapsed);
    onWatcherCleanup(() => {
      clearTimeout(timer);
      current.elapsed = performance.now() - from;
    });
  });

  return {
    step,
    playing,
    /** 重置一次加一,用作整段内容的 `key`。 */
    run,
    done: computed(() => step.value >= times.length),
    toggle: () => {
      playing.value = !playing.value;
    },
    reset: () => {
      clock = { elapsed: 0 };
      step.value = 0;
      playing.value = true;
      run.value++;
    },
  };
}
