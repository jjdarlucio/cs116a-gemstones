use glam::Vec3;
use crate::ray::Ray;
use crate::shape::{Hit, Shape};
use crate::light::PointLight;

// On/off switches, so we can render the same scene two ways for comparisons.
pub struct Settings {
    // Draw gems as solid Phong shapes like Stage 4 (the "before" image).
    pub solid_gems: bool,
    // Beer-Lambert absorption (color) inside the gems.
    pub absorption: bool,
    // Turn the bug back on: start refracted rays along n instead of along t.
    pub bug: bool,
    // Bend light with Snell's law. false = light goes straight through (for the comparison).
    pub refraction: bool,
}

// Stores the shapes, point lights, background color and settings.
pub struct Scene {
    pub shapes: Vec<Shape>,
    pub lights: Vec<PointLight>,
    // The color returned when a ray hits nothing.
    pub background: Vec3,
    pub settings: Settings,
}

impl Scene {
    pub fn new(background: Vec3) -> Self {
        Self {
            shapes: Vec::new(),
            lights: Vec::new(),
            background,
            settings: Settings { solid_gems: false, absorption: true, bug: false, refraction: true },
        }
    }
    // Finds the closest valid hit and the shape it belongs to.
    pub fn nearest_hit(&self, ray: &Ray) -> Option<(Hit, &Shape)> {
    // Start without a hit; each closer result reduces the allowed range.
    let mut closest_t = f32::INFINITY;
    let mut result = None;


    for shape in &self.shapes {
        if let Some(hit) = shape.hit(ray, 0.0001, closest_t) {
            closest_t = hit.t;
            result = Some((hit, shape));
        }
    }

    result
    }
    // Returns true as soon as any shape hits within the supplied range.
    pub fn any_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        // A shadow check only needs one blocker, so stop at the first hit.
        for shape in &self.shapes {
            if shape.hit(ray, t_min, t_max).is_some() {
                return true;
            }
        }
        false
    }
}
