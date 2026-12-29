// 4 × 4 Bayer 抖动的球:光源绕着转,明暗全由像素疏密表示。格子对齐设备像素,边缘才硬。
float bayer(vec2 cell) {
  vec2 a = vec2(wrap(cell.x, 2.0), wrap(cell.y, 2.0));
  vec2 b = vec2(wrap(floor(cell.x * 0.5), 2.0), wrap(floor(cell.y * 0.5), 2.0));
  float low = a.x * 2.0 + a.y * 3.0 - 4.0 * a.x * a.y;
  float high = b.x * 2.0 + b.y * 3.0 - 4.0 * b.x * b.y;
  return (low * 4.0 + high + 0.5) / 16.0;
}
vec4 effect(vec2 p) {
  float unit = max(floor(2.0 / PX / 44.0 * PIXEL + 0.5), 1.0) * PX;
  vec2 cell = floor(p / unit);
  vec2 q = (cell + 0.5) * unit / R;
  float k = length(q);
  if (k > 1.0) {
    return vec4(0.0);
  }
  float z = sqrt(1.0 - k * k);
  vec3 sun = normalize(vec3(cos(TIME * 1.1) * 0.9, -0.55 + 0.2 * sin(TIME * 0.7), 0.35 + 0.55 * sin(TIME * 1.1)));
  float lit = saturate(dot(vec3(q, z), sun));
  float ripple = 0.5 + 0.5 * sin(q.y * 9.0 + TIME * 2.0 + q.x * 2.0);
  float tone = 0.05 + 0.88 * CONTRAST * lit * sqrt(lit) + 0.2 * pow(k, 5.0) + (0.05 + 0.15 * LEVEL) * RIPPLE * ripple * (1.0 - lit);
  float on = step(bayer(cell), tone);
  return paint(ramp(1.15 * lit + 0.1 * z), on);
}
