use glam::Vec3;
use crate::shape::Hit;
use crate::scene::Scene;
use crate::ray::Ray;

// Stores the diffuse color, specular color, and highlight exponent.
// The last three fields are new for gems (Refraction lecture, slide 24).
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,

    // true = light goes through it (a gem). false = solid, like Stage 4.
    pub is_gem: bool,
    // Index of refraction (1.0 = air).
    pub ior: f32,
    // How fast each color (R, G, B) is soaked up inside the gem.
    pub absorption: Vec3,
}

impl Material {
    // A solid Phong material, same as Stage 4.
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self {
            diffuse,
            specular,
            shininess,
            is_gem: false,
            ior: 1.0,
            absorption: Vec3::ZERO,
        }
    }

    // A clear gem. The diffuse color is only used for the "before" image,
    // where gems are drawn solid like Stage 4.
    pub fn gem(color: Vec3, ior: f32, absorption: Vec3) -> Self {
        Self {
            diffuse: color,
            specular: Vec3::ONE,
            shininess: 500.0,
            is_gem: true,
            ior,
            absorption,
        }
    }
}

// Adds ambient, diffuse, and Blinn-Phong lighting, skipping blocked lights.
// (Same as Stage 4.)
pub fn shade_pixel(
    hit: &Hit,
    material: &Material,
    scene: &Scene,
    eye: Vec3,
) -> Vec3 {
    // Add ambient once so surfaces retain a little color in shadow.
    let mut color = material.diffuse * 0.15;
    // Highlights depend on the direction from the surface toward the eye.
    let v = (eye - hit.p).normalize();
    for light in &scene.lights {
        // Each point light gets its own direction, distance, and shadow ray.
        let to_light = light.position - hit.p;
        let light_distance = to_light.length();
        let l = to_light.normalize();
        let shadow_ray = Ray::new(hit.p, l);
        // Skip self-hits near the origin and only look for blockers up to the light.
        if scene.any_hit(&shadow_ray, 0.001, light_distance) {
            continue;
        }
        // The half vector combines the light and viewing directions.
        let h = (v + l).normalize();
        let diffuse_amount = hit.n.dot(l).max(0.0);
        if diffuse_amount == 0.0 {
            continue;
        }
        // Shininess controls how tightly the highlight falls off.
        let specular_amount = hit.n.dot(h).max(0.0).powf(material.shininess);
        // Spotlights are dark outside their cone; point lights return their intensity.
        let brightness = light.brightness_at(hit.p);
        // Add this visible light's diffuse and specular contributions.
        color += material.diffuse * brightness * diffuse_amount;
        color += material.specular * brightness * specular_amount;
    }

    // Keep each RGB component in the range expected by the renderer.
    color.clamp(Vec3::ZERO, Vec3::ONE)
}
