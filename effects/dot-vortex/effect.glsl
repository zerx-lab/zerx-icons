// 粒子从外圈生出,沿两条旋臂越转越快,缩小着落进中心。
vec4 effect(vec2 p) {
  vec4 sum = vec4(0.0);
  float count = floor(mix(44.0, 150.0, DETAIL) * DENSITY);
  float hub = exp(-square(length(p) / (0.13 + 0.05 * LEVEL)));
  for (int i = 0; i < 150; i++) {
    float f = float(i);
    if (f >= count) {
      break;
    }
    float seed = hash(vec2(f, 3.0));
    float life = fract(f / count + TIME * (0.13 + 0.09 * LEVEL));
    float far = 1.0 - life;
    float radius = 0.06 + 0.8 * pow(far, 0.85) + (seed - 0.5) * 0.13 * far;
    float arm = wrap(f, ARMS) * TAU / ARMS;
    float a = arm + TIME * 0.5 + WINDING * life + (hash(vec2(f, 7.0)) - 0.5) * 0.75 * far;
    vec2 at = vec2(cos(a), sin(a)) * radius;
    float size = dot_size(DOTS * mix(0.013, 0.036, far) * (0.65 + 0.7 * seed) * mix(1.5, 1.0, DETAIL));
    float alpha = smoothstep(0.0, 0.14, life) * (1.0 - smoothstep(0.86, 1.0, life));
    sum = over(paint(ramp(far * 1.05), cover(length(p - at) - size) * alpha), sum);
  }
  return over(sum, paint(C1, hub * 0.85));
}
