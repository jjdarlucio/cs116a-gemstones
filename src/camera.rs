// A pinhole camera maps normalized view-plane coordinates to world-space rays.
use crate::ray::Ray;
use glam::Vec3;

// Stores the camera position and viewing axes used to generate rays.
pub struct Camera {
    // Camera position in world space; camera rays start here.
    origin: Vec3,

    // Unit vector pointing backward, opposite the viewing direction.
    w: Vec3,

    // Unit vector pointing toward the camera's right.
    u: Vec3,

    // Unit vector pointing toward the camera's true up direction.
    v: Vec3,

    // View-plane height when the plane is 1 unit from the eye.
    viewport_height: f32,

    // View-plane width, calculated from its height and the image aspect ratio.
    viewport_width: f32,
}

impl Camera {
    // Create the camera's right, up, and backward axes and view-plane dimensions.
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32) -> Self {
        // The field of view controls how much of the scene fits vertically.
        let theta = vfov_deg.to_radians();
        // Calculate the full view-plane height at a distance of 1.
        let viewport_height = 2.0 * (theta / 2.0).tan();
        // Aspect is image width / image height; it scales the horizontal extent.
        let viewport_width = aspect * viewport_height;
        // Point from the target toward the eye, then make the length 1.
        let w = (eye - target).normalize();

        // Cross upward with backward to find the camera's right direction.
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        Self {
            origin: eye,
            w,
            u,
            v,
            viewport_height,
            viewport_width,
        }
    }
    // s moves left to right; t moves bottom to top, both from 0 to 1.
    fn view_plane_point(&self, s: f32, t: f32) -> Vec3 {
        // w points backward, so subtracting it moves one unit forward.
        let center = self.origin - self.w;

        // Subtract 0.5 to put the center at zero and the edges 
        let horizontal_offset = (s - 0.5) * self.viewport_width;
        let vertical_offset = (t - 0.5) * self.viewport_height;

        // Convert horizontal and vertical offsets into world-space displacements.
        center + horizontal_offset * self.u + vertical_offset * self.v
    }
    // Create a ray from the eye through the chosen view-plane point.
    pub fn ray(&self, s: f32, t: f32) -> Ray {
        let point = self.view_plane_point(s, t);
        // Sphere intersection accounts for the direction's squared length.
        let direction = point - self.origin;

        Ray::new(self.origin, direction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_basis_faces_negative_z() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::ZERO,
            Vec3::Y,
            60.0,
            1024.0 / 768.0,
        );

        // This camera should align with the world coordinate axes.
        let tolerance = 0.00001;
        assert!((camera.origin - Vec3::new(0.0, 0.0, 5.0)).length() < tolerance);
        assert!((camera.u - Vec3::X).length() < tolerance);
        assert!((camera.v - Vec3::Y).length() < tolerance);
        assert!((camera.w - Vec3::Z).length() < tolerance);
    }
    #[test]
    fn viewport_dimensions_match_fov_and_aspect() {
        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 90.0, 2.0);

        // At distance 1, a 90-degree vertical FOV gives a height of 2.
        let tolerance = 0.00001;
        assert!((camera.viewport_height - 2.0).abs() < tolerance);

        // An aspect ratio of 2 makes the plane twice as wide as it is tall.
        assert!((camera.viewport_width - 4.0).abs() < tolerance);
    }
    #[test]
    fn center_ray_points_toward_target() {
        let camera = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y, 90.0, 2.0);

        let ray = camera.ray(0.5, 0.5);
        let tolerance = 0.00001;

        // The ray starts at the camera's eye.
        assert!((ray.origin() - Vec3::new(0.0, 0.0, 5.0)).length() < tolerance);

        // The center ray points straight forward, along negative z.
        assert!((ray.direction() - Vec3::new(0.0, 0.0, -1.0)).length() < tolerance);

        // With our unnormalized direction, t = 1 reaches the view plane.
        assert!((ray.at(1.0) - Vec3::new(0.0, 0.0, 4.0)).length() < tolerance);
    }

    #[test]
    fn corner_rays_reach_view_plane_corners() {
        let eye = Vec3::new(0.0, 0.0, 5.0);
        let camera = Camera::new(eye, Vec3::ZERO, Vec3::Y, 90.0, 2.0);
        let tolerance = 0.00001;

        // At distance 1, this view plane is 4 units wide and 2 units tall.
        // Its center is (0, 0, 4), so the corners are +/-2 horizontally
        let corners = [
            (0.0, 0.0, Vec3::new(-2.0, -1.0, 4.0)),
            (1.0, 0.0, Vec3::new(2.0, -1.0, 4.0)),
            (0.0, 1.0, Vec3::new(-2.0, 1.0, 4.0)),
            (1.0, 1.0, Vec3::new(2.0, 1.0, 4.0)),
        ];

        for (s, t, expected_point) in corners {
            let ray = camera.ray(s, t);

            // Every camera ray starts at the eye.
            assert!((ray.origin() - eye).length() < tolerance);

            // Our unnormalized direction reaches the view plane at parameter 1.
            assert!(
                (ray.at(1.0) - expected_point).length() < tolerance,
                "Incorrect corner ray at s={s}, t={t}"
            );
        }
    }

    #[test]
    fn rotated_camera_rays_follow_camera_axes() {
        // From positive x, looking at the origin means looking along negative x.
        let eye = Vec3::new(5.0, 0.0, 0.0);
        let camera = Camera::new(eye, Vec3::ZERO, Vec3::Y, 90.0, 2.0);
        let tolerance = 0.00001;

        let center_ray = camera.ray(0.5, 0.5);

        assert!((center_ray.origin() - eye).length() < tolerance);
        assert!((center_ray.direction() - Vec3::new(-1.0, 0.0, 0.0)).length() < tolerance);

        // The view-plane center is (4, 0, 0).
        // Camera-right now points along negative z; camera-up remains positive y.
        let corner_ray = camera.ray(1.0, 1.0);

        assert!((corner_ray.at(1.0) - Vec3::new(4.0, 1.0, -2.0)).length() < tolerance);
    }
}
