// Builds the four gem cuts as triangle meshes.
// Every cut sits on the y axis: the widest ring (the girdle) is at y = 0,
// the flat top (the table) faces up, and the girdle radius is 1.
use glam::Vec3;
use std::f32::consts::PI;

use crate::material::Material;
use crate::polymesh::PolyMesh;

// A point `radius` away from the y axis, at `angle` (radians) around it, at height y.
fn point_around(angle: f32, radius: f32, y: f32) -> Vec3 {
    Vec3::new(radius * angle.cos(), y, radius * angle.sin())
}

// ---------------- round brilliant ----------------
//
// Crown (top):    table, 8 star facets, 8 kite facets, 16 upper girdle facets
// Pavilion (bottom): 8 main facets, 16 lower girdle facets
// Plus a thin girdle band around the edge.
pub fn round_brilliant(crown_deg: f32, pavilion_deg: f32, table: f32, material: Material) -> PolyMesh {
    let mut mesh = PolyMesh::new(material);
    // tan of each angle tells how much a facet rises (or drops) per unit
    let tan_crown = crown_deg.to_radians().tan();
    let tan_pavilion = pavilion_deg.to_radians().tan();
    let girdle = 0.01; // half the girdle's thickness
    let step = PI / 8.0; // 22.5 degrees
    let table_y = girdle + (1.0 - table) * tan_crown;
    let culet_y = -(girdle + tan_pavilion); // the bottom point

    // Where the star points and lower points go (in from the edge).
    let star_r = 0.76;
    let lower_r = 0.25;
    // Each point is placed so it sits exactly on the kite facet
    // planes next to it. cos(step) is how far along the kite direction it is.
    let star_y = girdle + (1.0 - star_r * step.cos()) * tan_crown;
    let lower_y = -(girdle + (1.0 - lower_r * step.cos()) * tan_pavilion);

    // 16 points around the top and bottom of the girdle.
    let mut girdle_top = Vec::new();
    let mut girdle_bottom = Vec::new();
    // 16 points around the girdle, one every 22.5 degrees
    for j in 0..16 {
        let angle = j as f32 * step;
        girdle_top.push(mesh.add_vertex(point_around(angle, 1.0, girdle)));
        girdle_bottom.push(mesh.add_vertex(point_around(angle, 1.0, -girdle)));
    }

    // 8 table corners, 8 star points, 8 lower points.
    let mut corner = Vec::new();
    let mut star = Vec::new();
    let mut lower = Vec::new();
    // 8 of each, one per kite facet direction
    for k in 0..8 {
        let angle = k as f32 * 2.0 * step;
        corner.push(mesh.add_vertex(point_around(angle, table, table_y)));
        star.push(mesh.add_vertex(point_around(angle + step, star_r, star_y)));
        lower.push(mesh.add_vertex(point_around(angle + step, lower_r, lower_y)));
    }
    // Middle of the table (for the fan) and the bottom point (the culet)
    let table_center = mesh.add_vertex(Vec3::new(0.0, table_y, 0.0));
    let culet = mesh.add_vertex(Vec3::new(0.0, culet_y, 0.0));

    // Go around the gem 8 times and add the facets for each direction
    for k in 0..8 {
        // next and prev wrap around (after 7 comes 0)
        let next = (k + 1) % 8;
        let prev = (k + 7) % 8;
        let g = 2 * k;
        let g_mid = 2 * k + 1;
        let g_next = (2 * k + 2) % 16;

        // Crown
        mesh.add_triangle(table_center, corner[k], corner[next]); // table
        mesh.add_triangle(corner[k], corner[next], star[k]); // star
        mesh.add_quad(corner[k], star[prev], girdle_top[g], star[k]); // kite
        mesh.add_triangle(girdle_top[g], girdle_top[g_mid], star[k]); // upper girdle
        mesh.add_triangle(girdle_top[g_mid], girdle_top[g_next], star[k]); // upper girdle

        // Pavilion
        mesh.add_quad(culet, lower[prev], girdle_bottom[g], lower[k]); // main
        mesh.add_triangle(girdle_bottom[g], girdle_bottom[g_mid], lower[k]); // lower girdle
        mesh.add_triangle(girdle_bottom[g_mid], girdle_bottom[g_next], lower[k]); // lower girdle
    }

    // The girdle band.
    for j in 0..16 {
        // % 16 wraps the last point back to the first
        let n = (j + 1) % 16;
        mesh.add_quad(girdle_top[j], girdle_top[n], girdle_bottom[n], girdle_bottom[j]);
    }

    // Make sure every triangle points out of the gem
    mesh.face_outward();
    mesh
}

