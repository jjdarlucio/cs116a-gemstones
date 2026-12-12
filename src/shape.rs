use glam::{Mat4, Vec3};
use crate::plane::Plane;
use crate::polymesh::PolyMesh;
use crate::ray::Ray;
use crate::material::Material;

// Stores translation, rotation in radians, and scale.
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
}

impl Transform {
    pub fn new() -> Self {
        // Start with no movement, no rotation, and normal size.
        Self {
            translation: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
        }
    }

    // Combines scale, rotation, and translation into a local-to-world matrix.
    pub fn matrix(&self) -> Mat4 {
    let translation = Mat4::from_translation(self.translation);

    // Rotate around x first, then y, then z.
    let rotation_x = Mat4::from_rotation_x(self.rotation.x);
    let rotation_y = Mat4::from_rotation_y(self.rotation.y);
    let rotation_z = Mat4::from_rotation_z(self.rotation.z);
    let rotation = rotation_z * rotation_y * rotation_x;

    let scale = Mat4::from_scale(self.scale);

    // Matrix products act from right to left: scale, rotate, then move.
    translation * rotation * scale
}
}

// Stores the ray parameter, world-space hit point, and unit normal.
// Meshes keep n pointing Out of the object, so we can tell if a ray is going into a gem or coming out of it.
pub struct Hit {
    pub t: f32,
    pub p: Vec3,
    pub n: Vec3,
}

// Lets one scene list contain planes or triangle meshes.
pub enum Shape {
    Plane(Plane),
    PolyMesh(PolyMesh),
}

impl Shape {
    // Calls the hit method for the shape stored in this enum.
    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        match self {
            Shape::Plane(plane) => plane.hit(ray, t_min, t_max),
            Shape::PolyMesh(mesh) => mesh.hit(ray, t_min, t_max),
        }
    }
    // Borrows the material from the stored shape.
    pub fn material(&self) -> &Material {
        match self {
            Shape::Plane(plane) => &plane.material,
            Shape::PolyMesh(mesh) => &mesh.material,
        }
    }
}
