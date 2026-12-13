use glam::Vec3;
use std::fs;
use std::time::Instant;

use crate::camera::Camera;
use crate::cuts::round_brilliant;
use crate::experiment::light_return;
use crate::film::Film;
use crate::gems::Gem;
use crate::light::PointLight;
use crate::material::Material;
use crate::obj::{load_obj, save_obj};
use crate::plane::Plane;
use crate::polymesh::PolyMesh;
use crate::render::render;
use crate::scene::Scene;
use crate::shape::Shape;

// Rays that miss everything (only seen in the gems' reflections, going up)
// get a light gray, like a bright ceiling, so the facets have something to sparkle with.
fn room() -> Scene {
    let mut scene = Scene::new(Vec3::new(0.85, 0.87, 0.92));

    let floor_material = Material::new(Vec3::new(0.55, 0.57, 0.62), Vec3::ZERO, 32.0);
    scene.shapes.push(Shape::Plane(Plane::new(floor_material)));

    // Stand a second plane up (turn it 90 degrees) to make the wall.
    let wall_material = Material::new(Vec3::new(0.65, 0.68, 0.75), Vec3::ZERO, 32.0);
    let mut wall = Plane::new(wall_material);
    wall.transform.rotation.x = 90.0_f32.to_radians();
    wall.transform.translation.z = -3.0;
    scene.shapes.push(Shape::Plane(wall));

    scene
}

// Build a gem, tilt it toward the camera, turn it, size it, and put it at (x, z).
fn place(mut mesh: PolyMesh, x: f32, z: f32, tilt_deg: f32, turn_deg: f32, size: f32) -> Shape {
    // Size, tilt and spot are all saved in the transform, then finish() applies them
    mesh.transform.scale *= size;
    mesh.transform.rotation = Vec3::new(tilt_deg.to_radians(), turn_deg.to_radians(), 0.0);
    mesh.transform.translation = Vec3::new(x, 0.0, z);
    mesh.finish(true);
    Shape::PolyMesh(mesh)
}

// Render a scene, print how long it took, and save it.
fn shoot(scene: &Scene, eye: Vec3, target: Vec3, width: u32, height: u32, quick: bool, path: &str) -> Film {
    let mut w = width;
    let mut h = height;
    if quick {
        w = width / 2;
        h = height / 2;
    }
    let mut film = Film::new(w, h);
    let camera = Camera::new(eye, target, Vec3::Y, 30.0, w as f32 / h as f32);
    let start = Instant::now();
    render(&camera, &mut film, scene, quick);
    println!("  {path}: {w}x{h} in {:.1} s", start.elapsed().as_secs_f32());
    film.save(path).expect("Could not save the image");
    film
}

// Put two images side by side with a white line between them.
fn side_by_side(left: &Film, right: &Film, path: &str) {
    let gap = 8;
    // Room for two images and a white gap between them
    let mut both = Film::new(left.width() * 2 + gap, left.height());
    for y in 0..left.height() {
        for x in 0..both.width() {
            let mut color = [255, 255, 255];
            if x < left.width() {
                color = left.get_pixel(x, y);
            } else if x >= left.width() + gap {
                color = right.get_pixel(x - left.width() - gap, y);
            }
            both.set_pixel(x, y, color);
        }
    }
    both.save(path).expect("Could not save the image");
    println!("  {path}");
}


// x position, tilt and turn for each gem in the line-up.
// (x, z, tilt, turn) for each gem. z moves it forward or back so they
// aren't all in one straight line. A negative tilt leans the top away from
// the camera, so you see the pointed bottom (the pavilion) instead.
fn lineup_place(gem: Gem) -> (f32, f32, f32, f32) {
    match gem {
        Gem::PinkDiamond => (-2.0, 0.3, 55.0, 0.0), // facing the camera
        Gem::Sapphire => (-0.7, -0.45, -60.0, 25.0), // showing its pavilion
        Gem::Emerald => (0.75, 0.35, 18.0, 40.0), // lying low, turned sideways
        Gem::Ruby => (2.1, 0.1, 8.0, -15.0), // tipped slightly toward the camera
    }
}

fn lineup() -> Scene {
    let mut scene = room();
    // Put each gem at its spot in the line-up
    for gem in Gem::all() {
        let (x, z, tilt, turn) = lineup_place(gem);
        scene.shapes.push(place(gem.mesh(), x, z, tilt, turn, 0.5));
        // Every gem brings its own style of lighting (all spotlights aimed at it).
        for light in gem.lights(Vec3::new(x, 0.0, z)) {
            scene.lights.push(light);
        }
    }
    // One soft light over everything so the room stays light between the gems.
    scene.lights.push(PointLight::new(Vec3::new(0.0, 5.0, 5.0), Vec3::splat(0.5)));
    scene
}

