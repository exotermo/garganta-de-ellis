//! Shared geometry for tap controls and hit testing in the letterboxed viewport.
use crate::Frame;
pub const SCENE_FRACTION: f64 = 0.48;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    TurnLeft,
    Forward,
    TurnRight,
    Fire,
    Left,
    Stop,
    Right,
    Destination,
    LookUp,
    Back,
    LookDown,
    Close,
    Jump,
    Crouch,
    Run,
    Pause,
}
impl Action {
    pub fn is_motion(self) -> bool {
        matches!(self, Self::Forward | Self::Back | Self::Left | Self::Right)
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct PanelState {
    pub motion: Option<Action>,
    pub crouch: bool,
    pub run: bool,
    pub paused: bool,
}
#[derive(Debug, Clone, Copy)]
pub struct Button {
    pub action: Action,
    pub label: &'static str,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}
pub fn buttons(width: u32, height: u32) -> Vec<Button> {
    let margin = 8;
    let gap = 6;
    let w = ((width as i32 - 2 * margin - 3 * gap) / 4).max(1);
    let top = (height as f64 * SCENE_FRACTION) as i32 + 20;
    let h = ((height as i32 - 40 - top - 3 * gap) / 4).max(1);
    [
        (Action::TurnLeft, "GIRA ESQ"),
        (Action::Forward, "FRENTE"),
        (Action::TurnRight, "GIRA DIR"),
        (Action::Fire, "DISPARAR"),
        (Action::Left, "ESQUERDA"),
        (Action::Stop, "PARAR"),
        (Action::Right, "DIREITA"),
        (Action::Destination, "DESTINO"),
        (Action::LookUp, "OLHA CIMA"),
        (Action::Back, "TRAS"),
        (Action::LookDown, "OLHA BAIXO"),
        (Action::Close, "FECHAR"),
        (Action::Jump, "SALTAR"),
        (Action::Crouch, "AGACHAR"),
        (Action::Run, "CORRER"),
        (Action::Pause, "PAUSA"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (action, label))| Button {
        action,
        label,
        x: margin + (i % 4) as i32 * (w + gap),
        y: top + (i / 4) as i32 * (h + gap),
        width: w,
        height: h,
    })
    .collect()
}
pub fn hit(width: u32, height: u32, x: f64, y: f64) -> Option<Action> {
    buttons(width, height)
        .into_iter()
        .find(|b| {
            x >= f64::from(b.x)
                && x < f64::from(b.x + b.width)
                && y >= f64::from(b.y)
                && y < f64::from(b.y + b.height)
        })
        .map(|b| b.action)
}
/// Window events and surface sizes are physical pixels, including HiDPI scaling.
/// Uses the exact centered aspect-preserving viewport of Gpu::encode.
pub fn source_point(
    source: (u32, u32),
    window: (u32, u32),
    position: (f64, f64),
) -> Option<(f64, f64)> {
    if source.0 == 0
        || source.1 == 0
        || window.0 == 0
        || window.1 == 0
        || !position.0.is_finite()
        || !position.1.is_finite()
    {
        return None;
    }
    let scale =
        (f64::from(window.0) / f64::from(source.0)).min(f64::from(window.1) / f64::from(source.1));
    let x = (position.0 - (f64::from(window.0) - f64::from(source.0) * scale) * 0.5) / scale;
    let y = (position.1 - (f64::from(window.1) - f64::from(source.1) * scale) * 0.5) / scale;
    (x >= 0.0 && y >= 0.0 && x < f64::from(source.0) && y < f64::from(source.1)).then_some((x, y))
}
pub fn draw(frame: &mut Frame, state: PanelState) {
    let top = (f64::from(frame.height) * SCENE_FRACTION) as i32;
    frame.rect(
        0,
        top,
        frame.width as i32,
        frame.height as i32 - top - 38,
        [9, 18, 27],
    );
    frame.text(
        8,
        top + 6,
        "TOQUE PARA ANDAR / PARAR PARA FREAR",
        [185, 219, 229],
    );
    for b in buttons(frame.width, frame.height) {
        let selected = state.motion == Some(b.action)
            || b.action == Action::Crouch && state.crouch
            || b.action == Action::Run && state.run
            || b.action == Action::Pause && state.paused;
        let color = if b.action == Action::Stop {
            [116, 35, 38]
        } else if selected {
            [18, 105, 89]
        } else {
            [28, 48, 66]
        };
        frame.rect(
            b.x,
            b.y,
            b.width,
            b.height,
            if selected {
                [75, 239, 203]
            } else {
                [79, 110, 130]
            },
        );
        frame.rect(b.x + 2, b.y + 2, b.width - 4, b.height - 4, color);
        let label = if b.action == Action::Pause && state.paused {
            "SEGUIR"
        } else {
            b.label
        };
        let scale = if b.width >= 120 && b.height >= 44 {
            2
        } else {
            1
        };
        let max_chars = ((b.width - 4) / (8 * scale)).max(0) as usize;
        let lines: Vec<&str> = if label.len() > max_chars && label.contains(' ') {
            label.split_whitespace().collect()
        } else {
            vec![label]
        };
        let line_height = 8 * scale + 4;
        let y = b.y + (b.height - lines.len() as i32 * line_height + 4) / 2;
        for (index, line) in lines.into_iter().enumerate() {
            let line: String = line.chars().take(max_chars).collect();
            frame.text_scaled(
                b.x + (b.width - line.len() as i32 * 8 * scale) / 2,
                y + index as i32 * line_height,
                &line,
                [232, 245, 248],
                scale,
            );
        }
    }
}
