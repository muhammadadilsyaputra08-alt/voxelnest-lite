// VoxelNest Lite — fragment shader terrain: cahaya langit x siang-malam, cahaya blok, AO, animasi tile, kabut.
#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::view

struct VoxelParams {
    day: vec4<f32>,   // x = cahaya siang (0..1), y = ambient minimum, z = waktu (detik), w = tinggi 1 tile dalam UV
    fog: vec4<f32>,   // rgb = warna kabut, a = jarak akhir
    misc: vec4<f32>,  // x = mode (0 = alpha-mask, 1 = blend), y = cahaya yang dipegang pemain, z = awal kabut, w = kilat
};
@group(2) @binding(0) var<uniform> p: VoxelParams;
@group(2) @binding(1) var atlas: texture_2d<f32>;
@group(2) @binding(2) var atlas_s: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var uv = in.uv;
    let frames = round(in.color.a * 8.0);
    if (frames > 1.0) {
        uv.y = uv.y + floor((p.day.z * 5.0) % frames) * p.day.w;
    }
    let t = textureSample(atlas, atlas_s, uv);
    if (p.misc.x < 0.5 && t.a < 0.5) { discard; }
    let dist = distance(in.world_position.xyz, view.world_position);
    let sky = in.color.r * p.day.x;
    let blk = in.color.g;
    let held = p.misc.y * clamp(1.0 - dist / 12.0, 0.0, 1.0);
    var l = max(max(sky, blk), max(held, p.day.y));
    l = clamp(l + p.misc.w * 0.25, 0.0, 1.0) * in.color.b;
    var rgb = t.rgb * l;
    let f = clamp((dist - p.misc.z) / max(p.fog.a - p.misc.z, 1.0), 0.0, 1.0);
    rgb = mix(rgb, p.fog.rgb, f * f);
    var a = 1.0;
    if (p.misc.x > 0.5) { a = t.a; }
    return vec4<f32>(rgb, a);
}
