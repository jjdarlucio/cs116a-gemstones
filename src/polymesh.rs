use glam::Vec3;

use crate::bvh::{self, Node};
use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{Hit, Transform};

pub struct PolyMesh {
    // Every corner point.
    pub vertices: Vec<Vec3>,
    // Each triangle is 3 indices into vertices.
    pub triangles: Vec<[usize; 3]>,
    pub material: Material,
    pub transform: Transform,
    // The box tree. None means "test every triangle".
    pub bvh: Option<Node>,
}

// Returns the t of the hit, or None.
pub fn hit_triangle(a: Vec3, b: Vec3, c: Vec3, ray: &Ray, t_min: f32, t_max: f32) -> Option<f32> {
    let e = ray.origin();
    let d = ray.direction();
    let e1 = b - a;
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p);
    // det near 0: the ray is parallel to the triangle, or the triangle has no area (degenerate). No hit either way.
    if det.abs() < 0.0000001 {
        return None;
    }
    let inv = 1.0 / det;
    let s = e - a;
    let beta = s.dot(p) * inv;
    if beta < 0.0 || beta > 1.0 {
        return None;
    }
    let q = s.cross(e1);
    let gamma = d.dot(q) * inv;
    if gamma < 0.0 || beta + gamma > 1.0 {
        return None;
    }
    let t = e2.dot(q) * inv;
    if t < t_min || t > t_max {
        return None;
    }
    Some(t)
}

impl PolyMesh {
    pub fn new(material: Material) -> Self {
        Self {
            vertices: Vec::new(),
            triangles: Vec::new(),
            material,
            transform: Transform::new(),
            bvh: None,
        }
    }

    // Add a point and return its index.
    pub fn add_vertex(&mut self, p: Vec3) -> usize {
        self.vertices.push(p);
        self.vertices.len() - 1
    }

    pub fn add_triangle(&mut self, a: usize, b: usize, c: usize) {
        self.triangles.push([a, b, c]);
    }

    // A flat 4-sided face is just two triangles.
    pub fn add_quad(&mut self, a: usize, b: usize, c: usize, d: usize) {
        self.add_triangle(a, b, c);
        self.add_triangle(a, c, d);
    }

    // The face normal: cross product of two edges (Meshes lecture).
    pub fn face_normal(&self, i: usize) -> Vec3 {
        let [a, b, c] = self.triangles[i];
        let edge1 = self.vertices[b] - self.vertices[a];
        let edge2 = self.vertices[c] - self.vertices[a];
        edge1.cross(edge2).normalize()
    }

    // The middle point of all the vertices.
    fn center(&self) -> Vec3 {
        let mut sum = Vec3::ZERO;
        for v in &self.vertices {
            sum += *v;
        }
        sum / self.vertices.len() as f32
    }

    // Make every triangle face outward. 
    pub fn face_outward(&mut self) {
        let center = self.center();
        for i in 0..self.triangles.len() {
            let [a, b, c] = self.triangles[i];
            let middle = (self.vertices[a] + self.vertices[b] + self.vertices[c]) / 3.0;
            if self.face_normal(i).dot(middle - center) < 0.0 {
                // Swapping two corners flips the triangle around.
                self.triangles[i] = [a, c, b];
            }
        }
    }

    // The volume inside the mesh. Each triangle makes a little pyramid with
    // the origin; adding them up gives the volume. If the faces point INWARD the answer comes out negative.
    pub fn volume(&self) -> f32 {
        let mut total = 0.0;
        for [a, b, c] in &self.triangles {
            let (a, b, c) = (self.vertices[*a], self.vertices[*b], self.vertices[*c]);
            total += a.dot(b.cross(c)) / 6.0;
        }
        total
    }

    // If the volume is negative, every face points in, so flip every triangle.
    pub fn fix_winding(&mut self) {
        if self.volume() < 0.0 {
            for i in 0..self.triangles.len() {
                let [a, b, c] = self.triangles[i];
                self.triangles[i] = [a, c, b];
            }
        }
    }

    // Remove triangles that have no area (degenerate triangles).
    pub fn remove_degenerate(&mut self) {
        let mut good = Vec::new();
        for i in 0..self.triangles.len() {
            let [a, b, c] = self.triangles[i];
            let area = (self.vertices[b] - self.vertices[a])
                .cross(self.vertices[c] - self.vertices[a])
                .length();
            if area > 0.0000001 {
                good.push(self.triangles[i]);
            }
        }
        self.triangles = good;
    }

    // Call once the mesh is built and placed:
    // 1. move the points by the transform (so hit() needs no matrix math),
    // 2. set the lowest point on the floor at y = 0,
    // 3. drop degenerate triangles,
    // 4. build the BVH.
    pub fn finish(&mut self, use_bvh: bool) {
        let matrix = self.transform.matrix();
        for i in 0..self.vertices.len() {
            self.vertices[i] = matrix.transform_point3(self.vertices[i]);
        }
        self.transform = Transform::new();

        let mut lowest = self.vertices[0].y;
        for v in &self.vertices {
            lowest = lowest.min(v.y);
        }
        for i in 0..self.vertices.len() {
            self.vertices[i].y -= lowest;
        }

        self.remove_degenerate();

        if use_bvh {
            self.bvh = Some(bvh::build(&self.vertices, &mut self.triangles, 0));
        }
    }

    // Find the closest triangle the ray hits.
    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut closest = None;
        match &self.bvh {
            Some(root) => {
                closest = bvh::hit(root, self, ray, t_min, t_max);
            }
            None => {
                // test every triangle and keep the nearest.
                let mut best_t = t_max;
                for i in 0..self.triangles.len() {
                    let [a, b, c] = self.triangles[i];
                    let v = &self.vertices;
                    if let Some(t) = hit_triangle(v[a], v[b], v[c], ray, t_min, best_t) {
                        best_t = t;
                        closest = Some((t, i));
                    }
                }
            }
        }

        match closest {
            Some((t, i)) => Some(Hit {
                t,
                p: ray.at(t),
                // The face normal points out of the gem.
                n: self.face_normal(i),
            }),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_hits_triangle() {
        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let t = hit_triangle(
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            &ray,
            0.001,
            100.0,
        );
        assert!((t.unwrap() - 5.0).abs() < 0.0001);
    }

    #[test]
    fn degenerate_triangle_is_never_hit() {
        // Three points on a line: no area.
        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let t = hit_triangle(Vec3::new(-1.0, 0.0, 0.0), Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), &ray, 0.001, 100.0);
        assert!(t.is_none());
    }

    #[test]
    fn remove_degenerate_drops_flat_triangles() {
        let mut mesh = PolyMesh::new(Material::new(Vec3::ONE, Vec3::ZERO, 1.0));
        let a = mesh.add_vertex(Vec3::ZERO);
        let b = mesh.add_vertex(Vec3::X);
        let c = mesh.add_vertex(Vec3::Y);
        let d = mesh.add_vertex(Vec3::X * 2.0);
        mesh.add_triangle(a, b, c); // good
        mesh.add_triangle(a, b, d); // all on one line
        mesh.remove_degenerate();
        assert_eq!(mesh.triangles.len(), 1);
    }
}
