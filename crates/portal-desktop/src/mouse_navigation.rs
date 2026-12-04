//! Mouse-only desktop navigation using absolute cursor events, including RDP.
use portal_core::player::MovementInput;
use winit::event::{ElementState, MouseButton};

#[derive(Default)]
pub struct MouseNavigation {
    walking: bool,
    dragging: bool,
    anchor: Option<(f64, f64)>,
    scroll_s: f64,
}
impl MouseNavigation {
    /// Position is normalized to the rendered scene, not the monitor or DPI.
    /// Returns a single fire request for a middle-button press inside the image.
    pub fn button(
        &mut self,
        button: MouseButton,
        state: ElementState,
        position: Option<(f64, f64)>,
    ) -> bool {
        if state == ElementState::Released {
            match button {
                MouseButton::Left => self.walking = false,
                MouseButton::Right => {
                    self.dragging = false;
                    self.anchor = None;
                }
                _ => {}
            }
            return false;
        }
        let Some(p) = position else {
            return false;
        };
        match button {
            MouseButton::Left => {
                self.walking = true;
                self.scroll_s = 0.0;
            }
            MouseButton::Right => {
                self.dragging = true;
                self.anchor = Some(p);
            }
            MouseButton::Middle => return true,
            _ => {}
        }
        false
    }
    /// Releasing/regrabbing the right button allows another drag at a screen edge.
    pub fn moved(&mut self, position: Option<(f64, f64)>) -> (f64, f64) {
        let Some(p) = position else {
            self.clear();
            return (0.0, 0.0);
        };
        if !self.dragging {
            return (0.0, 0.0);
        }
        let previous = self.anchor.replace(p).unwrap_or(p);
        (
            (p.0 - previous.0) * std::f64::consts::TAU,
            -(p.1 - previous.1) * std::f64::consts::PI,
        )
    }
    pub fn scroll(&mut self, lines: f64) {
        if lines.is_finite() && !self.walking {
            self.scroll_s = (self.scroll_s + lines * 0.2).clamp(-1.0, 1.0);
        }
    }
    pub fn take(&mut self, dt: f64) -> MovementInput {
        let forward = if self.walking {
            1.0
        } else if self.scroll_s.abs() > 1e-9 {
            let direction = self.scroll_s.signum();
            self.scroll_s = direction * (self.scroll_s.abs() - dt).max(0.0);
            direction
        } else {
            0.0
        };
        MovementInput {
            forward,
            ..Default::default()
        }
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn left_hold_walks_and_release_stops_without_firing() {
        let mut mouse = MouseNavigation::default();
        assert!(!mouse.button(MouseButton::Left, ElementState::Pressed, Some((0.5, 0.5))));
        for _ in 0..100 {
            assert_eq!(mouse.take(1.0 / 240.0).forward, 1.0);
        }
        assert!(!mouse.button(MouseButton::Left, ElementState::Released, None));
        assert_eq!(mouse.take(1.0 / 240.0).forward, 0.0);
        assert!(mouse.button(MouseButton::Middle, ElementState::Pressed, Some((0.5, 0.5))));
        assert!(!mouse.button(
            MouseButton::Middle,
            ElementState::Released,
            Some((0.5, 0.5))
        ));
        assert!(!mouse.button(MouseButton::Middle, ElementState::Pressed, None));
    }
    #[test]
    fn absolute_right_drag_looks_and_resets_at_edges_without_a_jump() {
        let mut mouse = MouseNavigation::default();
        mouse.button(MouseButton::Right, ElementState::Pressed, Some((0.4, 0.5)));
        let (yaw, pitch) = mouse.moved(Some((0.5, 0.4)));
        assert!((yaw - 0.1 * std::f64::consts::TAU).abs() < 1e-12);
        assert!((pitch - 0.1 * std::f64::consts::PI).abs() < 1e-12);
        assert_eq!(mouse.moved(Some((0.5, 0.4))), (0.0, 0.0));
        mouse.moved(None);
        assert_eq!(mouse.moved(Some((0.1, 0.1))), (0.0, 0.0));
        mouse.button(MouseButton::Right, ElementState::Pressed, Some((0.1, 0.1)));
        assert_eq!(mouse.moved(Some((0.1, 0.1))), (0.0, 0.0));
    }
    #[test]
    fn reverse_wheel_is_bounded_and_focus_cancel_clears_every_input() {
        let mut mouse = MouseNavigation::default();
        mouse.scroll(-10000.0);
        let mut ticks = 0;
        while mouse.take(0.01).forward < 0.0 {
            ticks += 1;
            assert!(ticks <= 101);
        }
        assert_eq!(ticks, 100);
        mouse.scroll(f64::NAN);
        assert_eq!(mouse.take(0.01).forward, 0.0);
        mouse.button(MouseButton::Left, ElementState::Pressed, Some((0.5, 0.5)));
        mouse.button(MouseButton::Right, ElementState::Pressed, Some((0.5, 0.5)));
        mouse.clear();
        assert_eq!(mouse.take(0.01).forward, 0.0);
        assert_eq!(mouse.moved(Some((0.8, 0.8))), (0.0, 0.0));
    }
    #[test]
    fn mouse_only_walk_and_absolute_drag_complete_a_portal_round_trip() {
        use portal_core::{Command, Config, Simulation, player::Player};
        let c = Config::from_toml(include_str!("../../../config/network/traversal.toml")).unwrap();
        let mut sim = Simulation::new(c.clone()).unwrap();
        let mut mouse = MouseNavigation::default();
        assert!(mouse.button(MouseButton::Middle, ElementState::Pressed, Some((0.5, 0.5))));
        for i in 0..1200 {
            sim.step(if i == 0 { &[Command::Fire] } else { &[] });
        }
        let s = sim.snapshot();
        let fluid = s.fluid_ml;
        let energy = s.energy_j;
        let mut player = Player::new(&c).unwrap();
        mouse.button(MouseButton::Left, ElementState::Pressed, Some((0.5, 0.5)));
        for _ in 0..960 {
            player
                .step(&c, &s, mouse.take(c.simulation.step_s), c.simulation.step_s)
                .unwrap();
        }
        assert_eq!(player.traversals, 1);
        mouse.button(MouseButton::Left, ElementState::Released, None);
        for _ in 0..120 {
            player
                .step(&c, &s, mouse.take(c.simulation.step_s), c.simulation.step_s)
                .unwrap();
        }
        mouse.button(MouseButton::Right, ElementState::Pressed, Some((0.25, 0.5)));
        let (yaw, pitch) = mouse.moved(Some((0.75, 0.5)));
        player.look(yaw, pitch);
        mouse.button(MouseButton::Right, ElementState::Released, None);
        mouse.button(MouseButton::Left, ElementState::Pressed, Some((0.5, 0.5)));
        for _ in 0..960 {
            player
                .step(&c, &s, mouse.take(c.simulation.step_s), c.simulation.step_s)
                .unwrap();
        }
        assert_eq!(player.traversals, 2);
        assert!(player.feet_m.z < 4.0);
        assert_eq!(s.fluid_ml, fluid);
        assert_eq!(s.energy_j, energy);
    }
}