const LINEUP_EYE: Vec3 = Vec3::new(0.0, 1.9, 5.8);
const LINEUP_TARGET: Vec3 = Vec3::new(0.0, 0.25, 0.0);

// The hero image: all four gems, each under its own style of lighting.
pub fn hero(quick: bool) {
    println!("Hero image: four gems, four lighting styles");
    shoot(&lineup(), LINEUP_EYE, LINEUP_TARGET, 1920, 1080, quick, "images/hero.png");
}

pub fn before_after(quick: bool) {
    println!("Before (Stage 4 solid shading) / after (gem optics)");
    let mut scene = lineup();
    // Render it once with solid gems (Stage 4) and once with gem optics
    scene.settings.solid_gems = true;
    let before = shoot(&scene, LINEUP_EYE, LINEUP_TARGET, 1280, 720, quick, "images/before.png");
    scene.settings.solid_gems = false;
    let after = shoot(&scene, LINEUP_EYE, LINEUP_TARGET, 1280, 720, quick, "images/after.png");
    side_by_side(&before, &after, "images/before_after_pair.png");
}


fn same_cut() -> Scene {
    let mut scene = room();
    let gems = [Gem::Sapphire, Gem::PinkDiamond, Gem::Emerald];
    // Three gems with the same cut, each in a different position:
    // tipped to the side, facing the camera, and showing its pavilion.
    // (tilt, turn) for each one.
    let poses = [(60.0, 50.0), (75.0, 0.0), (-55.0, -30.0)];
    for i in 0..3 {
        let x = -1.3 + 1.3 * i as f32;
        let mesh = round_brilliant(34.5, 40.75, 0.53, gems[i].material());
        scene.shapes.push(place(mesh, x, 0.0, poses[i].0, poses[i].1, 0.5));
    }
    scene.lights.push(PointLight::new(Vec3::new(-2.0, 4.0, 3.0), Vec3::splat(0.7)));
    scene.lights.push(PointLight::new(Vec3::new(2.5, 3.0, 2.0), Vec3::splat(0.35)));
    scene
}

const SAME_EYE: Vec3 = Vec3::new(0.0, 1.5, 4.4);
const SAME_TARGET: Vec3 = Vec3::new(0.0, 0.3, 0.0);

pub fn compare(quick: bool) {
    println!("Same cut, three materials");
    shoot(&same_cut(), SAME_EYE, SAME_TARGET, 1600, 900, quick, "images/same_cut_three_materials.png");
}

pub fn absorption(quick: bool) {
    println!("Absorption off / on");
    let mut scene = same_cut();
    scene.settings.absorption = false;
    let off = shoot(&scene, SAME_EYE, SAME_TARGET, 1280, 720, quick, "images/absorption_off.png");
    scene.settings.absorption = true;
    let on = shoot(&scene, SAME_EYE, SAME_TARGET, 1280, 720, quick, "images/absorption_on.png");
    side_by_side(&off, &on, "images/absorption_pair.png");
}

// ---------- each gem alone, with its own lights ----------

fn portrait(gem: Gem) -> Scene {
    let mut scene = room();
    // The ruby lies almost flat; the other gems tilt toward the camera
    let mut tilt = 38.0;
    if gem == Gem::Ruby {
        tilt = 5.0;
    }
    scene.shapes.push(place(gem.mesh(), 0.0, 0.0, tilt, 15.0, 0.5));
    scene.lights = gem.lights(Vec3::ZERO);
    // A soft light for the rest of the room.
    scene.lights.push(PointLight::new(Vec3::new(0.0, 5.0, 5.0), Vec3::splat(0.5)));
    scene
}

const PORTRAIT_EYE: Vec3 = Vec3::new(0.0, 1.2, 3.0);
const PORTRAIT_TARGET: Vec3 = Vec3::new(0.0, 0.25, 0.0);

pub fn portraits(quick: bool) {
    for gem in Gem::all() {
        println!("Portrait: {} ({})", gem.name(), gem.lighting_name());
        let path = format!("images/portrait_{}.png", gem.name());
        shoot(&portrait(gem), PORTRAIT_EYE, PORTRAIT_TARGET, 1200, 900, quick, &path);
    }
}

// ---------- refraction off / on ----------

pub fn refraction(quick: bool) {
    println!("Refraction off / on");
    let mut scene = same_cut();
    // Same scene twice: once without bending, once with
    scene.settings.refraction = false;
    let off = shoot(&scene, SAME_EYE, SAME_TARGET, 1280, 720, quick, "images/refraction_off.png");
    scene.settings.refraction = true;
    let on = shoot(&scene, SAME_EYE, SAME_TARGET, 1280, 720, quick, "images/refraction_on.png");
    side_by_side(&off, &on, "images/refraction_pair.png");
}

// ---------- the bug ----------

