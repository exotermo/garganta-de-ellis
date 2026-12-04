use portal_core::player::MovementInput;
use portal_render::touch::{Action, PanelState};
use std::collections::HashSet;
use std::time::{Duration, Instant};
use winit::{
    event::ElementState,
    keyboard::{Key, KeyCode, NamedKey, PhysicalKey},
};

/// Some remote desktops omit the physical scan code but provide a logical key.
pub fn key_code(physical: PhysicalKey, logical: &Key) -> Option<KeyCode> {
    if let PhysicalKey::Code(code) = physical {
        return Some(code);
    }
    Some(match logical {
        Key::Character(c) => match c.to_lowercase().as_str() {
            "w" => KeyCode::KeyW,
            "a" => KeyCode::KeyA,
            "s" => KeyCode::KeyS,
            "d" => KeyCode::KeyD,
            "c" => KeyCode::KeyC,
            "p" => KeyCode::KeyP,
            "r" => KeyCode::KeyR,
            "f" => KeyCode::KeyF,
            "h" => KeyCode::KeyH,
            "i" => KeyCode::KeyI,
            " " => KeyCode::Space,
            "-" => KeyCode::Minus,
            "=" | "+" => KeyCode::Equal,
            _ => return None,
        },
        Key::Named(n) => match n {
            NamedKey::ArrowLeft => KeyCode::ArrowLeft,
            NamedKey::ArrowRight => KeyCode::ArrowRight,
            NamedKey::ArrowUp => KeyCode::ArrowUp,
            NamedKey::ArrowDown => KeyCode::ArrowDown,
            NamedKey::Space => KeyCode::Space,
            NamedKey::Enter => KeyCode::Enter,
            NamedKey::Escape => KeyCode::Escape,
            NamedKey::Tab => KeyCode::Tab,
            NamedKey::Shift => KeyCode::ShiftLeft,
            NamedKey::Control => KeyCode::ControlLeft,
            NamedKey::F12 => KeyCode::F12,
            _ => return None,
        },
        _ => return None,
    })
}
#[derive(Default)]
pub struct TapFilter {
    last: Option<(Instant, bool, (f64, f64))>,
}
impl TapFilter {
    /// Do not activate twice if the OS synthesizes a mouse event for a touch.
    /// Either delivery order is possible; separate taps of the same kind are kept.
    pub fn accept(&mut self, now: Instant, touch: bool, position: (f64, f64)) -> bool {
        if let Some((time, kind, p)) = self.last
            && kind != touch
            && now.duration_since(time) < Duration::from_millis(300)
            && (p.0 - position.0).hypot(p.1 - position.1) < 8.0
        {
            return false;
        }
        self.last = Some((now, touch, position));
        true
    }
}

#[derive(Default)]
pub struct Controls {
    held: HashSet<KeyCode>,
    jump_pending: bool,
    motion: Option<Action>,
    touch_crouch: bool,
    touch_run: bool,
}

