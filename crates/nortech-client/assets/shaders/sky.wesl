import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, view},
};

struct Sky {
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    sun_color: vec4<f32>,
    sun_direction: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sky: Sky;

const SUN_DISK_COS: f32 = 0.99965;
const SUN_DISK_INTENSITY: f32 = 120.0;

const CLOUD_SCALE: f32 = 1.6;
const CLOUD_SPEED: vec2<f32> = vec2(0.012, 0.005);
const CLOUD_COVER: f32 = 0.48;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(123.34, 456.21));
    let r = q + dot(q, q + 45.32);
    return fract(r.x * r.y);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash(i);
    let b = hash(i + vec2(1.0, 0.0));
    let c = hash(i + vec2(0.0, 1.0));
    let d = hash(i + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var amplitude = 0.5;
    var q = p;
    for (var i = 0; i < 5; i++) {
        sum += amplitude * value_noise(q);
        q = q * 2.03 + vec2(1.7, 9.2);
        amplitude *= 0.5;
    }
    return sum;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_position.xyz - view.world_position);
    let up = dir.y;
    let above = smoothstep(-0.01, 0.06, up);

    var color = mix(sky.horizon.rgb, sky.zenith.rgb, pow(saturate(up), 0.5));

    let sun = normalize(sky.sun_direction.xyz);
    let cos_sun = dot(dir, sun);
    let towards_sun = saturate(cos_sun);
    let glow = 0.25 * pow(towards_sun, 6.0) + 0.6 * pow(towards_sun, 200.0);
    color += sky.sun_color.rgb * glow * above;

    var cover = 0.0;
    if up > 0.0 {
        let drift = globals.time * CLOUD_SPEED;
        let p = dir.xz / (up + 0.2) * CLOUD_SCALE + drift;
        let density = smoothstep(CLOUD_COVER, CLOUD_COVER + 0.18, fbm(p));
        let shade = mix(1.0, 0.72, smoothstep(0.6, 0.95, fbm(p * 1.7 + 3.1)));
        let cloud = vec3(1.05, 1.08, 1.12) * shade
            + sky.sun_color.rgb * 0.5 * pow(towards_sun, 4.0);
        let fade = smoothstep(0.02, 0.25, up);
        cover = density * fade;
        color = mix(color, cloud, cover);
    }

    let disk = smoothstep(SUN_DISK_COS, SUN_DISK_COS + 0.00005, cos_sun);
    color += sky.sun_color.rgb * disk * SUN_DISK_INTENSITY * above * (1.0 - cover);

    return vec4(color, 1.0);
}
