use bevy::pbr::Material;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef, ShaderType};

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct VoxelParams { pub day: Vec4, pub fog: Vec4, pub misc: Vec4 }

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct VoxelMaterial {
    #[uniform(0)] pub params: VoxelParams,
    #[texture(1)] #[sampler(2)] pub atlas: Handle<Image>,
    pub blend: bool,
}
impl Material for VoxelMaterial {
    fn fragment_shader() -> ShaderRef { "shaders/voxel.wgsl".into() }
    fn alpha_mode(&self) -> AlphaMode { if self.blend { AlphaMode::Blend } else { AlphaMode::Opaque } }
}