impl Controls {
    pub fn tap(&mut self, action: Action) {
        if action.is_motion() {
            self.motion = if self.motion == Some(action) {
                None
            } else {
                Some(action)
            };
        } else {
            match action {
                Action::Stop => self.clear(),
                Action::Jump => self.jump_pending = true,
                Action::Crouch => self.touch_crouch = !self.touch_crouch,
                Action::Run => self.touch_run = !self.touch_run,
                _ => {}
            }
        }
    }
    pub fn panel_state(&self, paused: bool) -> PanelState {
        PanelState {
            motion: self.motion,
            crouch: self.touch_crouch,
            run: self.touch_run,
            paused,
        }
    }
    /// Returns true for keys reserved by first-person movement.
    pub fn keyboard(&mut self, code: KeyCode, state: ElementState, repeat: bool) -> bool {
        let consumed = matches!(
            code,
            KeyCode::KeyW
                | KeyCode::KeyA
                | KeyCode::KeyS
                | KeyCode::KeyD
                | KeyCode::ShiftLeft
                | KeyCode::ShiftRight
                | KeyCode::ControlLeft
                | KeyCode::ControlRight
                | KeyCode::Space
                | KeyCode::ArrowLeft
                | KeyCode::ArrowRight
                | KeyCode::ArrowUp
                | KeyCode::ArrowDown
        );
        if !consumed {
            return false;
        }
        if state == ElementState::Pressed {
            self.held.insert(code);
            if code == KeyCode::Space && !repeat {
                self.jump_pending = true;
            }
        } else {
            self.held.remove(&code);
        }
        true
    }
    fn axis(&self, positive: KeyCode, negative: KeyCode) -> f64 {
        f64::from(self.held.contains(&positive)) - f64::from(self.held.contains(&negative))
    }
    pub fn take(&mut self) -> MovementInput {
        MovementInput {
            forward: (self.axis(KeyCode::KeyW, KeyCode::KeyS)
                + match self.motion {
                    Some(Action::Forward) => 1.0,
                    Some(Action::Back) => -1.0,
                    _ => 0.0,
                })
            .clamp(-1.0, 1.0),
            right: (self.axis(KeyCode::KeyD, KeyCode::KeyA)
                + match self.motion {
                    Some(Action::Right) => 1.0,
                    Some(Action::Left) => -1.0,
                    _ => 0.0,
                })
            .clamp(-1.0, 1.0),
            run: self.touch_run
                || self.held.contains(&KeyCode::ShiftLeft)
                || self.held.contains(&KeyCode::ShiftRight),
            crouch: self.touch_crouch
                || self.held.contains(&KeyCode::ControlLeft)
                || self.held.contains(&KeyCode::ControlRight),
            jump: std::mem::take(&mut self.jump_pending),
        }
    }
    pub fn look(&self) -> (f64, f64) {
        (
            self.axis(KeyCode::ArrowRight, KeyCode::ArrowLeft),
            self.axis(KeyCode::ArrowUp, KeyCode::ArrowDown),
        )
    }
    pub fn clear(&mut self) {
        self.held.clear();
        self.jump_pending = false;
        self.motion = None;
        self.touch_run = false;
        self.touch_crouch = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn logical_keys_work_without_a_remote_physical_scan_code() {
        use winit::keyboard::NativeKeyCode;
        let unknown = PhysicalKey::Unidentified(NativeKeyCode::Unidentified);
        assert_eq!(
            key_code(unknown, &Key::Character("W".into())),
            Some(KeyCode::KeyW)
        );
        assert_eq!(
            key_code(unknown, &Key::Named(NamedKey::Enter)),
            Some(KeyCode::Enter)
        );
        assert_eq!(key_code(unknown, &Key::Character("ß".into())), None);
    }
    #[test]
    fn synthetic_touch_mouse_pairs_activate_once_in_either_order() {
        let now = Instant::now();
        for first_touch in [true, false] {
            let mut filter = TapFilter::default();
            assert!(filter.accept(now, first_touch, (20.0, 30.0)));
            assert!(!filter.accept(now + Duration::from_millis(10), !first_touch, (20.0, 30.0)));
            assert!(filter.accept(now + Duration::from_millis(100), first_touch, (20.0, 30.0)));
        }
    }
    #[test]
    fn phone_taps_latch_switch_and_stop_without_a_held_key_or_button() {
        let mut c = Controls::default();
        c.tap(Action::Forward);
        for _ in 0..100 {
            assert_eq!(c.take().forward, 1.0);
        }
        c.tap(Action::Right);
        let input = c.take();
        assert_eq!(input.forward, 0.0);
        assert_eq!(input.right, 1.0);
        c.tap(Action::Right);
        assert_eq!(c.take().right, 0.0);
        c.tap(Action::Forward);
        c.tap(Action::Run);
        c.tap(Action::Crouch);
        c.tap(Action::Jump);
        let input = c.take();
        assert!(input.run && input.crouch && input.jump);
        assert!(!c.take().jump);
        c.tap(Action::Stop);
        let input = c.take();
        assert_eq!(input.forward, 0.0);
        assert!(!input.run && !input.crouch);
        c.tap(Action::Forward);
        c.clear();
        assert_eq!(c.take().forward, 0.0);
    }
    #[test]
    fn held_movement_survives_ticks_but_jump_is_consumed_once_and_focus_clear_stops_it() {
        let mut c = Controls::default();
        assert!(c.keyboard(KeyCode::KeyS, ElementState::Pressed, false));
        c.keyboard(KeyCode::Space, ElementState::Pressed, false);
        let first = c.take();
        assert_eq!(first.forward, -1.0);
        assert!(first.jump);
        let next = c.take();
        assert_eq!(next.forward, -1.0);
        assert!(!next.jump);
        c.keyboard(KeyCode::Space, ElementState::Pressed, true);
        assert!(!c.take().jump);
        c.clear();
        let cleared = c.take();
        assert_eq!(cleared.forward, 0.0);
        assert!(!cleared.jump);
    }
}
