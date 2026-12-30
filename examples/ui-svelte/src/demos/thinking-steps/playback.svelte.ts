/** 按时间点推进的回放:`step` 是已经过去的时间点个数。在组件初始化时调用。 */
export function createPlayback(times: readonly number[]) {
  let step = $state(0);
  let playing = $state(true);
  let run = $state(0);
  let clock = { elapsed: 0 };

  $effect(() => {
    void run;
    const current = clock;
    const at = step;
    const next = times[at];
    if (!playing || next === undefined) return;
    const from = performance.now() - current.elapsed;
    const timer = setTimeout(() => (step = at + 1), next - current.elapsed);
    return () => {
      clearTimeout(timer);
      current.elapsed = performance.now() - from;
    };
  });

  return {
    get step() {
      return step;
    },
    get playing() {
      return playing;
    },
    /** 重置一次加一,用作整段内容的 `{#key}`。 */
    get run() {
      return run;
    },
    get done() {
      return step >= times.length;
    },
    toggle() {
      playing = !playing;
    },
    reset() {
      clock = { elapsed: 0 };
      step = 0;
      playing = true;
      run++;
    },
  };
}
