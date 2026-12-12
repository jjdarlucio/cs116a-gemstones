// CS 116A Final Project: Gemstones
// Joshua Darlucio
//
// Run:  cargo run --release -- <mode>
// Modes: hero, before-after, compare, absorption, refraction, portraits, bug, cuts,
//        benchmark, export, all
// Add --quick for a fast half-size preview.
mod bvh;
mod camera;
mod cuts;
mod experiment;
mod film;
mod gems;
mod light;
mod material;
mod obj;
mod optics;
mod plane;
mod polymesh;
mod ray;
mod render;
mod scene;
mod scenes;
mod shape;

use std::fs;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut mode = "hero";
    if args.len() > 1 {
        mode = &args[1];
    }
    let quick = args.contains(&String::from("--quick"));

    fs::create_dir_all("images").unwrap();
    fs::create_dir_all("results").unwrap();
    fs::create_dir_all("assets").unwrap();

    if mode == "hero" {
        scenes::hero(quick);
    } else if mode == "before-after" {
        scenes::before_after(quick);
    } else if mode == "compare" {
        scenes::compare(quick);
    } else if mode == "absorption" {
        scenes::absorption(quick);
    } else if mode == "refraction" {
        scenes::refraction(quick);
    } else if mode == "portraits" {
        scenes::portraits(quick);
    } else if mode == "bug" {
        scenes::bug(quick);
    } else if mode == "cuts" {
        scenes::cut_experiment(quick);
    } else if mode == "benchmark" {
        scenes::benchmark();
    } else if mode == "export" {
        scenes::export();
    } else if mode == "all" {
        scenes::export();
        scenes::hero(quick);
        scenes::before_after(quick);
        scenes::compare(quick);
        scenes::absorption(quick);
        scenes::refraction(quick);
        scenes::portraits(quick);
        scenes::bug(quick);
        scenes::cut_experiment(quick);
        scenes::benchmark();
    } else {
        println!("Unknown mode: {mode}");
    }
}
