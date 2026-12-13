// Bounding volume hierarchy: boxes inside boxes
// If a ray misses a box, it skips every triangle inside that box.
use glam::Vec3;

use crate::polymesh::{hit_triangle, PolyMesh};
use crate::ray::Ray;

// A box lined up with the x, y and z axes.
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    // The slab test 
    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        // 1 / direction, so I can multiply instead of divide
        let inv_d = Vec3::ONE / ray.direction();
        // t where the ray crosses the min and max side of the box on each axis
        let t0 = (self.min - ray.origin()) * inv_d;
        let t1 = (self.max - ray.origin()) * inv_d;
        let enter = t0.min(t1).max_element(); // largest of the 3 entries
        let exit = t0.max(t1).min_element(); // smallest of the 3 exits
        enter.max(t_min) <= exit.min(t_max)
    }
}

// A leaf holds a few triangles. An inner node holds two smaller boxes.
pub enum Node {
    Leaf { bounds: Aabb, first: usize, count: usize },
    Inner { bounds: Aabb, left: Box<Node>, right: Box<Node> },
}

// The box around a list of triangles, made a tiny bit bigger so a flat
// triangle never gets a box with zero thickness.
fn bounds_of(vertices: &[Vec3], triangles: &[[usize; 3]]) -> Aabb {
    // Start with an "empty" box and grow it around every corner point
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for tri in triangles {
        for &i in tri {
            min = min.min(vertices[i]);
            max = max.max(vertices[i]);
        }
    }
    let pad = Vec3::splat(0.0001);
    Aabb { min: min - pad, max: max + pad }
}

fn middle_of(vertices: &[Vec3], tri: &[usize; 3]) -> Vec3 {
    (vertices[tri[0]] + vertices[tri[1]] + vertices[tri[2]]) / 3.0
}

// Build the tree with a median split 
// `first` is where this slice starts in the full triangle list.
pub fn build(vertices: &[Vec3], triangles: &mut [[usize; 3]], first: usize) -> Node {
    let bounds = bounds_of(vertices, triangles);
    // 4 or fewer triangles: stop splitting and make a leaf
    if triangles.len() <= 4 {
        return Node::Leaf { bounds, first, count: triangles.len() };
    }
    // Pick the longest side of the box.
    let size = bounds.max - bounds.min;
    // 0 = x, 1 = y, 2 = z
    let mut axis = 0;
    if size.y > size.x && size.y > size.z {
        axis = 1;
    } else if size.z > size.x && size.z > size.y {
        axis = 2;
    }
    // Sort along that side, then split the list in half.
    triangles.sort_by(|a, b| {
        // Compare the middles of two triangles along the chosen axis
        let ma = middle_of(vertices, a)[axis];
        let mb = middle_of(vertices, b)[axis];
        ma.partial_cmp(&mb).unwrap()
    });
    // First half goes left, second half goes right
    let half = triangles.len() / 2;
    let (left, right) = triangles.split_at_mut(half);
    Node::Inner {
        bounds,
        left: Box::new(build(vertices, left, first)),
        right: Box::new(build(vertices, right, first + half)),
    }
}

// The closest triangle hit inside this node: (t, beta, gamma, triangle index).
pub fn hit(node: &Node, mesh: &PolyMesh, ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, f32, f32, usize)> {
    match node {
        Node::Leaf { bounds, first, count } => {
            // Missed the box, so skip every triangle in it
            if !bounds.hit(ray, t_min, t_max) {
                return None;
            }
            let mut best = None;
            let mut best_t = t_max;
            // Only test the triangles that belong to this leaf
            for i in *first..*first + *count {
                let [a, b, c] = mesh.triangles[i];
                let v = &mesh.vertices;
                if let Some((t, beta, gamma)) = hit_triangle(v[a], v[b], v[c], ray, t_min, best_t) {
                    best_t = t;
                    best = Some((t, beta, gamma, i));
                }
            }
            best
        }
        Node::Inner { bounds, left, right } => {
            if !bounds.hit(ray, t_min, t_max) {
                return None;
            }
            // Check both halves. A hit on the left shrinks the search on the right.
            let left_hit = hit(left, mesh, ray, t_min, t_max);
            // If the left side hit something, the right side only has to beat that t
            let mut new_max = t_max;
            if let Some((t, _, _, _)) = left_hit {
                new_max = t;
            }
            let right_hit = hit(right, mesh, ray, t_min, new_max);
            if right_hit.is_some() {
                right_hit
            } else {
                left_hit
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slab_test() {
        let b = Aabb { min: Vec3::splat(-1.0), max: Vec3::splat(1.0) };
        let toward = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let beside = Ray::new(Vec3::new(3.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(b.hit(&toward, 0.0, 100.0));
        assert!(!b.hit(&beside, 0.0, 100.0));
    }
}
