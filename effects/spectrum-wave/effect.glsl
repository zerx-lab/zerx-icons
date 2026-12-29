// 五缕光波共用两端的结点,波峰错落;波与中线之间填一层薄光。
vec4 effect(vec2 p) {
  float envelope = square(cos(min(abs(p.x) / 0.94, 1.0) * TAU * 0.25));
  float width = mix(0.05, 0.018, DETAIL) * THICKNESS;
  vec4 sum = vec4(0.0);
  float strands = mix(min(STRANDS, 3.0), STRANDS, step(0.4, DETAIL));
  for (int i = 0; i < 8; i++) {
    float f = float(i);
    if (f >= strands) {
      break;
    }
    float swell = 0.55 + 0.45 * sin(TIME * (1.1 + 0.17 * f) + f * 2.4);
    float y = envelope * AMPLITUDE * (0.32 + 0.44 * LEVEL) * swell * sin(p.x * (3.6 + 0.7 * f) - TIME * (2.4 + 0.3 * f) + f * 1.2);
    float d = abs(p.y - y);
    float gap = max(max(p.y - max(y, 0.0), min(y, 0.0) - p.y), 0.0);
    float line = cover(d - max(width * (0.35 + envelope), 0.4 * PX));
    float glow = 0.42 * exp(-d / 0.055) + 0.42 * FILL * cover(gap) * (0.3 + 0.7 * saturate(abs(p.y) / 0.3));
    vec3 color = palette(f / strands + p.x * 0.16);
    sum = over(sum, paint(color, (line * 0.95 + glow * envelope) * (1.0 - smoothstep(0.6, 0.96, abs(p.x)))));
  }
  return sum;
}
