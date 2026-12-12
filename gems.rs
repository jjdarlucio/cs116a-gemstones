// The four gems. Each one has its own cut, its own color, and its own lights.
use glam::Vec3;

use crate::cuts;
use crate::light::PointLight;
use crate::material::Material;
use crate::polymesh::PolyMesh;

#[derive(Clone, Copy, PartialEq)]
pub enum Gem {
    PinkDiamond,
    Sapphire,
    Emerald,
    Ruby,
}

impl Gem {
    pub fn all() -> [Gem; 4] {
        [Gem::PinkDiamond, Gem::Sapphire, Gem::Emerald, Gem::Ruby]
    }

    pub fn name(&self) -> &str {
        match self {
            Gem::PinkDiamond => "pink_diamond",
            Gem::Sapphire => "sapphire",
            Gem::Emerald => "emerald",
            Gem::Ruby => "ruby",
        }
    }

    // IOR values are the standard ones: diamond 2.417, sapphire and ruby 1.77,
    // emerald 1.577. Absorption: a big number means that color is soaked up fast.
    pub fn material(&self) -> Material {
        match self {
            // soaks up some green: pink
            Gem::PinkDiamond => Material::gem(Vec3::new(0.95, 0.6, 0.75), 2.417, Vec3::new(0.02, 0.3, 0.12)),
            // soaks up red and green: blue
            Gem::Sapphire => Material::gem(Vec3::new(0.1, 0.2, 0.75), 1.77, Vec3::new(1.8, 1.0, 0.1)),
            // soaks up red and blue: green
            Gem::Emerald => Material::gem(Vec3::new(0.1, 0.6, 0.25), 1.577, Vec3::new(1.6, 0.1, 0.9)),
            // soaks up green and blue: red
            Gem::Ruby => Material::gem(Vec3::new(0.75, 0.05, 0.1), 1.77, Vec3::new(0.03, 1.0, 0.75)),
        }
    }

    // Build this gem's cut.
    pub fn mesh(&self) -> PolyMesh {
        match self {
            Gem::PinkDiamond => cuts::heart_cut(self.material()),
            Gem::Sapphire => cuts::round_brilliant(34.5, 40.75, 0.53, self.material()),
            Gem::Emerald => cuts::emerald_cut(self.material()),
            Gem::Ruby => cuts::cabochon(self.material()),
        }
    }

    // Each gem gets its own style of lighting. `at` is where the gem sits.
    // They are all spotlights aimed at the gem, so in the line-up each
    // gem's lights stay on that gem instead of lighting its neighbors.
    pub fn lights(&self, at: Vec3) -> Vec<PointLight> {
        let mut lights = Vec::new();
        match self {
            // RING LIGHT: 8 small white spotlights in a circle above the stone,
            // like a jeweler's ring light. Many lights = many sparkles.
            Gem::PinkDiamond => {
                for i in 0..8 {
                    let angle = i as f32 / 8.0 * 2.0 * std::f32::consts::PI;
                    let position = at + Vec3::new(1.2 * angle.cos(), 3.0, 1.2 * angle.sin());
                    lights.push(PointLight::spot(position, at, Vec3::splat(0.2), 14.0));
                }
            }
            // BACKLIGHT: a blue-white light from behind shines through the
            // stone toward the camera, plus a softer light from the front.
            Gem::Sapphire => {
                lights.push(PointLight::spot(at + Vec3::new(0.0, 2.5, -2.5), at, Vec3::new(0.9, 1.0, 1.4), 16.0));
                lights.push(PointLight::spot(at + Vec3::new(-1.0, 3.0, 2.5), at, Vec3::splat(0.4), 14.0));
            }
            // WARM + COOL: an orange light on the left and a blue light on the right.
            Gem::Emerald => {
                lights.push(PointLight::spot(at + Vec3::new(-2.5, 3.0, 1.5), at, Vec3::new(1.1, 0.85, 0.55), 14.0));
                lights.push(PointLight::spot(at + Vec3::new(2.5, 2.5, 1.5), at, Vec3::new(0.5, 0.7, 1.0), 14.0));
            }
            // SPOTLIGHT: one narrow, bright, warm beam straight down.
            Gem::Ruby => {
                lights.push(PointLight::spot(at + Vec3::new(0.2, 3.5, 0.6), at, Vec3::new(1.5, 1.25, 1.0), 10.0));
            }
        }
        lights
    }

    pub fn lighting_name(&self) -> &str {
        match self {
            Gem::PinkDiamond => "ring light",
            Gem::Sapphire => "cool backlight",
            Gem::Emerald => "warm and cool lights",
            Gem::Ruby => "spotlight",
        }
    }
}