pub fn bug(quick: bool) {
    println!("Bug / fix");
    let mut scene = portrait(Gem::PinkDiamond);
    // Render with the bug turned on, then turned off
    scene.settings.bug = true;
    let broken = shoot(&scene, PORTRAIT_EYE, PORTRAIT_TARGET, 960, 720, quick, "images/bug.png");
    scene.settings.bug = false;
    let fixed = shoot(&scene, PORTRAIT_EYE, PORTRAIT_TARGET, 960, 720, quick, "images/bug_fixed.png");
    side_by_side(&broken, &fixed, "images/bug_pair.png");
}

// ---------- the cut experiment ----------

pub fn cut_experiment(quick: bool) {
    println!("Cut experiment: light out the top vs. pavilion angle");
    let mut csv = String::from("pavilion_deg,light_out_top\n");
    let angles = [34.0, 36.0, 38.0, 40.0, 40.75, 42.0, 44.0, 46.0, 48.0];
    // Measure each pavilion angle and save it to the CSV
    for angle in angles {
        let share = light_return(angle);
        println!("  {angle:5.2} degrees: {:.1}%", share * 100.0);
        csv += &format!("{angle},{share:.4}\n");
    }
    fs::write("results/light_return.csv", csv).expect("Could not save the CSV");

    // Picture: shallow, Tolkowsky and deep diamonds, seen from above.
    let mut scene = room();
    let pavilions = [36.0, 40.75, 46.0];
    // Three clear diamonds: shallow, Tolkowsky's angle, and deep
    for i in 0..3 {
        let clear_diamond = Material::gem(Vec3::ONE, 2.417, Vec3::ZERO);
        let mesh = round_brilliant(34.5, pavilions[i], 0.53, clear_diamond);
        scene.shapes.push(place(mesh, -1.3 + 1.3 * i as f32, 0.0, 0.0, 0.0, 0.5));
    }
    scene.lights = Gem::PinkDiamond.lights(Vec3::ZERO);
    let eye = Vec3::new(0.0, 4.6, 0.4);
    shoot(&scene, eye, Vec3::new(0.0, 0.3, 0.0), 1500, 600, quick, "images/cut_experiment_36_40.75_46.png");
}

// ---------- speed test: brute force vs. BVH ----------

fn many_gems(use_bvh: bool) -> Scene {
    let mut scene = room();
    // 10 gems in two rows, mixing all four cuts
    for i in 0..10 {
        let gem = Gem::all()[i % 4];
        let mut mesh = gem.mesh();
        mesh.transform.scale *= 0.4;
        mesh.transform.rotation.x = 20.0_f32.to_radians();
        mesh.transform.translation = Vec3::new(-2.0 + (i % 5) as f32, 0.0, -0.5 + (i / 5) as f32);
        mesh.finish(use_bvh);
        scene.shapes.push(Shape::PolyMesh(mesh));
    }
    scene.lights.push(PointLight::new(Vec3::new(0.0, 4.0, 3.0), Vec3::ONE));
    scene
}

pub fn benchmark() {
    println!("Speed test (640x360, 1 ray per pixel)");
    let camera = Camera::new(Vec3::new(0.0, 2.2, 4.5), Vec3::new(0.0, 0.2, 0.0), Vec3::Y, 35.0, 640.0 / 360.0);
    let mut film = Film::new(640, 360);
    let mut report = String::from("| Setup | Time (s) |\n|---|---|\n");
    // Time the same scene without and then with the BVH
    for use_bvh in [false, true] {
        let scene = many_gems(use_bvh);
        let start = Instant::now();
        render(&camera, &mut film, &scene, true);
        let seconds = start.elapsed().as_secs_f32();
        let name = if use_bvh { "BVH" } else { "Brute force" };
        println!("  {name}: {seconds:.2} s");
        report += &format!("| {name} | {seconds:.2} |\n");
    }
    // Count the triangles for the report.
    let mut triangles = 0;
    // Count all the triangles for the report
    for shape in &many_gems(false).shapes {
        if let Shape::PolyMesh(mesh) = shape {
            triangles += mesh.triangles.len();
        }
    }
    let cores = std::thread::available_parallelism().unwrap().get();
    report += &format!("\n10 gems ({triangles} triangles), 640x360, 1 ray per pixel, max 12 bounces, {cores} threads.\nComputer: (write yours here)\n");
    fs::write("results/benchmark.md", report).expect("Could not save the report");
}

// ---------- save the cuts as .obj files ----------

pub fn export() {
    println!("Saving the cuts to assets/");
    // Save each gem's mesh to an .obj file
    for gem in Gem::all() {
        let mut mesh = gem.mesh();
        mesh.finish(false);
        let path = format!("assets/{}.obj", gem.name());
        save_obj(&mesh, &path);
        // Read it back to check it saved correctly.
        let check = load_obj(&path, gem.material());
        println!("  {path}: {} triangles (read back {})", mesh.triangles.len(), check.triangles.len());
    }
}
