// Ours, after Slowlight's entry points (NOTICE): the layer of a background that does not move,
// drawn once for its size and appearance.

@fragment
fn fs_bake(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let uv = at.xy * frame.size.zw;
  return bake(vec2f((uv.x * 2.0 - 1.0) * aspect(), 1.0 - uv.y * 2.0), uv);
}
