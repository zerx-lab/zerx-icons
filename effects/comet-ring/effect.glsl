// 一颗彗星沿圆环飞行,尾巴越拖越细;飞过的地方落下几粒火星。
float heading(float time) {
  return time * 3.1 + 0.55 * sin(time * 3.1);
}
vec4 effect(vec2 p) {
  float r = length(p);
  float head = heading(TIME);
  float behind = wrap(head - atan(p.y, p.x), TAU) / TAU;
  float tail = saturate(1.0 - behind / TAIL);
  float thick = mix(0.082, 0.068, DETAIL) * THICKNESS;
  float half_width = max(thick * (0.12 + 0.88 * tail * tail), 0.5 * PX);
  float ring = cover(abs(r - 0.7) - half_width) * pow(tail, 1.5);
  vec2 at = vec2(cos(head), sin(head)) * 0.7;
  float nose = length(p - at);
  // 尾巴的起点与头部的圆相接,接缝在圆里面。
  float cap = cover(nose - thick);

  vec3 color = ramp(behind * 1.35);
  vec4 sum = paint(C2, 0.12 * cover(abs(r - 0.7) - max(0.012, 0.5 * PX)));
  sum = over(paint(C1, 0.5 * exp(-square(nose / 0.17)) * (0.7 + 0.6 * LEVEL)), sum);
  sum = over(paint(color, max(ring, 0.0)), sum);
  sum = over(paint(C1, cap), sum);
  sum = over(paint(vec3(1.0), 0.85 * (1.0 - smoothstep(0.0, thick * 0.8, nose))), sum);

  for (int i = 0; i < 40; i++) {
    float f = float(i);
    if (f >= SPARKS) {
      break;
    }
    float turnover = TIME * 0.8 + f / SPARKS;
    float age = fract(turnover);
    float seed = hash(vec2(f, floor(turnover)));
    float born = heading(TIME - age / 0.8);
    float side = 2.0 * step(0.5, seed) - 1.0;
    float radius = 0.7 + side * (0.05 + 0.2 * age * (0.3 + 0.7 * fract(seed * 7.0)));
    float a = born + 0.25 * age;
    float size = dot_size(0.022 * (1.0 - age));
    float alpha = square(1.0 - age) * DETAIL * smoothstep(0.0, 0.1, age);
    sum = over(paint(C1, cover(length(p - vec2(cos(a), sin(a)) * radius) - size) * alpha), sum);
  }
  return sum;
}
