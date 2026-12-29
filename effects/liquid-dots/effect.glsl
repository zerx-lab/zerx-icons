// 三颗液滴依次跃起;靠近时先伸出液桥,再融为一体。
float drops(vec2 p) {
  float field = 9.0;
  for (int i = 0; i < 3; i++) {
    float f = float(i) - 1.0;
    float beat = wrap(TIME * 0.95 - f * 0.16, 1.4);
    float hop = sin(min(beat, 0.7) / 0.7 * TAU * 0.5);
    float squeeze = 0.5 - 0.5 * cos(TIME * 0.95 / 1.4 * TAU + 0.6);
    vec2 at = vec2(f * (0.58 - 0.1 * squeeze), 0.14 - hop * BOUNCE * (0.26 + 0.24 * LEVEL));
    float d = length(p - at) - (DROPLET + 0.02 * hop);
    float h = saturate(0.5 + 0.5 * (field - d) / BRIDGE);
    field = mix(field, d, h) - BRIDGE * h * (1.0 - h);
  }
  return field;
}
vec4 effect(vec2 p) {
  float d = drops(p);
  float e = 0.02;
  vec2 slope = vec2(drops(p + vec2(e, 0.0)) - drops(p - vec2(e, 0.0)), drops(p + vec2(0.0, e)) - drops(p - vec2(0.0, e))) / (2.0 * e);
  // 从边缘到中心隆起,当作光滑的水面。
  float rise = saturate(-d / 0.2);
  float tilt = 1.0 - smoothstep(0.0, 1.0, rise);
  vec2 n = slope * tilt;

  vec3 color = ramp(0.5 + 0.62 * p.x);
  color = mix(color, vec3(1.0), 0.3 * smoothstep(0.1, 0.9, -n.y));
  color *= 1.0 - 0.22 * smoothstep(0.1, 1.0, n.y);
  color = mix(color, vec3(1.0), 0.38 * smoothstep(0.55, 0.95, n.y) * smoothstep(0.02, 0.05, -d));
  float spot = 1.0 - smoothstep(0.1, 0.34, length(n - vec2(-0.3, -0.52)));
  color = mix(color, vec3(1.0), 0.9 * spot * DETAIL);
  return paint(color, cover(d));
}
