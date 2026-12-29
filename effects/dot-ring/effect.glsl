// 三圈点绕行;亮头经过时整齐收拢,过后散开、变小,像被吹散的尘。
vec4 effect(vec2 p) {
  vec4 sum = vec4(0.0);
  float around = floor(mix(16.0, 44.0, DETAIL) * DENSITY);
  float lanes = floor(mix(1.0, 3.99, DETAIL));
  for (int i = 0; i < 132; i++) {
    float f = float(i);
    float lane = floor(f / around);
    if (lane >= lanes) {
      break;
    }
    float slot = (wrap(f, around) + 0.5 * lane) / around;
    float behind = fract(TIME * 0.62 - slot);
    float loose = smoothstep(0.1, 0.95, behind);
    float seed = hash(vec2(f, 11.0));
    float shift = (lane - (lanes - 1.0) * 0.5) * GAP;
    float drift = (seed - 0.4) * (0.16 + 0.12 * LEVEL) * SCATTER * loose * DETAIL;
    float radius = 0.68 + shift * (1.0 + 0.5 * loose) + drift;
    float a = slot * TAU + (hash(vec2(f, 5.0)) - 0.5) * 0.16 * loose * DETAIL;
    float glow = pow(1.0 - behind, 1.3);
    float size = dot_size(DOTS * mix(0.014, 0.043, glow) * mix(2.4, 1.0, DETAIL));
    float d = length(p - vec2(cos(a), sin(a)) * radius) - size;
    float alpha = cover(d) * (0.2 + 0.8 * glow) * smoothstep(0.0, 0.03, behind);
    sum = over(paint(ramp(behind * 1.15), alpha), sum);
  }
  return sum;
}
