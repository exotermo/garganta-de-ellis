use portal_core::{Command, Config, Simulation, State};
use portal_render::{Frame, Renderer, optics::OpticalMap};
use std::io::BufReader;

#[test]
fn optical_map_classifies_both_skies_and_preserves_finite_directions() {
    let mut c = Config::default();
    c.render.optical_width = 12;
    c.render.optical_height = 12;
    let map = OpticalMap::build(&c.render);
    assert!(map.stats.transmitted > 0 && map.stats.reflected > 0);
    assert_eq!(
        map.stats.rays,
        map.stats.transmitted + map.stats.reflected + map.stats.unresolved
    );
    for pixel in &map.pixels {
        assert!(pixel.direction.is_finite());
        assert!((pixel.direction.length() - 1.0).abs() < 1e-10);
    }
}
#[test]
fn png_roundtrip_preserves_frame_dimensions_orientation_and_pixels() {
    let mut frame = Frame::new(17, 11);
    frame.clear([7, 20, 40]);
    frame.pixel(0, 0, [255, 0, 0]);
    frame.pixel(16, 10, [0, 255, 0]);
    let path = std::env::temp_dir().join(format!("portal-png-test-{}.png", std::process::id()));
    frame.save_png(&path, "test framebuffer").unwrap();
    let mut reader = png::Decoder::new(BufReader::new(std::fs::File::open(&path).unwrap()))
        .read_info()
        .unwrap();
    let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut bytes).unwrap();
    assert_eq!((info.width, info.height), (17, 11));
    assert_eq!(&bytes[..info.buffer_size()], &frame.rgba);
    std::fs::remove_file(path).unwrap();
}
#[test]
fn stable_hud_differs_from_idle_and_remains_fully_opaque() {
    let mut c = Config::default();
    c.render.optical_width = 8;
    c.render.optical_height = 8;
    let mut sim = Simulation::new(c.clone()).unwrap();
    let mut renderer = Renderer::new(c, false);
    let idle = renderer.render(&sim.snapshot(), false).rgba.clone();
    sim.step(&[Command::Fire]);
    for _ in 0..1200 {
        if sim.snapshot().state == State::Stable {
            break;
        }
        sim.step(&[]);
    }
    assert_eq!(sim.snapshot().state, State::Stable);
    let frame = renderer.render(&sim.snapshot(), false);
    assert_ne!(frame.rgba, idle);
    assert!(frame.rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    assert_eq!((frame.width, frame.height), (320, 240));
}
#[test]
fn gpu_overlay_is_transparent_over_scene_and_does_not_advance_effects() {
    let c = Config::default();
    let s = Simulation::new(c.clone()).unwrap().snapshot();
    let mut renderer = Renderer::new(c, false);
    let before = renderer.liquid.fluid.stats.clone();
    let first = renderer.gpu_overlay(&s, false).rgba.clone();
    assert!(first.as_chunks::<4>().0.iter().any(|p| p[3] == 0));
    assert!(first.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
    assert_eq!(first, renderer.gpu_overlay(&s, false).rgba);
    assert_eq!(before.substeps, renderer.liquid.fluid.stats.substeps);
    assert!(renderer.liquid.fluid.particles.is_empty());
}
