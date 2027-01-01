use cc_core::{CameraState, VIEW_FOV_DEG};
use cc_geom::Ray;
use glam::{DVec3, Mat4, Vec3};

const FOV_Y: f32 = VIEW_FOV_DEG as f32;
/// Farthest a camera sees in front of its eye.
const FAR: f32 = 5000.0;
/// How far behind its orbit eye an orthographic camera sees (parallel rays
/// show what is behind it too, so zooming in does not cut the model away);
/// its pick rays start there.
const ORTHO_BEHIND: f32 = 1000.0;

fn eye_target(cam: &CameraState) -> (Vec3, Vec3) {
    (cam.eye().as_vec3(), cam.target.as_vec3())
}

/// The projection matrix of `cam` (Z up, wgpu depth range 0..1): a
/// perspective of 45° vertically, or a parallel projection showing the
/// height the perspective sees at the target ([`CameraState::view_height`]).
pub fn projection(cam: &CameraState, aspect: f32) -> Mat4 {
    let aspect = aspect.max(1e-3);
    if cam.is_orthographic() {
        let half_h = (cam.view_height(VIEW_FOV_DEG) as f32 * 0.5).max(1e-4);
        let half_w = half_h * aspect;
        glam::camera::rh::proj::directx::orthographic(-half_w, half_w, -half_h, half_h, -ORTHO_BEHIND, FAR)
    } else {
        let near = (cam.distance as f32 * 0.01).clamp(0.01, 1.0);
        glam::camera::rh::proj::directx::perspective(FOV_Y.to_radians(), aspect, near, FAR)
    }
}

/// View-projection matrix of `cam` (perspective or orthographic, see [`projection`]).
pub fn view_proj(cam: &CameraState, aspect: f32) -> Mat4 {
    let (eye, target) = eye_target(cam);
    projection(cam, aspect) * glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Z)
}

/// World-space ray through normalized device coordinates (`x`, `y` in -1..1,
/// y up). An orthographic camera's rays are parallel to its direction and
/// start behind everything it shows.
pub fn pick_ray(cam: &CameraState, aspect: f32, ndc_x: f32, ndc_y: f32) -> Ray {
    let inv = view_proj(cam, aspect).inverse();
    let near = inv.project_point3(Vec3::new(ndc_x, ndc_y, 0.0));
    let far = inv.project_point3(Vec3::new(ndc_x, ndc_y, 1.0));
    let origin: DVec3 = near.as_dvec3();
    let dir = match (far.as_dvec3() - origin).try_normalize() {
        Some(d) => d,
        None => cam.forward(),
    };
    Ray { origin, dir }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_ray_hits_target() {
        let cam = CameraState::default();
        let ray = pick_ray(&cam, 1.5, 0.0, 0.0);
        let to_target = (cam.target - ray.origin).normalize();
        assert!(ray.dir.dot(to_target) > 0.9999);
    }

    fn ortho(cam: CameraState) -> CameraState {
        CameraState { projection: cc_core::CameraProjection::Orthographic, ..cam }
    }

    #[test]
    fn orthographic_rays_are_parallel_and_start_behind_the_eye() {
        let cam = ortho(CameraState::default());
        let a = pick_ray(&cam, 1.5, -0.8, 0.6);
        let b = pick_ray(&cam, 1.5, 0.7, -0.4);
        let fwd = cam.forward();
        assert!(a.dir.dot(fwd) > 0.99999 && b.dir.dot(fwd) > 0.99999, "{a:?} {b:?}");
        // The rays start behind the orbit eye: a point between the eye and the
        // target and one behind the eye both show.
        assert!((a.origin - cam.eye()).dot(fwd) < -100.0);
        let behind = cam.eye() - fwd * 3.0;
        let clip = view_proj(&cam, 1.5).project_point3(behind.as_vec3());
        assert!((0.0..=1.0).contains(&clip.z) && clip.x.abs() < 1e-3 && clip.y.abs() < 1e-3, "{clip}");
        // The center ray goes through the target.
        let c = pick_ray(&cam, 1.5, 0.0, 0.0);
        let off = (cam.target - c.origin) - c.dir * (cam.target - c.origin).dot(c.dir);
        assert!(off.length() < 1e-3, "{off}");
    }

    /// Switching keeps the size of what is at the target: a segment across
    /// the view through the target spans the same part of the screen.
    #[test]
    fn switching_projection_keeps_the_target_size() {
        for distance in [2.0, 25.0, 400.0] {
            let persp = CameraState { distance, ..CameraState::default() };
            let (right, up) = {
                let f = persp.forward();
                let r = f.cross(DVec3::Z).normalize();
                (r, r.cross(f))
            };
            for cam in [persp, ortho(persp)] {
                let m = view_proj(&cam, 1.5);
                let x = m.project_point3((persp.target + right * distance * 0.1).as_vec3()).x;
                let y = m.project_point3((persp.target + up * distance * 0.1).as_vec3()).y;
                // tan(22.5°) * 10 gives the part of the half height 0.1 × distance spans.
                let expected = 0.1 / (22.5f64.to_radians().tan());
                assert!((f64::from(y) - expected).abs() < 1e-3, "{:?} {distance}: {y}", cam.projection);
                assert!((f64::from(x) - expected / 1.5).abs() < 1e-3, "{:?} {distance}: {x}", cam.projection);
            }
        }
    }

    #[test]
    fn orthographic_sizes_do_not_change_with_depth() {
        let cam = ortho(CameraState::default());
        let m = view_proj(&cam, 1.0);
        let f = cam.forward();
        let r = f.cross(DVec3::Z).normalize();
        let near = m.project_point3((cam.target + r - f * 10.0).as_vec3()).x;
        let far = m.project_point3((cam.target + r + f * 10.0).as_vec3()).x;
        assert!((near - far).abs() < 1e-5, "{near} {far}");
    }
}