// ---------------- cuts from an outline ----------------
//
// The size and height of each ring, from the table at the top to the bottom.
// Crown: 3 steps up from the girdle. Pavilion: 4 steps down to a point.
const STEP_RINGS: [(f32, f32); 9] = [
    (0.70, 0.25), // table
    (0.80, 0.19),
    (0.90, 0.11),
    (1.00, 0.01), // girdle top
    (1.00, -0.01), // girdle bottom
    (0.75, -0.35),
    (0.50, -0.58),
    (0.28, -0.73),
    (0.08, -0.84), // bottom
];

// Build a step cut from an outline (points in the x-z plane, centered on 0).
pub fn outline_cut(outline: &Vec<Vec3>, material: Material) -> PolyMesh {
    let mut mesh = PolyMesh::new(material);
    let count = outline.len();

    // Add every ring's points and remember their indices.
    let mut rings: Vec<Vec<usize>> = Vec::new();
    // Make one smaller copy of the outline for each step
    for (size, y) in STEP_RINGS {
        let mut ring = Vec::new();
        for p in outline {
            ring.push(mesh.add_vertex(Vec3::new(p.x * size, y, p.z * size)));
        }
        rings.push(ring);
    }

    // Join each ring to the one below it.
    for r in 0..rings.len() - 1 {
        // % count wraps the last point back to the first
        for i in 0..count {
            let n = (i + 1) % count;
            mesh.add_quad(rings[r][i], rings[r][n], rings[r + 1][n], rings[r + 1][i]);
        }
    }

    // Close the top and the bottom with fans.
    let top_center = mesh.add_vertex(Vec3::new(0.0, STEP_RINGS[0].1, 0.0));
    let bottom_center = mesh.add_vertex(Vec3::new(0.0, STEP_RINGS[8].1, 0.0));
    // Index of the bottom ring
    let last = rings.len() - 1;
    for i in 0..count {
        let n = (i + 1) % count;
        mesh.add_triangle(top_center, rings[0][n], rings[0][i]);
        mesh.add_triangle(bottom_center, rings[last][i], rings[last][n]);
    }

    // The heart is not convex, so face_outward() would not
    // work. The triangles above all go around the same way, so we only
    // need to check if they ALL point in or ALL point out.
    mesh.fix_winding();
    mesh
}

// Emerald cut: a rectangle with the corners cut off.
pub fn emerald_cut(material: Material) -> PolyMesh {
    let a = 1.0; // half the length
    let b = 0.72; // half the width
    let c = 0.18; // how much each corner is cut off
    let outline = vec![
        Vec3::new(a, 0.0, b - c),
        Vec3::new(a - c, 0.0, b),
        Vec3::new(-a + c, 0.0, b),
        Vec3::new(-a, 0.0, b - c),
        Vec3::new(-a, 0.0, -b + c),
        Vec3::new(-a + c, 0.0, -b),
        Vec3::new(a - c, 0.0, -b),
        Vec3::new(a, 0.0, -b + c),
    ];
    outline_cut(&outline, material)
}

// Heart cut. The outline comes from the classic heart curve:
// x = 16 sin^3(t),  y = 13 cos(t) - 5 cos(2t) - 2 cos(3t) - cos(4t)
// The point of the heart faces +z (toward the camera).
pub fn heart_cut(material: Material) -> PolyMesh {
    let mut outline = Vec::new();
    let samples = 32;
    // Go around the heart curve and save 32 points
    for i in 0..samples {
        let t = i as f32 / samples as f32 * 2.0 * PI;
        let x = 16.0 * t.sin().powi(3);
        let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
        // The curve's y becomes -z, so the point of the heart faces the camera
        outline.push(Vec3::new(x, 0.0, -y));
    }
    center_and_size(&mut outline);
    outline_cut(&outline, material)
}

// Move the outline so its middle is at 0, then size it so the farthest point is 1 away.
fn center_and_size(outline: &mut Vec<Vec3>) {
    // Average of all the points = the middle
    let mut middle = Vec3::ZERO;
    for p in outline.iter() {
        middle += *p;
    }
    middle /= outline.len() as f32;
    // Farthest point from the middle, so I can scale it to 1
    let mut farthest = 0.0f32;
    for p in outline.iter() {
        farthest = farthest.max((*p - middle).length());
    }
    for p in outline.iter_mut() {
        *p = (*p - middle) / farthest;
    }
}

