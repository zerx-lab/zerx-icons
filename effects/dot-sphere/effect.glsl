// 点按黄金角均匀铺在球面上,转动时前后有虚实;一道波从上扫到下,扫过的点变大。
vec4 effect(vec2 p) {
  float count = floor(mix(40.0, 170.0, DETAIL) * DENSITY);
  vec4 sum = vec4(0.0);
  float scan = 1.5 - wrap(TIME * 0.9, 3.0);
  for (int i = 0; i < 170; i++) {
    float f = float(i) + 0.5;
    if (f > count) {
      break;
    }
    float y = 1.0 - 2.0 * f / count;
    float ring = sqrt(1.0 - y * y);
    float a = f * 2.3999632 + TIME * 0.55;
    vec2 tilted = turn(vec2(y, sin(a) * ring), TILT);
    float x = cos(a) * ring;
    float front = 0.5 + 0.5 * tilted.y;
    float wave = WAVE * exp(-square((tilted.x + scan) * 3.2));
    float reach = 0.77 + 0.09 * LEVEL * wave;
    float size = dot_size(DOTS * mix(0.011, 0.03, front) * (1.0 + 0.75 * wave) * mix(1.7, 1.0, DETAIL));
    float d = length(p - vec2(x, tilted.x) * reach) - size;
    float alpha = cover(d) * mix(0.16, 1.0, front * front);
    sum = over(paint(ramp(0.5 + 0.5 * tilted.x), alpha), sum);
  }
  return sum;
}
