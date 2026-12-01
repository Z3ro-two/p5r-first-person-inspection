use std::time::{Duration, Instant};

use glam::{Mat4, Vec2, Vec3};
use opengfd::kernel::{
    allocator::GfdAllocator,
    task::{InitTask, Task, TaskFunctionReturn, UpdateTask},
};
use opengfd::object::camera::Camera as SceneCamera;
use riri_mod_tools_rt::logln;
use windows::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::ClientToScreen,
    UI::{
        Input::{
            KeyboardAndMouse::{GetAsyncKeyState, GetFocus, VK_ESCAPE, VK_F5, VK_M, VK_SPACE, VK_TAB},
            XboxController::{
                XInputGetState, XINPUT_GAMEPAD, XINPUT_GAMEPAD_A, XINPUT_GAMEPAD_BACK, XINPUT_GAMEPAD_RIGHT_SHOULDER,
                XINPUT_GAMEPAD_RIGHT_THUMB, XINPUT_GAMEPAD_START, XINPUT_GAMEPAD_Y, XINPUT_STATE,
            },
        },
        WindowsAndMessaging::{GetClientRect, GetCursorPos, GetForegroundWindow, SetCursorPos},
    },
};
use xrd744_lib::fld::camera::Camera as FieldCamera;

use super::camera::Freecam;

const EYE_HEIGHT: f32 = 160.0;
const MAX_PITCH: f32 = 1.40;
const MAX_FRAME_GAP: Duration = Duration::from_secs(1);

#[derive(Clone, Copy)]
struct Settings {
    enabled: bool,
    toggle_key: i32,
    mouse_scale: f32,
    stick_speed: f32,
    dead_zone: f32,
    pad_button: u16,
}

static SETTINGS: std::sync::Mutex<Settings> = std::sync::Mutex::new(Settings {
    enabled: true,
    toggle_key: VK_F5.0 as i32,
    mouse_scale: 0.003,
    stick_speed: 2.4,
    dead_zone: 0.24,
    pad_button: XINPUT_GAMEPAD_BACK.0,
});

#[no_mangle]
pub extern "system" fn configure_inspection(
    enabled: u32,
    toggle_key: i32,
    mouse_scale: f32,
    stick_speed: f32,
    dead_zone: f32,
    pad_button: u16,
) {
    *SETTINGS.lock().unwrap() = Settings {
        enabled: enabled != 0,
        toggle_key: match toggle_key {
            0x74..=0x77 | 0x79..=0x7B => toggle_key,
            _ => VK_F5.0.into(),
        },
        mouse_scale: bounded(mouse_scale, 0.003, 0.001, 0.012),
        stick_speed: bounded(stick_speed, 2.4, 0.3, 6.0),
        dead_zone: bounded(dead_zone, 0.24, 0.05, 0.60),
        pad_button: if [0, XINPUT_GAMEPAD_BACK.0, XINPUT_GAMEPAD_RIGHT_THUMB.0].contains(&pad_button) {
            pad_button
        } else {
            XINPUT_GAMEPAD_BACK.0
        },
    };
}

fn bounded(value: f32, default: f32, min: f32, max: f32) -> f32 {
    if value.is_finite() { value.clamp(min, max) } else { default }
}

#[derive(Debug, Default)]
pub(crate) struct Inspection {
    toggle_was_down: bool,
    pad_was_down: [bool; 4],
    pad_slot: Option<usize>,
    pads: [Option<XINPUT_GAMEPAD>; 4],
    next_pad_probe: Option<Instant>,
    view: Option<InspectionView>,
}

#[derive(Debug)]
struct InspectionView {
    camera_address: usize,
    field_address: usize,
    target_address: usize,
    stock: Mat4,
    applied: Option<Mat4>,
    yaw: f32,
    pitch: f32,
    last_frame: Instant,
    mouse: Option<MouseLook>,
}

