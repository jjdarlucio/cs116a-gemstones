use crate::ray::Ray;
use crate::shape::{Hit, Transform};
use glam::Vec3;
use crate::material::Material;

// Stores an infinite plane's local point, normal, transform, and material.
pub struct Plane {
    pub a: Vec3,
    pub n: Vec3,
    pub transform: Transform,
    pub material: Material
}

impl Plane {
    pub fn new(material: Material) -> Self {
        Self {
            // Start with a horizontal plane through the local origin.
            a: Vec3::ZERO,
            n: Vec3::Y,
            transform: Transform::new(),
            material,
        }
    }
    // Returns the world-space hit point and a unit normal facing the incoming ray.
    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
    // Test the ray against the plane in its local coordinates.
    let inverse = self.transform.matrix().inverse();
    let local_ray = ray.transform(inverse);

    let e = local_ray.origin();
    let d = local_ray.direction();

    let denom = d.dot(self.n);

    // A nearly zero dot product means the ray is parallel to the plane.
    if denom.abs() < 0.000001 {
        return None;
    }

    // Solve the plane equation, then reject hits outside the allowed range.
    let t = (self.a - e).dot(self.n) / denom;

    if t < t_min || t > t_max {
        return None;
    }

    let p = ray.at(t);

    // Convert the normal to world space and make it face the incoming ray.
    let mut n = inverse
        .transpose()
        .transform_vector3(self.n)
        .normalize();

    if ray.direction().dot(n) > 0.0 {
        n = -n;
    }

    Some(Hit { t, p, n })
    }   
}