use crate::camera::Camera;
use crate::film::Film;
use crate::material::{shade_pixel, Material};
use crate::optics::{beer_lambert, reflect, refract, schlick};
use crate::ray::Ray;
use crate::scene::Scene;
use crate::shape::Hit;
use glam::Vec3;
use rayon::prelude::*;

// How many times a ray may bounce. Gems need a lot of bounces.
const MAX_DEPTH: u32 = 12;
// New rays start this far from the surface so they don't hit it again.
const EPS: f32 = 0.0005;

// Follow one ray and return its color
fn trace(ray: &Ray, scene: &Scene, depth: u32) -> Vec3 {
    // Out of bounces: return black.
    if depth > MAX_DEPTH {
        return Vec3::ZERO;
    }
    // Use a unit direction, so t is a real distance (needed for absorption).
    let d = ray.direction().normalize();
    let ray = Ray::new(ray.origin(), d);

    // Find the closest thing the ray hits
    match scene.nearest_hit(&ray) {
        None => scene.background,
        Some((mut hit, shape)) => {
            let material = shape.material();
            // Gems get refraction. Everything else gets normal Phong shading
            if material.is_gem && !scene.settings.solid_gems {
                gem_color(&hit, material, d, scene, depth)
            } else {
                // Turn the normal toward the ray 
                if hit.n.dot(d) > 0.0 {
                    hit.n = -hit.n;
                }
                shade_pixel(&hit, material, scene, ray.origin())
            }
        }
    }
}

// A ray hit a gem: split it into a reflected ray and a refracted ray.
fn gem_color(hit: &Hit, m: &Material, d: Vec3, scene: &Scene, depth: u32) -> Vec3 {
    let entering = d.dot(hit.n) < 0.0;
    // Make the normal face the side the ray came from.
    let n = if entering { hit.n } else { -hit.n };
    // Going in: eta = 1 / ior. Coming out: eta = ior / 1.
    let eta = if entering { 1.0 / m.ior } else { m.ior };

    // The mirror direction, for the reflected ray
    let r = reflect(d, n);
    let reflected_ray = Ray::new(hit.p + EPS * r, r);
    let mut color;

    // With refraction turned off (only for the comparison image),
    // light goes straight through the gem without bending.
    let mut bent = refract(d, n, eta);
    if !scene.settings.refraction {
        bent = Some(d);
    }

    // bent is None when there is total internal reflection
    match bent {
        // Total internal reflection: all the light reflects.
        None => {
            color = trace(&reflected_ray, scene, depth + 1);
        }
        Some(t) => {
            // Schlick wants the angle on the air side.
            let cos_theta = if entering { -d.dot(n) } else { -t.dot(n) };
            // fr = how much reflects, 1 - fr = how much goes through
            let fr = schlick(cos_theta, m.ior);

            // Start the refracted ray a little way along t (never along n).
            let mut start = hit.p + EPS * t;
            if scene.settings.bug {
                start = hit.p + EPS * n; // the bug: n points back out of the gem
            }
            color = (1.0 - fr) * trace(&Ray::new(start, t), scene, depth + 1);

            // Skip very faint reflections to save time.
            if fr > 0.03 {
                color += fr * trace(&reflected_ray, scene, depth + 1);
            }
        }
    }

    // Shiny highlights from the lights on the outside of the gem (Blinn-Phong).
    if entering {
        // Add a small shiny highlight for each light
        for light in &scene.lights {
            let l = (light.position - hit.p).normalize();
            let h = (l - d).normalize();
            let amount = n.dot(h).max(0.0).powf(m.shininess);
            color += m.specular * light.brightness_at(hit.p) * amount;
        }
    }

    // Beer-Lambert: if this ray was traveling INSIDE the gem, it lost
    // some color on the way. hit.t is how far it traveled.
    if !entering && scene.settings.absorption {
        color *= beer_lambert(m.absorption, hit.t);
    }
    color
}

pub fn render(camera: &Camera, film: &mut Film, scene: &Scene, quick: bool) {
    // 4 rays per pixel, like my Stage 4 anti-aliasing
    let mut offsets = vec![(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];
    if quick {
        offsets = vec![(0.5, 0.5)];
    }
    let width = film.width() as usize;
    let height = film.height() as usize;
    // One RGB color per pixel. Each thread fills in whole rows
    let mut pixels = vec![[0u8; 3]; width * height];

    // par_chunks_mut gives each thread its own row to work on
    pixels.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
        for x in 0..width {
            let mut total = Vec3::ZERO;
            for &(offset_x, offset_y) in &offsets {
                let s = (x as f32 + offset_x) / width as f32;
                // Image rows run downward, but camera coordinates run upward.
                let t = 1.0 - (y as f32 + offset_y) / height as f32;
                total += trace(&camera.ray(s, t), scene, 0);
            }
            // Average the 4 rays and keep the color between 0 and 1
            let color = (total / offsets.len() as f32).clamp(Vec3::ZERO, Vec3::ONE);
            row[x] = [
                (color.x * 255.0) as u8,
                (color.y * 255.0) as u8,
                (color.z * 255.0) as u8,
            ];
        }
    });

    // Copy the finished pixels into the film so it can be saved
    for y in 0..height {
        for x in 0..width {
            film.set_pixel(x as u32, y as u32, pixels[y * width + x]);
        }
    }
}
