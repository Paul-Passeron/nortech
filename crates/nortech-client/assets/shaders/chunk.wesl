
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    deferred::functions::deferred_output,
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var atlas_texture: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var atlas_sampler: sampler;

const GROUND_BOUNCE: vec3<f32> = vec3(0.55, 0.5, 0.42);
const SIDE_AMBIENT: f32 = 0.8;
// Brightness where no sky light reaches, so caves are dark but not void.
const MIN_BRIGHTNESS: f32 = 0.015;

// Maps a sky light level in 0..1 to a brightness, falling off quickly away
// from the sky like Minecraft's light curve.
fn sky_brightness(level: f32) -> f32 {
    return mix(MIN_BRIGHTNESS, 1.0, level / (4.0 - 3.0 * level));
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let layer = u32(round(in.uv_b.x));
    let texel = textureSample(atlas_texture, atlas_sampler, in.uv, layer);
    pbr_input.material.base_color *= texel;

    let n = normalize(in.world_normal);
    let sky_facing = n.y * 0.5 + 0.5;
    let face_ambient = mix(GROUND_BOUNCE, vec3(1.0), sky_facing)
        * mix(SIDE_AMBIENT, 1.0, abs(n.y));
    pbr_input.diffuse_occlusion *= face_ambient;

    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );

@if(PREPASS_PIPELINE)
    let out = deferred_output(in, pbr_input);
@if(!PREPASS_PIPELINE)
    var out: FragmentOutput;
@if(!PREPASS_PIPELINE)
    out.color = apply_pbr_lighting(pbr_input);
@if(!PREPASS_PIPELINE)
    out.color = vec4(out.color.rgb * sky_brightness(in.uv_b.y), out.color.a);
@if(!PREPASS_PIPELINE)
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);

    return out;
}
