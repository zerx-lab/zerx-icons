// 暗色球里横着一张发光的薄膜,随声音起伏;上下各有一层更淡的膜跟着它,才有厚度。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  float span = pow(max(1.0 - q.x * q.x, 0.0), 0.7);
  float t = TIME * 1.1;
  float bend = (0.13 + 0.26 * LEVEL) * sin(q.x * 2.3 * WAVES - t) + 0.07 * sin(q.x * 4.6 * WAVES + t * 0.6 + 1.3);
  float d = q.y - span * AMPLITUDE * bend;
  // 膜的宽度也在呼吸,两侧厚薄不一。
  float w = THICKNESS * (0.13 + 0.04 * sin(q.x * 3.1 + t * 0.7));
  float sheet = exp(-square(d / w)) * span;
  float upper = exp(-square((d + 1.25 * w) / (1.7 * w))) * span;
  float lower = exp(-square((d - 1.35 * w) / (1.9 * w))) * span;
  float crest = exp(-square(d / max(0.035, 1.2 * PX))) * span;

  vec3 color = mix(C1 * 0.12, C3 * 0.34, smoothstep(-0.9, 0.9, q.y));
  color = mix(color, lift(C3, 0.5), 0.72 * upper);
  color = mix(color, lift(C1, 0.5), 0.66 * lower);
  color = mix(color, lift(C2, 0.7), 0.92 * sheet);
  color = mix(color, vec3(1.0), 0.62 * crest);
  color *= 0.62 + 0.38 * z;
  color += lift(C3, 0.5) * (0.4 * pow(k, 7.0));
  return paint(min(color, vec3(1.0)), cover(length(p) - R));
}
