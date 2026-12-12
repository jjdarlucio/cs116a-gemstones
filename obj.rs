// Save and load .obj mesh files (Meshes lecture). Rebuilt from Stage 3.
// We save every gem cut so it can be opened in Blender to check it.
use glam::Vec3;
use std::fs;

use crate::material::Material;
use crate::polymesh::PolyMesh;

// "v x y z" for each point, "f a b c" for each triangle (.obj counts from 1).
pub fn save_obj(mesh: &PolyMesh, path: &str) {
    let mut text = String::new();
    for v in &mesh.vertices {
        text += &format!("v {} {} {}\n", v.x, v.y, v.z);
    }
    for [a, b, c] in &mesh.triangles {
        text += &format!("f {} {} {}\n", a + 1, b + 1, c + 1);
    }
    fs::write(path, text).expect("Could not write the .obj file");
}

// Read "v" and "f" lines. Faces with more than 3 corners become a fan of triangles.
pub fn load_obj(path: &str, material: Material) -> PolyMesh {
    let text = fs::read_to_string(path).expect("Could not read the .obj file");
    let mut mesh = PolyMesh::new(material);
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() == 0 {
            continue;
        }
        if words[0] == "v" {
            let x: f32 = words[1].parse().unwrap();
            let y: f32 = words[2].parse().unwrap();
            let z: f32 = words[3].parse().unwrap();
            mesh.add_vertex(Vec3::new(x, y, z));
        } else if words[0] == "f" {
            let mut corners = Vec::new();
            for word in &words[1..] {
                // "5/2/7" -> 5. Then subtract 1 because .obj starts at 1.
                let first = word.split('/').next().unwrap();
                let index: usize = first.parse().unwrap();
                corners.push(index - 1);
            }
            for i in 1..corners.len() - 1 {
                mesh.add_triangle(corners[0], corners[i], corners[i + 1]);
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cuts::round_brilliant;

    #[test]
    fn save_then_load() {
        let mesh = round_brilliant(34.5, 40.75, 0.53, Material::new(Vec3::ONE, Vec3::ZERO, 1.0));
        let path = std::env::temp_dir().join("test_gem.obj");
        let path = path.to_str().unwrap();
        save_obj(&mesh, path);
        let loaded = load_obj(path, Material::new(Vec3::ONE, Vec3::ZERO, 1.0));
        assert_eq!(loaded.vertices.len(), mesh.vertices.len());
        assert_eq!(loaded.triangles, mesh.triangles);
    }
}
