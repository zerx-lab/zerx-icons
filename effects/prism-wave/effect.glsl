// 三种颜色的声场上下对称地鼓起、错开、叠合;重叠处发白,中线始终亮着。
vec4 effect(vec2 p) {
  float x = p.x / 0.92;
  float envelope = square(square(cos(min(abs(x), 1.0) * TAU * 0.25)));
  float soft = 0.012 + 0.12 * SOFTNESS + PX;
  vec4 sum = vec4(0.0);
  float overlap = 0.0;
  for (int i = 0; i < 3; i++) {
    float f = float(i);
    float breath = 0.62 + 0.38 * sin(TIME * (1.0 + 0.23 * f) + f * 2.1);
    float hump = 0.25 + 0.75 * abs(sin(x * (2.6 + 0.6 * f) * WAVES - TIME * (1.1 + 0.2 * f) + f * 1.9));
    float height = min(AMPLITUDE * (0.42 + 0.5 * LEVEL) * envelope * breath * hump, 0.86);
    float body = (1.0 - smoothstep(max(height - soft, 0.0), height + soft, abs(p.y))) * smoothstep(0.0, 0.05, height);
    vec3 color = lift(mix(mix(C1, C2, step(0.5, f)), C3, step(1.5, f)), 0.5);
    // 靠近轮廓更浓,里面更透。
    float dense = FILL * mix(0.62, 1.0, smoothstep(0.2, 1.0, abs(p.y) / max(height, 0.001)));
    sum = over(paint(color, body * dense), sum);
    overlap += body;
  }
  sum = over(paint(vec3(1.0), 0.82 * smoothstep(1.4, 2.8, overlap) * saturate(sum.a)), sum);
  float axis = cover(abs(p.y) - max(0.012, 0.6 * PX)) * (1.0 - smoothstep(0.55, 0.98, abs(x)));
  return over(paint(mix(ramp(0.5 + 0.5 * x), vec3(1.0), 0.55), axis * 0.9), sum);
}
