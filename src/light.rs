use glam::Vec3;

// Stores a point light's world-space position and RGB intensity.
// New for the final project: a light can also be a SPOTLIGHT, which only
// shines inside a cone (like a flashlight). spot_angle = 0 means a normal
// point light that shines everywhere, same as Stage 4.
pub struct PointLight {
    pub position: Vec3,
    // Per-channel light strength; equal values produce white light.
    pub intensity: Vec3,
    // Which way the spotlight points (only used when spot_angle > 0).
    pub spot_direction: Vec3,
    // Half the width of the cone, in degrees. 0 = not a spotlight.
    pub spot_angle: f32,
}

impl PointLight {
    // A normal point light, like Stage 4.
    pub fn new(position: Vec3, intensity: Vec3) -> Self {
        Self { position, intensity, spot_direction: Vec3::ZERO, spot_angle: 0.0 }
    }

    // A spotlight at `position`, pointing at `target`.
    pub fn spot(position: Vec3, target: Vec3, intensity: Vec3, angle_deg: f32) -> Self {
        Self {
            position,
            intensity,
            spot_direction: (target - position).normalize(),
            spot_angle: angle_deg,
        }
    }

    // How much light reaches point p.
    pub fn brightness_at(&self, p: Vec3) -> Vec3 {
        if self.spot_angle == 0.0 {
            return self.intensity;
        }
        // Angle between the spotlight's direction and the direction to p.
        let to_p = (p - self.position).normalize();
        let angle = to_p.dot(self.spot_direction).clamp(-1.0, 1.0).acos().to_degrees();
        if angle > self.spot_angle {
            return Vec3::ZERO; // outside the cone
        }
        // Fade out over the outer 30% of the cone so the edge is soft.
        let fade_start = self.spot_angle * 0.7;
        if angle < fade_start {
            return self.intensity;
        }
        let fade = 1.0 - (angle - fade_start) / (self.spot_angle - fade_start);
        self.intensity * fade
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spotlight_only_lights_inside_its_cone() {
        let light = PointLight::spot(Vec3::new(0.0, 5.0, 0.0), Vec3::ZERO, Vec3::ONE, 20.0);
        // Straight below: full brightness.
        assert_eq!(light.brightness_at(Vec3::ZERO), Vec3::ONE);
        // 45 degrees off to the side: outside the 20 degree cone.
        assert_eq!(light.brightness_at(Vec3::new(5.0, 0.0, 0.0)), Vec3::ZERO);
    }

    #[test]
    fn point_light_shines_everywhere() {
        let light = PointLight::new(Vec3::new(0.0, 5.0, 0.0), Vec3::ONE);
        assert_eq!(light.brightness_at(Vec3::new(100.0, 0.0, 0.0)), Vec3::ONE);
    }
}
