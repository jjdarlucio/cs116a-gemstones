// The cut experiment: does Tolkowsky's pavilion angle really return the most light?
// We shine light straight down onto a diamond and follow it with the same
// refract / Schlick / total internal reflection code the renderer uses.
// Then we count how much light comes back out the TOP (what you see)
// and how much leaks out the BOTTOM (wasted).
use glam::Vec3;

use crate::cuts::round_brilliant;
use crate::material::Material;
use crate::optics::{reflect, refract, schlick};
use crate::polymesh::PolyMesh;
use crate::ray::Ray;

const EPS: f32 = 0.0005;

// Follow a beam carrying `energy`. Returns (energy out the top, energy out the bottom).
fn follow(mesh: &PolyMesh, ior: f32, ray: Ray, energy: f32, depth: u32) -> (f32, f32) {
    if depth > 30 || energy < 0.0001 {
        return (0.0, 0.0);
    }
    let d = ray.direction();
    let hit = match mesh.hit(&ray, 0.00001, f32::INFINITY) {
        Some(hit) => hit,
        None => {
            // The beam left the stone: is it going up or down?
            if d.y > 0.0 {
                return (energy, 0.0);
            } else {
                return (0.0, energy);
            }
        }
    };

    let entering = d.dot(hit.n) < 0.0;
    let n = if entering { hit.n } else { -hit.n };
    let eta = if entering { 1.0 / ior } else { ior };
    let r = reflect(d, n);

    match refract(d, n, eta) {
        // Total internal reflection: all the energy reflects.
        None => follow(mesh, ior, Ray::new(hit.p + EPS * r, r), energy, depth + 1),
        Some(t) => {
            let cos_theta = if entering { -d.dot(n) } else { -t.dot(n) };
            let fr = schlick(cos_theta, ior);
            let (up1, down1) = follow(mesh, ior, Ray::new(hit.p + EPS * r, r), energy * fr, depth + 1);
            let (up2, down2) = follow(mesh, ior, Ray::new(hit.p + EPS * t, t), energy * (1.0 - fr), depth + 1);
            (up1 + up2, down1 + down2)
        }
    }
}

// Returns the share of light that comes out the top (0 to 1).
pub fn light_return(pavilion_deg: f32) -> f32 {
    let ior = 2.417; // diamond
    let mut mesh = round_brilliant(34.5, pavilion_deg, 0.53, Material::new(Vec3::ONE, Vec3::ZERO, 1.0));
    mesh.finish(true);

    // A grid of beams over the top of the stone (radius 1, centered on x = z = 0).
    let grid = 150;
    let mut total_up = 0.0;
    let mut beams = 0.0;
    for i in 0..grid {
        for j in 0..grid {
            let x = -1.0 + 2.0 * (i as f32 + 0.5) / grid as f32;
            let z = -1.0 + 2.0 * (j as f32 + 0.5) / grid as f32;
            if x * x + z * z > 0.98 {
                continue; // outside the stone
            }
            let beam = Ray::new(Vec3::new(x, 5.0, z), Vec3::new(0.0, -1.0, 0.0));
            let (up, _down) = follow(&mesh, ior, beam, 1.0, 0);
            total_up += up;
            beams += 1.0;
        }
    }
    total_up / beams
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ideal_cut_beats_a_deep_cut() {
        assert!(light_return(40.75) > light_return(47.0));
    }
}