impl Inspection {
    fn update_view(&mut self) {
        let settings = *SETTINGS.lock().unwrap();
        let now = Instant::now();
        let focused = Freecam::game_has_focus();
        let toggle_down = key_down(settings.toggle_key);
        let key_toggle = toggle_down && !self.toggle_was_down;
        self.toggle_was_down = toggle_down;
        self.poll_pads(now);
        let mut pad_toggle = false;
        for (slot, (pad, was_down)) in self.pads.iter().zip(&mut self.pad_was_down).enumerate() {
            let down = pad.is_some_and(|pad| pad.wButtons.0 & settings.pad_button != 0);
            if down && !*was_down && focused {
                self.pad_slot = Some(slot);
                pad_toggle = true;
            }
            *was_down = down;
        }
        let toggle = settings.enabled && focused && (key_toggle || pad_toggle);

        if self.view.is_none() && !toggle {
            return;
        }
        let game_actions = XINPUT_GAMEPAD_A | XINPUT_GAMEPAD_Y | XINPUT_GAMEPAD_START
            | XINPUT_GAMEPAD_RIGHT_SHOULDER;
        let game_action = [VK_SPACE, VK_TAB, VK_ESCAPE, VK_M]
            .into_iter()
            .any(|key| key_down(key.0.into()))
            || self.pads.iter().flatten().any(|pad| pad.wButtons.0 & game_actions.0 != 0);
        if Freecam::check_active() || self.view.as_ref().is_some_and(|view| {
            !settings.enabled || !focused || toggle
                || now.duration_since(view.last_frame) > MAX_FRAME_GAP
        }) || game_action {
            self.stop();
            return;
        }

        let Some(field) = FieldCamera::current_field_camera().filter(|_| {
            Task::<GfdAllocator, ()>::find_by_str("battle").is_none()
        }) else {
            self.stop();
            return;
        };
        let field_address = std::ptr::from_mut(field) as usize;
        let Some(node) = field.get_target_node() else {
            self.stop();
            return;
        };
        let target = node.get_world_translation();
        let target_address = std::ptr::from_ref(node) as usize;
        let Some(camera) = Freecam::get_scene_camera_mut() else {
            self.stop();
            return;
        };
        let camera_address = std::ptr::from_mut(camera) as usize;
        let current = camera.get_view_transform();
        let compatible = match &self.view {
            Some(view) => field.is_locked()
                && view.camera_address == camera_address
                && view.field_address == field_address
                && view.target_address == target_address,
            None => !field.is_locked(),
        };
        if !target.is_finite() || !current.is_finite() || !compatible {
            self.stop();
            return;
        }

        let stick = self.stick(settings.dead_zone);
        let view = self.view.get_or_insert_with(|| {
            let forward = -current.inverse().z_axis.truncate();
            field.set_locked(true);
            logln!(Information, "First-person inspection enabled at {:?}", target);
            InspectionView {
                camera_address,
                field_address,
                target_address,
                stock: current,
                applied: None,
                yaw: forward.x.atan2(forward.z),
                pitch: 0.0,
                last_frame: now,
                mouse: MouseLook::start(unsafe { GetFocus() }),
            }
        });
        if view.applied != Some(current) {
            view.stock = current;
        }
        let step = now.duration_since(view.last_frame).as_secs_f32().min(0.1);
        view.last_frame = now;
        let mouse = view.mouse.as_mut().map_or(Vec2::ZERO, MouseLook::delta);
        let look = mouse * settings.mouse_scale + stick * settings.stick_speed * step;
        view.yaw = (view.yaw - look.x).rem_euclid(std::f32::consts::TAU);
        view.pitch = (view.pitch + look.y).clamp(-MAX_PITCH, MAX_PITCH);

        let (sin_yaw, cos_yaw) = view.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = view.pitch.sin_cos();
        let forward = Vec3::new(sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch);
        let eye = Vec3::from(target) + Vec3::Y * EYE_HEIGHT;
        let matrix = Mat4::look_to_rh(eye, forward, Vec3::Y);
        camera.set_view_transform(matrix);
        view.applied = Some(matrix);
    }

    fn stop(&mut self) {
        let Some(view) = self.view.take() else { return };
        if let Some(mouse) = view.mouse {
            mouse.restore();
        }
        if let Some(field) = FieldCamera::current_field_camera() {
            if std::ptr::from_mut(field) as usize == view.field_address && !Freecam::check_active() {
                field.set_locked(false);
            }
        }
        if let Some(camera) = Freecam::get_scene_camera_mut() {
            if same_camera(camera, view.camera_address)
                && view.applied == Some(camera.get_view_transform())
            {
                camera.set_view_transform(view.stock);
            }
        }
        logln!(Information, "First-person inspection disabled");
    }

    fn poll_pads(&mut self, now: Instant) {
        let probe = self.next_pad_probe.is_none_or(|next| now >= next);
        if probe {
            self.next_pad_probe = Some(now + Duration::from_secs(1));
        }
        for (slot, pad) in self.pads.iter_mut().enumerate() {
            if probe || pad.is_some() {
                let mut state = XINPUT_STATE::default();
                *pad = (unsafe { XInputGetState(slot as u32, &mut state) } == 0)
                    .then_some(state.Gamepad);
            }
        }
    }

