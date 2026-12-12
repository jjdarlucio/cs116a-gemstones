// Light at a gem's surface (Refraction lecture). All vectors are unit length.
use glam::Vec3;

// Mirror direction: r = d - 2 (d . n) n
pub fn reflect(d: Vec3, n: Vec3) -> Vec3 {
    d - 2.0 * d.dot(n) * n
}

// Snell's law (Refraction lecture, slide 13).
// n faces the side d comes from. eta = n / n_t.
// Returns None when there is no refracted ray: total internal reflection.
pub fn refract(d: Vec3, n: Vec3, eta: f32) -> Option<Vec3> {
    let cos_theta = -d.dot(n);
    let k = 1.0 - eta * eta * (1.0 - cos_theta * cos_theta);
    if k < 0.0 {
        return None; // total internal reflection
    }
    Some(eta * (d + cos_theta * n) - k.sqrt() * n)
}

// Schlick's approximation: how much light reflects (slide 16).
// cos_theta is the angle on the AIR side. ior is the gem's index.
pub fn schlick(cos_theta: f32, ior: f32) -> f32 {
    let r0 = ((ior - 1.0) / (ior + 1.0)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}

// Beer-Lambert law: how much of each color is left after traveling
// `distance` inside the gem. Longer trip = darker, deeper color.
pub fn beer_lambert(absorption: Vec3, distance: f32) -> Vec3 {
    Vec3::new(
        (-absorption.x * distance).exp(),
        (-absorption.y * distance).exp(),
        (-absorption.z * distance).exp(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // A direction coming down at `deg` degrees from straight down.
    fn coming_in_at(deg: f32) -> Vec3 {
        let r = deg.to_radians();
        Vec3::new(r.sin(), -r.cos(), 0.0)
    }

    #[test]
    fn straight_down_does_not_bend() {
        let t = refract(-Vec3::Y, Vec3::Y, 1.0 / 1.5).unwrap();
        assert!((t - (-Vec3::Y)).length() < 0.00001);
    }

    #[test]
    fn snells_law_at_30_degrees() {
        // sin(phi) = sin(30) / 1.5, so phi = 19.47 degrees.
        let t = refract(coming_in_at(30.0), Vec3::Y, 1.0 / 1.5).unwrap();
        let phi = t.x.asin().to_degrees();
        assert!((phi - 19.47).abs() < 0.01);
    }

    #[test]
    fn total_internal_reflection_in_diamond() {
        // Leaving a diamond (n = 2.42) the critical angle is 24.4 degrees.
        assert!(refract(coming_in_at(30.0), Vec3::Y, 2.42).is_none());
        assert!(refract(coming_in_at(20.0), Vec3::Y, 2.42).is_some());
    }

    #[test]
    fn schlick_head_on() {
        // Glass reflects 4% head on, diamond about 17%.
        assert!((schlick(1.0, 1.5) - 0.04).abs() < 0.0001);
        assert!((schlick(1.0, 2.42) - 0.172).abs() < 0.001);
    }

    #[test]
    fn longer_trip_absorbs_more() {
        let absorption = Vec3::new(2.0, 0.5, 0.1);
        let short = beer_lambert(absorption, 0.5);
        let long = beer_lambert(absorption, 2.0);
        assert!(long.x < short.x && long.y < short.y && long.z < short.z);
    }
}
