use portal_core::{Command, Config, Simulation, math::Vec3};
use portal_render::{Renderer, device_display};
#[test]
fn handheld_screen_is_drawn_in_the_overlay_and_can_be_hidden() {
    let mut c = Config::default();
    c.handheld.enabled = true;
    c.render.width = 960;
    c.render.height = 640;
    let mut sim = Simulation::new(c.clone()).unwrap();
    let events = sim.step(&[Command::Aim {
        emitter_m: Vec3::new(0.2, 1.4, 0.5),
        sight: Vec3::new(-0.2, 0.1, 3.5),
    }]);
    let s = sim.snapshot();
    let mut renderer = Renderer::new(c.clone(), false);
    renderer.observe(&s, &events).unwrap();
    let screen = device_display::draw(sim.config(), &s);
    assert_eq!((screen.width, screen.height), (300, 300));
    assert!(screen.rgba.chunks(4).all(|p| p[3] == 255), "opaque screen");
    let inset = |r: &mut Renderer| {
        let frame = r.gpu_overlay(&s, false);
        // Centre of the 300 px inset placed 12 px from the top-right corner.
        let (x, y) = (960 - 12 - 150, 12 + 150);
        frame.rgba[((y * 960 + x) * 4 + 3) as usize]
    };
    assert_eq!(inset(&mut renderer), 255);
    renderer.set_device_display(false);
    assert_eq!(inset(&mut renderer), 0);
    // Other display sizes are a scale of the 300 px layout.
    c.handheld.display_px = 150;
    assert_eq!(device_display::draw(&c, &s).width, 150);
}