    fn stick(&mut self, dead_zone: f32) -> Vec2 {
        let read = |slot: usize| {
            self.pads[slot].map_or(Vec2::ZERO, |pad| {
                radial_stick(pad.sThumbRX, pad.sThumbRY, dead_zone)
            })
        };
        if let Some(slot) = self.pad_slot {
            let value = read(slot);
            if value != Vec2::ZERO {
                return value;
            }
        }
        for slot in 0..self.pads.len() {
            let value = read(slot);
            if value != Vec2::ZERO {
                self.pad_slot = Some(slot);
                return value;
            }
        }
        Vec2::ZERO
    }
}

impl InitTask for Inspection {
    fn new() -> Self {
        Self::default()
    }
}

impl UpdateTask for Inspection {
    const NAME: &'static str = "First-person inspection";

    fn update(task: &mut Task<GfdAllocator, Self>, _delta: f32) -> TaskFunctionReturn {
        if let Some(inspection) = task.get_main_work_mut() {
            inspection.update_view();
        }
        TaskFunctionReturn::Continue
    }

    fn shutdown(task: &mut Task<GfdAllocator, Self>) {
        if let Some(inspection) = task.get_main_work_mut() {
            inspection.stop();
        }
    }
}

fn same_camera(camera: &SceneCamera, address: usize) -> bool {
    std::ptr::from_ref(camera) as usize == address
}

fn key_down(key: i32) -> bool {
    unsafe { GetAsyncKeyState(key) < 0 }
}

fn radial_stick(x: i16, y: i16, dead_zone: f32) -> Vec2 {
    let raw = Vec2::new(f32::from(x), f32::from(y)) / 32767.0;
    let radius = raw.length();
    if radius <= dead_zone {
        return Vec2::ZERO;
    }
    let normalized = (radius.min(1.0) - dead_zone) / (1.0 - dead_zone);
    raw / radius * normalized.powi(2)
}

#[derive(Debug)]
struct MouseLook {
    window: HWND,
    original: POINT,
    center: POINT,
}

impl MouseLook {
    fn start(window: HWND) -> Option<Self> {
        let mut original = POINT::default();
        unsafe { GetCursorPos(&mut original) }.ok()?;
        let center = client_center(window)?;
        unsafe { SetCursorPos(center.x, center.y) }.ok()?;
        Some(Self { window, original, center })
    }

    fn delta(&mut self) -> Vec2 {
        let Some(center) = client_center(self.window) else { return Vec2::ZERO };
        let mut cursor = POINT::default();
        if unsafe { GetCursorPos(&mut cursor) }.is_err() {
            return Vec2::ZERO;
        }
        let changed_center = self.center != center;
        self.center = center;
        if cursor == center {
            return Vec2::ZERO;
        }
        if unsafe { SetCursorPos(center.x, center.y) }.is_err() || changed_center {
            return Vec2::ZERO;
        }
        Vec2::new((cursor.x - center.x) as f32, (center.y - cursor.y) as f32)
    }

    fn restore(self) {
        // A newly focused application owns the pointer after a focus change.
        if unsafe { GetForegroundWindow() } == self.window {
            let _ = unsafe { SetCursorPos(self.original.x, self.original.y) };
        }
    }
}

fn client_center(window: HWND) -> Option<POINT> {
    let mut rect = RECT::default();
    unsafe { GetClientRect(window, &mut rect) }.ok()?;
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return None;
    }
    let mut point = POINT { x: (rect.left + rect.right) / 2, y: (rect.top + rect.bottom) / 2 };
    unsafe { ClientToScreen(window, &mut point) }.as_bool().then_some(point)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stick_has_a_radial_dead_zone_and_bounded_output() {
        assert_eq!(radial_stick(-745, 21, 0.24), Vec2::ZERO);
        assert_eq!(radial_stick(6000, 0, 0.24), Vec2::ZERO);
        assert!(radial_stick(6000, 6000, 0.24).length() > 0.0);
        assert!((radial_stick(-32768, 32767, 0.24).length() - 1.0).abs() < 1e-6);
        assert_eq!(radial_stick(0, 32767, 0.24), Vec2::Y);
    }

    #[test]
    fn invalid_sensitivity_is_replaced_and_out_of_range_values_are_clamped() {
        assert_eq!(bounded(f32::NAN, 2.4, 0.3, 6.0), 2.4);
        assert_eq!(bounded(10.0, 2.4, 0.3, 6.0), 6.0);
    }
}
