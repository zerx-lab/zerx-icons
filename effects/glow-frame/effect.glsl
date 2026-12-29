// 圆角方框的边缘流着光:向内晕开的深浅由噪声推着走,最外一圈是清晰的亮线。
vec4 effect(vec2 p) {
  vec2 corner = abs(p) - vec2(0.75 - 0.34);
  float d = length(max(corner, vec2(0.0))) + min(max(corner.x, corner.y), 0.0) - 0.34;
  float a = atan(p.y, p.x);
  vec2 round_trip = vec2(cos(a), sin(a));
  float flow = noise(round_trip * 1.5 * TURBULENCE + vec2(TIME * 0.6, TIME * -0.4)) * 0.65 + 0.35 * noise(round_trip * 3.2 * TURBULENCE - vec2(TIME * 0.9, 5.0));
  vec3 color = palette(a / TAU + 0.35 * flow - TIME * 0.16);

  float inside = max(-d, 0.0);
  float reach = (0.045 + (0.13 + 0.16 * LEVEL) * flow) * SPREAD;
  float inner = exp(-inside / reach) * cover(d);
  float outer = exp(-max(d, 0.0) / 0.05) * (1.0 - cover(d)) * 0.5;
  float line = cover(abs(d + 0.03) - max(mix(0.05, 0.026, DETAIL) * THICKNESS, 0.6 * PX));
  vec4 sum = paint(color, inner * 0.8 + outer);
  sum = over(paint(mix(color, vec3(1.0), 0.15 + 0.6 * smoothstep(0.5, 0.85, flow)), line), sum);
  return sum * smoothstep(0.0, 0.1, 1.0 - max(abs(p.x), abs(p.y)));
}
