// 一圈粒子依次排成圆、星光、方、三角;每颗出发的时刻错开,变形像一阵风绕过去。
vec2 outline(float a, float shape) {
  vec2 way = vec2(cos(a), sin(a));
  vec2 size = abs(way);
  if (shape < 0.5) {
    return way * 0.7;
  }
  if (shape < 1.5) {
    // 星形线:参数均匀时点往尖角聚,尖才画得出来。
    return sign(way) * pow(size, vec2(2.5)) * 0.84;
  }
  if (shape < 2.5) {
    return way * 0.63 / pow(pow(size.x, 7.0) + pow(size.y, 7.0), 0.142857);
  }
  float third = TAU / 3.0;
  return way * min(0.43 / cos(wrap(a + TAU * 0.25 + third * 0.5, third) - third * 0.5), 0.78) + vec2(0.0, 0.1);
}
vec4 effect(vec2 p) {
  vec4 sum = vec4(0.0);
  float around = floor(mix(24.0, 60.0, DETAIL) * DENSITY / 4.0) * 4.0;
  float lanes = floor(mix(1.0, 2.99, DETAIL));
  for (int i = 0; i < 120; i++) {
    float f = float(i);
    float lane = floor(f / around);
    if (lane >= lanes) {
      break;
    }
    float slot = wrap(f, around) / around;
    float a = slot * TAU;
    float clock = TIME * 0.5 - STAGGER * slot - 0.05 * lane;
    float turnover = floor(clock);
    float go = smoothstep(0.0, 1.0, saturate((clock - turnover) * 2.2));
    float flight = 4.0 * go * (1.0 - go);
    float seed = hash(vec2(f, 2.0));
    vec2 at = mix(outline(a, wrap(turnover, 4.0)), outline(a, wrap(turnover + 1.0, 4.0)), go);
    at = turn(at, flight * (0.3 + 0.06 * seed));
    at *= (1.0 - 0.2 * lane) * (1.0 + (seed - 0.5) * 0.16 * SCATTER * flight + 0.05 * LEVEL * sin(TIME * 5.0 + a * 3.0));
    float size = dot_size(DOTS * (0.03 - 0.012 * lane) * (1.0 - 0.3 * flight) * mix(1.9, 1.0, DETAIL));
    sum = over(paint(palette(slot + TIME * 0.12), cover(length(p - at) - size) * (1.0 - 0.5 * lane)), sum);
  }
  return sum;
}
