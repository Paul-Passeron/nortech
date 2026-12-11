use bevy::{
    asset::RenderAssetUsages,
    mesh::VertexAttributeValues,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{DEPTH, extruded_mesh};

fn image(w: u32, h: u32, opaque: &[(u32, u32)]) -> Image {
    let mut image = Image::new_fill(
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    for &(x, y) in opaque {
        image.set_color_at(x, y, Color::WHITE).unwrap();
    }
    image
}

fn positions(mesh: &Mesh) -> Vec<Vec3> {
    let Some(VertexAttributeValues::Float32x3(p)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no positions");
    };
    p.iter().copied().map(Vec3::from).collect()
}

fn quad_count(mesh: &Mesh) -> usize {
    mesh.indices().unwrap().len() / 6
}

#[test]
fn transparent_image_is_empty() {
    let mesh = extruded_mesh(&image(4, 4, &[]));
    assert_eq!(quad_count(&mesh), 0);
}

#[test]
fn single_pixel_is_a_box() {
    let mesh = extruded_mesh(&image(4, 4, &[(1, 1)]));
    assert_eq!(quad_count(&mesh), 6);
}

#[test]
fn shared_edge_has_no_wall() {
    let mesh = extruded_mesh(&image(4, 4, &[(1, 1), (2, 1)]));
    assert_eq!(quad_count(&mesh), 2 * 2 + 6);
}

#[test]
fn mesh_fits_in_unit_square() {
    let mesh = extruded_mesh(&image(4, 4, &[(0, 0), (3, 3)]));
    for p in positions(&mesh) {
        assert!(p.x.abs() <= 0.5 && p.y.abs() <= 0.5);
        assert!(p.z.abs() <= 0.125f32.mul_add(DEPTH, f32::EPSILON));
    }
}

#[test]
fn triangles_face_their_normals() {
    let mesh = extruded_mesh(&image(4, 4, &[(1, 1), (2, 2)]));
    let positions = positions(&mesh);
    let Some(VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        panic!("no normals");
    };
    let indices: Vec<usize> = mesh.indices().unwrap().iter().collect();
    for tri in indices.chunks(3) {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| positions[i]);
        let normal = Vec3::from(normals[tri[0]]);
        assert!((b - a).cross(c - a).dot(normal) > 0.0);
    }
}

#[test]
fn mesh_is_watertight() {
    use std::collections::HashMap;

    let mesh = extruded_mesh(&image(
        5,
        5,
        &[(0, 0), (1, 1), (2, 1), (2, 2), (3, 3), (4, 4), (4, 3)],
    ));
    let positions = positions(&mesh);
    let key = |p: Vec3| p.to_array().map(f32::to_bits);
    let indices: Vec<usize> = mesh.indices().unwrap().iter().collect();
    let mut edges = HashMap::new();
    for tri in indices.chunks(3) {
        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            let (a, b) = (key(positions[a]), key(positions[b]));
            *edges.entry(if a < b { (a, b) } else { (b, a) }).or_insert(0) += 1;
        }
    }
    assert!(edges.values().all(|&n| n % 2 == 0));
}
