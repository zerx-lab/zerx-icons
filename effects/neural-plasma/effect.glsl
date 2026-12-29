// 层层旋转的正弦互相推移,连成一张不断改接的神经网;细丝相交处最亮。
vec4 effect(vec2 p) {
  vec2 q = p / R;
  float k = min(length(q), 1.0);
  float z = sqrt(1.0 - k * k);
  float t = TIME * 0.8;
  vec2 s = q * (1.25 - 0.25 * z) * 1.5 * DENSITY;
  vec2 push = vec2(0.0);
  float web = 0.0;
  float reach = 2.2;
  float weight = 0.0;
  for (int i = 0; i < 8; i++) {
    s = turn(s, 1.13);
    push = turn(push, 1.13);
    vec2 wave = s * reach + push + vec2(float(i) * 1.7 - t * 0.6, t * 0.45);
    push += sin(wave) * 1.1;
    web += (cos(wave.x) + cos(wave.y)) / reach;
    weight += 1.0 / reach;
    reach *= 1.24;
  }
  float field = web / weight;
  // 场的零线总是连成网,粗细随处不同;再叠一层等高线当细丝。
  float main_line = pow(saturate(1.0 - abs(field) * 1.9), SHARPNESS);
  float fine = pow(saturate(1.0 - abs(sin(field * 6.0 + 1.6))), SHARPNESS * 1.4) * 0.5 * VEINS;
  float power = (0.75 + 0.5 * LEVEL) * (0.8 + 0.2 * sin(t * 1.6 + field * 5.0));
  float haze = 0.42 * BLOOM * exp(-abs(field) * 3.0);
  float charge = saturate((main_line + fine) * power + 0.4 * haze);

  vec3 color = mix(C1 * 0.13, C1 * 0.42, 0.5 + 0.5 * q.y);
  color = mix(color, lift(C2, 0.5), saturate(haze + 0.9 * charge));
  color = mix(color, lift(C3, 0.8), smoothstep(0.3, 0.9, charge));
  color = mix(color, vec3(1.0), 0.8 * smoothstep(0.75, 1.0, main_line * power));
  color *= 0.7 + 0.3 * z;
  color += lift(C2, 0.5) * (0.35 * pow(k, 7.0));
  return paint(min(color, vec3(1.0)), cover(length(p) - R));
}
