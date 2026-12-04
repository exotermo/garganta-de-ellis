use portal_render::{
    Frame,
    touch::{self, Action, PanelState},
};

#[test]
fn every_button_matches_rendered_position_after_resize_letterboxing_and_hidpi() {
    for source in [(640, 960), (960, 640), (320, 240)] {
        for window in [(1280, 720), (720, 1600), (1920, 1080)] {
            let scale = (f64::from(window.0) / f64::from(source.0))
                .min(f64::from(window.1) / f64::from(source.1));
            let ox = (f64::from(window.0) - f64::from(source.0) * scale) * 0.5;
            let oy = (f64::from(window.1) - f64::from(source.1) * scale) * 0.5;
            for b in touch::buttons(source.0, source.1) {
                let x = f64::from(b.x) + f64::from(b.width) * 0.5;
                let y = f64::from(b.y) + f64::from(b.height) * 0.5;
                let mapped =
                    touch::source_point(source, window, (ox + x * scale, oy + y * scale)).unwrap();
                assert_eq!(
                    touch::hit(source.0, source.1, mapped.0, mapped.1),
                    Some(b.action)
                );
            }
            if ox > 0.0 {
                assert!(touch::source_point(source, window, (ox * 0.5, 100.0)).is_none());
            }
            if oy > 0.0 {
                assert!(touch::source_point(source, window, (100.0, oy * 0.5)).is_none());
            }
        }
    }
    assert!(touch::source_point((640, 960), (0, 0), (0.0, 0.0)).is_none());
    assert!(touch::source_point((640, 960), (640, 960), (f64::NAN, 2.0)).is_none());
}

#[test]
fn selected_buttons_are_visible_and_gaps_cannot_trigger_an_action() {
    let mut frame = Frame::new(640, 960);
    touch::draw(
        &mut frame,
        PanelState {
            motion: Some(Action::Forward),
            ..Default::default()
        },
    );
    let forward = touch::buttons(640, 960)
        .into_iter()
        .find(|b| b.action == Action::Forward)
        .unwrap();
    let i = ((forward.y as u32 * 640 + forward.x as u32) * 4) as usize;
    assert_eq!(&frame.rgba[i..i + 4], &[75, 239, 203, 255]);
    assert!(touch::hit(640, 960, f64::from(forward.x - 2), f64::from(forward.y + 4)).is_none());
    assert!(touch::hit(640, 960, 0.0, 0.0).is_none());
    assert_eq!(frame.rgba[3], 0, "upper scene stays transparent");
}
