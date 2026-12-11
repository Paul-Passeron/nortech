use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    platform::collections::HashMap,
    prelude::*,
};
use nortech_core::registry::items::ItemId;

use crate::{registry::ItemRegistryRes, render::items::ItemTextures};

#[cfg(test)]
mod test;

const DEPTH: f32 = 2.0;

/// 3D model of a non-block item: its texture extruded by one pixel.
#[derive(Clone)]
pub struct ItemModel {
    pub mesh: Handle<Mesh>,
    pub material: Handle<StandardMaterial>,
}

/// Models of the non-block items whose texture has loaded. Changes whenever a
/// model is added, so users can rebuild what they spawned.
#[derive(Default, Resource)]
pub struct ItemModels(HashMap<ItemId, ItemModel>);

impl ItemModels {
    pub fn get(&self, item: ItemId) -> Option<&ItemModel> {
        self.0.get(&item)
    }
}

pub struct ItemModelsPlugin;

impl ItemModelsPlugin {
    const ALPHA_CUTOFF: f32 = 0.5;

    fn build_models(
        textures: Res<ItemTextures>,
        registry: Res<ItemRegistryRes>,
        images: Res<Assets<Image>>,
        mut models: ResMut<ItemModels>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
    ) {
        if textures.is_changed() || registry.is_changed() {
            for (_, model) in models.0.drain() {
                meshes.remove(&model.mesh);
                materials.remove(&model.material);
            }
        }
        for (item, def) in registry.iter() {
            if def.block.is_some() || models.0.contains_key(&item) {
                continue;
            }
            let texture = textures.get(item);
            let Some(image) = images.get(&texture) else {
                continue;
            };
            let mesh = meshes.add(extruded_mesh(image));
            let material = materials.add(StandardMaterial {
                base_color_texture: Some(texture),
                alpha_mode: AlphaMode::Mask(Self::ALPHA_CUTOFF),
                perceptual_roughness: 1.0,
                ..default()
            });
            models.0.insert(item, ItemModel { mesh, material });
        }
    }
}

impl Plugin for ItemModelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ItemModels>().add_systems(
            Update,
            Self::build_models.run_if(resource_exists::<ItemTextures>),
        );
    }
}

fn opaque(image: &Image, x: i64, y: i64) -> bool {
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return false;
    };
    image
        .get_color_at(x, y)
        .is_ok_and(|c| c.alpha() >= ItemModelsPlugin::ALPHA_CUTOFF)
}

#[derive(Default)]
struct MeshBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl MeshBuilder {
    /// Adds a quad, winding it so it faces `normal`.
    fn quad(&mut self, corners: [Vec3; 4], normal: Vec3, uvs: [Vec2; 4]) {
        let start = self.positions.len() as u32;
        self.positions.extend(corners.map(<[f32; 3]>::from));
        self.normals.extend([normal.to_array(); 4]);
        self.uvs.extend(uvs.map(<[f32; 2]>::from));
        let facing = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .dot(normal);
        let order =
            if facing > 0.0 { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] };
        self.indices.extend(order.map(|i| start + i));
    }

    fn build(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

pub fn extruded_mesh(image: &Image) -> Mesh {
    let (w, h) = (image.width(), image.height());
    let pixel = Vec2::new(1.0 / w as f32, 1.0 / h as f32);
    let half_depth = pixel.x / 2.0 * DEPTH;
    let mut mesh = MeshBuilder::default();

    let square = [
        Vec2::new(-0.5, -0.5),
        Vec2::new(0.5, -0.5),
        Vec2::new(0.5, 0.5),
        Vec2::new(-0.5, 0.5),
    ];
    let square_uvs = square.map(|p| Vec2::new(p.x + 0.5, 0.5 - p.y));
    for z in [half_depth, -half_depth] {
        mesh.quad(
            square.map(|p| p.extend(z)),
            Vec3::Z * z.signum(),
            square_uvs,
        );
    }

    for py in 0..i64::from(h) {
        for px in 0..i64::from(w) {
            if !opaque(image, px, py) {
                continue;
            }
            let left = (px as f32).mul_add(pixel.x, -0.5);
            let right = left + pixel.x;
            let top = (py as f32).mul_add(-pixel.y, 0.5);
            let bottom = top - pixel.y;
            let uv = Vec2::new(
                (px as f32 + 0.5) * pixel.x,
                (py as f32 + 0.5) * pixel.y,
            );
            // (neighbour offset, outward normal, edge endpoints in XY)
            let sides = [
                ((-1, 0), Vec3::NEG_X, [(left, bottom), (left, top)]),
                ((1, 0), Vec3::X, [(right, bottom), (right, top)]),
                ((0, -1), Vec3::Y, [(left, top), (right, top)]),
                ((0, 1), Vec3::NEG_Y, [(left, bottom), (right, bottom)]),
            ];
            for ((dx, dy), normal, [(x0, y0), (x1, y1)]) in sides {
                if opaque(image, px + dx, py + dy) {
                    continue;
                }
                let corners = [
                    Vec3::new(x0, y0, -half_depth),
                    Vec3::new(x1, y1, -half_depth),
                    Vec3::new(x1, y1, half_depth),
                    Vec3::new(x0, y0, half_depth),
                ];
                mesh.quad(corners, normal, [uv; 4]);
            }
        }
    }
    mesh.build()
}