// ---------------- cabochon ----------------
// (64 slices around, 24 rings from top to bottom).
// Unlike the cut gems, a cabochon is supposed to look smooth, so every
// point also gets a normal and the renderer blends them.
pub fn cabochon(material: Material) -> PolyMesh {
    let mut mesh = PolyMesh::new(material);
    let length = 1.0; // half length (x)
    let width = 0.75; // half width (z)
    let height = 0.62;
    let slices = 64;
    let rings = 24;

    // The normal of a squashed sphere at point p is (x/a^2, y/h^2, z/b^2).
    let dome_normal = |p: Vec3| {
        Vec3::new(p.x / (length * length), p.y / (height * height), p.z / (width * width)).normalize()
    };

    // The very top point of the dome
    let top = mesh.add_vertex(Vec3::new(0.0, height, 0.0));
    mesh.normals.push(Vec3::Y);
    let mut ring_ids: Vec<Vec<usize>> = Vec::new();
    for r in 1..=rings {
        // phi goes from the top (0) to the edge (90 degrees).
        let phi = r as f32 / rings as f32 * PI / 2.0;
        let mut ring = Vec::new();
        for s in 0..slices {
            // theta goes around the dome, phi goes from the top down to the edge
            let theta = s as f32 / slices as f32 * 2.0 * PI;
            let p = Vec3::new(
                length * phi.sin() * theta.cos(),
                height * phi.cos(),
                width * phi.sin() * theta.sin(),
            );
            ring.push(mesh.add_vertex(p));
            mesh.normals.push(dome_normal(p));
        }
        ring_ids.push(ring);
    }

    // The flat bottom needs its own copy of the edge points, because the
    // edge is a sharp corner: the dome side and the bottom face different ways.
    let bottom_center = mesh.add_vertex(Vec3::ZERO);
    mesh.normals.push(-Vec3::Y);
    let mut bottom_ring = Vec::new();
    for s in 0..slices {
        let p = mesh.vertices[ring_ids[rings - 1][s]];
        bottom_ring.push(mesh.add_vertex(p));
        mesh.normals.push(-Vec3::Y);
    }

    // Connect each slice: the top cap, the rings, then the flat bottom
    for s in 0..slices {
        let n = (s + 1) % slices;
        mesh.add_triangle(top, ring_ids[0][s], ring_ids[0][n]);
        for r in 0..rings - 1 {
            mesh.add_quad(ring_ids[r][s], ring_ids[r + 1][s], ring_ids[r + 1][n], ring_ids[r][n]);
        }
        // The flat bottom.
        mesh.add_triangle(bottom_center, bottom_ring[n], bottom_ring[s]);
    }

    mesh.face_outward();
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain() -> Material {
        Material::new(Vec3::ONE, Vec3::ZERO, 1.0)
    }

    #[test]
    fn brilliant_has_112_triangles() {
        let mesh = round_brilliant(34.5, 40.75, 0.53, plain());
        assert_eq!(mesh.triangles.len(), 112);
    }

    #[test]
    fn brilliant_depth_matches_pavilion_angle() {
        let mesh = round_brilliant(34.5, 40.75, 0.53, plain());
        let mut lowest = 0.0f32;
        for v in &mesh.vertices {
            lowest = lowest.min(v.y);
        }
        assert!((-lowest - (40.75f32.to_radians().tan() + 0.01)).abs() < 0.001);
    }

    #[test]
    fn all_faces_point_out() {
        // Only the convex cuts: for those, "out" means away from the middle.
        let meshes = [round_brilliant(34.5, 40.75, 0.53, plain()), emerald_cut(plain()), cabochon(plain())];
        for mesh in meshes {
            let mut center = Vec3::ZERO;
            for v in &mesh.vertices {
                center += *v;
            }
            center /= mesh.vertices.len() as f32;
            for i in 0..mesh.triangles.len() {
                let [a, b, c] = mesh.triangles[i];
                let middle = (mesh.vertices[a] + mesh.vertices[b] + mesh.vertices[c]) / 3.0;
                assert!(mesh.face_normal(i).dot(middle - center) > 0.0);
            }
        }
    }

    #[test]
    fn heart_has_positive_volume() {
        // Positive volume means every face points out (see fix_winding).
        assert!(heart_cut(plain()).volume() > 0.0);
    }
}
