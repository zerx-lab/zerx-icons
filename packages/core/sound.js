// 麦克风或播放中的音频 → 低、中、高三个频段的音量,给特效的 `sound`。只在本地分析,不录音也不上传。

/** 三个频段,单位赫兹。 */
const BANDS = [
  [30, 200],
  [200, 2000],
  [2000, 16000],
];
const SILENCE = [0, 0, 0];

/** `gain` 是响应强度,随时可改;`onend` 在麦克风被拔掉或收回权限时调用。 */
export function createSound({ gain = 1, onend } = {}) {
  let context;
  let analyser;
  let spectrum;
  let waveform;
  /** 一个媒体元素只能接一次音频图。 */
  const elements = new WeakMap();
  let source;
  let stream;
  /** 等待授权时又换了来源,先前的结果作废。 */
  let turn = 0;
  let smooth = [0, 0, 0];
  let last = 0;

  function open() {
    if (context) return;
    context = new AudioContext();
    analyser = new AnalyserNode(context, { fftSize: 2048, smoothingTimeConstant: 0.65 });
    spectrum = new Uint8Array(analyser.frequencyBinCount);
    waveform = new Float32Array(analyser.fftSize);
  }
  function stop() {
    turn++;
    source?.disconnect();
    for (const track of stream?.getTracks() ?? []) track.stop();
    source = stream = undefined;
  }
  function measure() {
    if (!source || context.state !== "running") return SILENCE;
    analyser.getFloatTimeDomainData(waveform);
    // 底噪不算声音。
    if (Math.sqrt(waveform.reduce((sum, value) => sum + value * value, 0) / waveform.length) < 0.004) return SILENCE;
    analyser.getByteFrequencyData(spectrum);
    const width = context.sampleRate / analyser.fftSize;
    return BANDS.map(([from, to]) => {
      const bins = spectrum.subarray(Math.round(from / width), Math.round(to / width) + 1);
      return Math.min((bins.reduce((sum, value) => sum + value, 0) / bins.length / 255) * 2, 1);
    });
  }

  const sound = {
    gain,
    /** 请求麦克风;须由点击触发。用户拒绝时抛出 `NotAllowedError`。 */
    async microphone() {
      stop();
      const mine = turn;
      open();
      const [opened] = await Promise.all([navigator.mediaDevices.getUserMedia({ audio: true }), context.resume()]);
      if (mine !== turn) {
        for (const track of opened.getTracks()) track.stop();
        return;
      }
      stream = opened;
      source = context.createMediaStreamSource(stream);
      source.connect(analyser);
      for (const track of stream.getAudioTracks()) {
        track.addEventListener("ended", () => {
          if (mine !== turn) return;
          stop();
          onend?.();
        });
      }
    },
    /** 跟随一个 `<audio>` 或 `<video>`,照常出声。 */
    media(element) {
      stop();
      open();
      if (!elements.has(element)) {
        elements.set(element, context.createMediaElementSource(element));
        // 没有点击时 resume 会一直等着;每次播放都再试,用户按下播放键就能恢复。
        element.addEventListener("play", () => context.resume());
      }
      source = elements.get(element);
      source.connect(analyser);
      source.connect(context.destination);
      if (!element.paused) context.resume();
    },
    stop,
    /** 释放音频设备,之后不能再用。 */
    async close() {
      stop();
      await context?.close();
    },
    /** 此刻的音量:来得快,去得慢。可以每帧调用,几个特效共用一个也行。 */
    read() {
      const now = performance.now();
      const elapsed = Math.min((now - last) / 1000, 0.1);
      // 同一帧里的多个特效得到相同的值。
      if (elapsed > 0.003) {
        last = now;
        smooth = measure().map((target, band) => smooth[band] + (target - smooth[band]) * (1 - Math.exp(-elapsed / (target > smooth[band] ? 0.07 : 0.24))));
      }
      return smooth.map((value) => Math.min(value * sound.gain, 1));
    },
  };
  return sound;
}
