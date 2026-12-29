// 三圈光互相缠绕,厚薄随流动变化;一圈细亮线把它们收住。
vec4 effect(vec2 p) {
  float a = atan(p.y, p.x);
  float r = length(p);
  vec4 sum = vec4(0.0);
  for (int i = 0; i < 3; i++) {
    float f = float(i);
    float spin = TIME * (0.9 + 0.23 * f) + f * 2.1;
    float bend = sin(a * 2.0 + spin) * 0.6 + sin(a * 3.0 - spin * 0.8 + f) * 0.4;
    float radius = 0.63 + SWING * (0.035 + 0.055 * LEVEL) * bend;
    float thick = THICKNESS * 0.045 + THICKNESS * 0.04 * (0.5 + 0.5 * sin(a - spin * 1.4 + f));
    float d = r - radius;
    float body = exp(-square(d / thick));
    float glow = exp(-abs(d) / 0.085) * 0.4 * BLOOM;
    vec3 color = palette(a / TAU + f / 3.0 + TIME * 0.08);
    sum = over(sum, paint(color, (body * 0.72 + glow) * smoothstep(1.0, 0.94, max(r, 0.94))));
  }
  float spark = square(0.5 + 0.5 * cos(a - TIME * 1.7));
  float line = exp(-square((r - 0.63) / max(0.012, 0.7 * PX)));
  sum = over(paint(vec3(1.0), line * spark * 0.95), sum);
  return sum * smoothstep(0.0, 0.1, 1.0 - r);
}
