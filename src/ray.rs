// A ray represents points p(t) = origin + t * direction.
use glam::{Mat4, Vec3};
use std::fmt;

// Stores a ray's starting point and direction.
pub struct Ray {
    // Starting position in world space.
    origin: Vec3,
    // Travel direction and step size; this vector is not automatically normalized.
    direction: Vec3,
}

impl Ray {
    // Store the supplied vectors exactly, preserving the original Ray behavior.
    pub fn new(origin: Vec3, direction: Vec3) -> Ray {
        Ray { origin, direction }
    }

    // Return a copy of the starting position without changing the ray.
    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    // Return a copy of the direction vector.
    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    // t = 0 is the origin; positive t moves forward and negative t moves backward.
    // t measures physical distance only when direction has length 1.
    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }

    // Apply an affine transform to the position and direction appropriately.
    pub fn transform(&self, transform: Mat4) -> Ray {
        // A point includes translation, while a direction does not.
        // Keep the transformed direction length so the ray parameter is preserved.
        let new_origin = transform.transform_point3(self.origin);
        let new_direction = transform.transform_vector3(self.direction);

        Ray {
            origin: new_origin,
            direction: new_direction,
        }
    }
}
// Allow printing a ray with {} for debugging and inspection.
impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Origin: {}, Direction: {}", self.origin, self.direction)
    }
}

// Preserve the original Project 1 tests for accessors, evaluation, and transforms.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_origin() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0));

        assert_eq!(ray.origin(), Vec3::new(1.0, 2.0, 3.0));
    }
    #[test]
    fn test_direction() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0));

        assert_eq!(ray.direction(), Vec3::new(4.0, 5.0, 6.0));
    }
    #[test]
    fn test_at() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, 0.0, 0.0));

        assert_eq!(ray.at(3.0), Vec3::new(7.0, 2.0, 3.0));
    }
    #[test]
    fn test_transform() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 0.0, 0.0));
        let transform = Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0));
        let transformed_ray = ray.transform(transform);

        assert_eq!(transformed_ray.origin(), Vec3::new(6.0, 2.0, 3.0));

        assert_eq!(transformed_ray.direction(), Vec3::new(1.0, 0.0, 0.0));
    }
    #[test]
    fn test_display() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0));
        let output = format!("{}", ray);
        assert_eq!(output, "Origin: [1, 2, 3], Direction: [4, 5, 6]");
    }
}
