import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Crosshair {
    size: f32,
    thickness: f32,
    scale: f32,
    _padding: f32,
}

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var<uniform> crosshair: Crosshair;

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3(0.0031308));
}

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3(2.4));
    return select(hi, lo, c <= vec3(0.04045));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(screen_texture, screen_sampler, in.uv);

    let center = floor(vec2<f32>(textureDimensions(screen_texture)) / 2.0);
    let d = abs(in.position.xy - center);

    let half_size = crosshair.size * crosshair.scale / 2.0;
    let half_thickness = crosshair.thickness * crosshair.scale / 2.0;

    let horizontal = d.x < half_size && d.y < half_thickness;
    let vertical = d.y < half_size && d.x < half_thickness;

    if !(horizontal || vertical) {
        return color;
    }

    let inverted = srgb_to_linear(1.0 - linear_to_srgb(saturate(color.rgb)));
    return vec4(inverted, color.a);
}
