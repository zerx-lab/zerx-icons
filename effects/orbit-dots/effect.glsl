// 三条倾斜的轨道,各有一颗领头的粒子拖着渐小的尾迹;中间的核随节奏明暗。
vec4 effect(vec2 p) {
  vec4 sum = vec4(0.0);
  vec2 axes = vec2(0.79, FLATNESS);
  float trail = floor(mix(8.0, 26.0, DETAIL));
  for (int o = 0; o < 3; o++) {
    float lane = float(o);
    vec2 q = turn(p, -(lane * TAU / 6.0 + 0.26));
    vec3 color = mix(mix(C1, C2, step(0.5, lane)), C3, step(1.5, lane));
    // 椭圆的近似距离:隐函数值除以梯度长度。
    vec2 unit = q / axes;
    float track = (length(unit) - 1.0) * length(unit) / max(length(unit / axes), 0.001);
    sum = over(sum, paint(color, 0.26 * cover(abs(track) - 0.5 * max(0.012, PX))));
    for (int i = 0; i < 26; i++) {
      float f = float(i);
      if (f >= trail) {
        break;
      }
      float age = f / trail;
      float a = TIME * 2.3 + lane * TAU / 3.0 - age * TRAIL - 0.1 * step(0.5, f);
      vec2 at = vec2(cos(a), sin(a)) * axes;
      float front = 0.5 + 0.5 * sin(a);
      float size = dot_size(DOTS * mix(mix(0.034, 0.008, age), 0.078, step(f, 0.5)) * mix(0.72, 1.12, front) * mix(1.4, 1.0, DETAIL));
      sum = over(paint(color, cover(length(q - at) - size) * (1.0 - age) * mix(0.55, 1.0, front)), sum);
    }
  }
  float core = max(CORE * (0.115 + 0.012 * sin(TIME * 3.0) + 0.03 * LEVEL), 0.001);
  float r = length(p);
  sum = over(paint(C2, 0.4 * min(CORE, 1.0) * exp(-square(r / 0.24))), sum);
  return over(paint(mix(C2, vec3(1.0), 0.6 * (1.0 - smoothstep(0.0, 1.0, r / core))), cover(r - core)), sum);
}
