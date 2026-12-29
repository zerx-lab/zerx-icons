// 圆形点阵:两组波纹从中心与偏心处荡开,点随波峰变大。
vec4 effect(vec2 p) {
  // 奇数格,正中才有一颗点。
  float cells = floor((7.0 + 2.0 * step(0.35, DETAIL) + 4.0 * step(0.9, DETAIL)) * DENSITY * 0.5) * 2.0 + 1.0;
  float pitch = 2.0 * R / cells;
  vec2 cell = floor(p / pitch + 0.5);
  vec2 at = cell * pitch;
  float far = length(at) / R;
  float away = length(at - vec2(0.35 * cos(TIME * 0.7), 0.35 * sin(TIME * 0.7)));
  float wave = 0.5 + 0.5 * sin(far * 6.5 * WAVES - TIME * 3.6);
  float cross_wave = 0.5 + 0.5 * sin(away * 8.0 * WAVES - TIME * 2.4 + 1.0);
  float crest = pow(mix(wave, cross_wave, 0.35), 1.6);
  float inside = 1.0 - smoothstep(0.98, 1.0, far + 0.02);
  float size = pitch * (0.1 + (0.27 + 0.12 * LEVEL) * CONTRAST * crest) * (1.0 - 0.35 * far * far);
  float alpha = cover(length(p - at) - dot_size(size)) * inside;
  return paint(ramp(far * 0.9 + 0.12 * wave), alpha * (0.42 + 0.58 * crest));
}
