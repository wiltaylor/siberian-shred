mod hud;
mod menu;

use crate::{
    input::{Input, View},
    profile::Profile,
    render::{
        geometry::{fade, noise, rgb},
        picture,
    },
    run::Run,
};
use macroquad::prelude::*;

const INK: u32 = 0x091e2e;
const PAPER: u32 = 0xffefd4;
const SCARLET: u32 = 0xf7351b;
const GOLD: u32 = 0xffcf52;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Action {
    #[default]
    None,
    Play,
    Guide,
    Back,
    Home,
    Pause,
    Skip,
    Mute,
    Music,
    Fullscreen,
    Select(isize),
}

#[derive(Clone, Copy)]
enum Icon {
    Audio(bool),
    Music(bool),
    Fullscreen,
    Star,
    Play,
    Close,
    Pause,
    Controller,
    Cup,
    Stopwatch,
    Bottle,
    Mountain,
    Arrow(f32),
    Crosshair,
    Jump,
}

pub struct Art {
    cover: Texture2D,
    title: Texture2D,
    display: Font,
    body: Font,
}

impl Art {
    pub fn new() -> Self {
        let mut title = Image::from_file_with_format(
            include_bytes!("../../assets/art/title.png"),
            Some(ImageFormat::Png),
        )
        .expect("lettering");
        // Worn ink follows the lettering at any screen resolution.
        let w = title.width as i32;
        for (i, pixel) in title.get_image_data_mut().iter_mut().enumerate() {
            if pixel[0] < 165 {
                continue;
            }
            let x = i as i32 % w;
            let y = i as i32 / w;
            let grit = noise((x / 4) + ((y + x / 3) / 3) * 311);
            let grain = noise(i as i32);
            let wear = if grit < 0.034 && grain < 0.7 || grain < 0.01 {
                0.45
            } else {
                0.88 + 0.15 * grain
            };
            for c in &mut pixel[0..3] {
                *c = (*c as f32 * wear) as u8;
            }
        }
        let display =
            load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/display.ttf")).unwrap();
        let body = load_ttf_font_from_bytes(include_bytes!("../../assets/fonts/body.ttf")).unwrap();
        // Extending Macroquad's font atlas while it is in the draw queue can
        // invalidate earlier glyphs that frame, especially on high-DPI phones.
        let caps: Vec<_> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .,:/-+°×"
            .chars()
            .collect();
        let all: Vec<_> = caps.iter().copied().chain('a'..='z').collect();
        for size in [18., 26., 38., 58., 84.] {
            let pixels = (size * screen_dpi_scale()).ceil() as u16;
            display.populate_font_cache(&caps, pixels);
            if size < 84. {
                body.populate_font_cache(&all, pixels);
            }
        }
        Self {
            cover: picture(include_bytes!("../../assets/art/cover.jpg")),
            title: Texture2D::from_image(&title),
            display,
            body,
        }
    }
}

pub struct Ui<'a> {
    art: &'a Art,
    input: &'a Input,
    view: View,
    action: Action,
}

impl<'a> Ui<'a> {
    pub fn new(art: &'a Art, input: &'a Input, view: View) -> Self {
        Self {
            art,
            input,
            view,
            action: Action::None,
        }
    }

    pub fn action(&self) -> Action {
        self.action
    }

    fn hit(&mut self, r: Rect, act: Action) -> bool {
        if self.input.tapped(r) {
            self.action = act;
        }
        r.contains(self.input.pointer)
    }

    fn settings(&mut self, profile: &Profile, lobby: bool) {
        let v = self.view;
        let size = if v.portrait() {
            (v.safe_w() / 9.8).clamp(35., 53.)
        } else {
            (v.safe_h() * 0.059).clamp(36., 63.)
        };
        let top = if lobby {
            v.bottom - size * 1.14
        } else {
            v.top + size * 0.98
        };
        let gap = size * 1.12;
        let mut x = v.right - size * 1.14;
        let list = [
            (Icon::Fullscreen, Action::Fullscreen, "FULLSCREEN  F"),
            (Icon::Audio(profile.muted), Action::Mute, "SOUND  M"),
            (
                Icon::Music(profile.no_music || profile.muted),
                Action::Music,
                "MUSIC  N",
            ),
        ];
        for (icon, action, label) in list {
            if action == Action::Fullscreen && !self.input.fullscreen_available {
                continue;
            }
            let r = centered(x, top, size, size);
            let hover = self.hit(r, action);
            panel(
                r,
                if hover {
                    rgb(SCARLET)
                } else {
                    fade(rgb(INK), 0.91)
                },
            );
            symbol(icon, r.center(), size * 0.49, rgb(PAPER));
            if hover && !v.touch {
                let tip = centered(
                    x.min(v.right - 72.),
                    top + if lobby { -size * 0.99 } else { size * 0.99 },
                    132.,
                    27.,
                );
                panel(tip, rgb(INK));
                text(&self.art.body, label, tip.center(), 16., rgb(PAPER));
            }
            x -= gap;
        }
    }

    fn button(&mut self, r: Rect, label: &str, act: Action, icon: Icon, primary: bool) {
        let hover = self.hit(r, act);
        let mut draw = r;
        if hover {
            draw.x += r.h * 0.064;
        }
        let (x, y, w, h) = (draw.x, draw.y, draw.w, draw.h);
        let shadow = Rect::new(x - h * 0.018, y + h * 0.062, w, h);
        panel(shadow, fade(rgb(0x06111c), 0.86));
        let cream = rgb(PAPER);
        if primary || hover {
            panel(draw, if hover { rgb(0xff5930) } else { rgb(SCARLET) });
            let clip = w - h * 0.27;
            for i in 0..3 {
                let tx = x + clip - h * 0.125 * i as f32;
                let top = vec2(tx + h * 0.107, y);
                let end = vec2(tx - h * 0.107, y + h);
                let off = vec2(h * 0.062, 0.);
                quad(top, top + off, end + off, end, fade(rgb(0x801917), 0.56));
            }
        } else {
            panel(draw, fade(rgb(INK), 0.89));
            outline(draw, (h * 0.031).max(1.35), fade(cream, 0.88));
        }
        let size = h * if primary { 0.516 } else { 0.484 };
        let width = dimensions(&self.art.display, label, size).width;
        symbol(
            icon,
            vec2(x + w * 0.5 - width * 0.5 - h * 0.119, y + h * 0.5),
            h * 0.415,
            cream,
        );
        text(
            &self.art.display,
            label,
            vec2(x + w * 0.5 + h * 0.284, y + h * 0.502),
            size,
            cream,
        );
    }
}

fn centered(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x - w * 0.5, y - h * 0.5, w, h)
}

fn quad(a: Vec2, b: Vec2, c: Vec2, d: Vec2, col: Color) {
    draw_triangle(a, b, c, col);
    draw_triangle(a, c, d, col);
}

fn corners(r: Rect) -> [Vec2; 4] {
    let k = r.h * 0.107;
    [
        vec2(r.x + k, r.y),
        vec2(r.right() + k, r.y),
        vec2(r.right() - k, r.bottom()),
        vec2(r.x - k, r.bottom()),
    ]
}

fn panel(r: Rect, c: Color) {
    let [a, b, d, e] = corners(r);
    quad(a, b, d, e, c);
}

fn outline(r: Rect, width: f32, col: Color) {
    let p = corners(r);
    for i in 0..4 {
        let (a, b) = (p[i], p[(i + 1) % 4]);
        draw_line(a.x, a.y, b.x, b.y, width, col);
    }
}

fn gradient(r: Rect, a: Color, b: Color, horizontal: bool) {
    let [x, y, w, h] = [r.x, r.y, r.w, r.h];
    let vertex = |x, y, c| Vertex::new(x, y, 0., 0., 0., c);
    let m = Mesh {
        vertices: vec![
            vertex(x, y, a),
            vertex(x + w, y, if horizontal { b } else { a }),
            vertex(x + w, y + h, b),
            vertex(x, y + h, if horizontal { a } else { b }),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    draw_mesh(&m);
}

// A short list of glyph sizes keeps the font atlases bounded during resizing.
fn font_size(size: f32) -> (u16, f32) {
    let pixels = match size as u32 {
        0..=17 => 18,
        18..=25 => 26,
        26..=37 => 38,
        38..=57 => 58,
        _ => 84,
    };
    (pixels, size / pixels as f32)
}

fn dimensions(font: &Font, s: &str, size: f32) -> TextDimensions {
    let (pixels, scale) = font_size(size);
    measure_text(s, Some(font), pixels, scale)
}

fn text(font: &Font, s: &str, p: Vec2, size: f32, col: Color) {
    let m = dimensions(font, s, size);
    let (font_size, font_scale) = font_size(size);
    let x = (p.x - m.width * 0.5).round();
    let y = (p.y - m.height * 0.5 + m.offset_y).round();
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size,
            font_scale,
            color: col,
            ..Default::default()
        },
    );
}

fn clock(millis: u32) -> String {
    let hundredths = millis / 10;
    format!(
        "{:02}:{:02}.{:02}",
        hundredths / 6000,
        (hundredths / 100) % 60,
        hundredths % 100
    )
}

fn star(p: Vec2, size: f32, color: Color) {
    let pt = |i: i32| {
        let (s, c) = (i as f32 * std::f32::consts::PI / 5.).sin_cos();
        p + vec2(s, -c) * size * if i % 2 == 0 { 0.54 } else { 0.234 }
    };
    for i in 0..10 {
        draw_triangle(p, pt(i), pt(i + 1), color);
    }
}

fn symbol(icon: Icon, p: Vec2, s: f32, c: Color) {
    let pt = |x: f32, y: f32| p + vec2(x, y) * s;
    let line = |a: Vec2, b: Vec2, w: f32| draw_line(a.x, a.y, b.x, b.y, w * s, c);
    let rect =
        |x: f32, y: f32, w: f32, h: f32| draw_rectangle(p.x + x * s, p.y + y * s, w * s, h * s, c);
    let dot = |x: f32, y: f32, r: f32, color| draw_circle(p.x + x * s, p.y + y * s, r * s, color);
    let tri = |a, b, d| draw_triangle(a, b, d, c);
    let arc = |r: f32, a: f32, b: f32, w: f32| {
        for i in 0..18 {
            let point = |i: i32| p + Vec2::from_angle(a + (b - a) * i as f32 / 18.) * s * r;
            line(point(i), point(i + 1), w);
        }
    };
    match icon {
        Icon::Star => star(p, s, c),
        Icon::Stopwatch => {
            arc(0.382, 0., std::f32::consts::TAU, 0.11);
            rect(-0.132, -0.577, 0.264, 0.12);
            line(p, pt(0.13, -0.205), 0.094);
        }
        Icon::Play => tri(pt(-0.32, -0.48), pt(0.441, 0.), pt(-0.32, 0.48)),
        Icon::Pause => {
            rect(-0.38, -0.47, 0.259, 0.94);
            rect(0.121, -0.47, 0.259, 0.94);
        }
        Icon::Close => {
            line(pt(-0.4, -0.4), pt(0.4, 0.4), 0.16);
            line(pt(0.4, -0.4), pt(-0.4, 0.4), 0.16);
        }
        Icon::Fullscreen => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    line(pt(x * 0.12, y * 0.412), pt(x * 0.47, y * 0.412), 0.12);
                    line(pt(x * 0.41, y * 0.42), pt(x * 0.41, y * 0.12), 0.12);
                }
            }
        }
        Icon::Audio(off) => {
            rect(-0.5, -0.168, 0.247, 0.336);
            tri(pt(-0.458, 0.), pt(-0.036, -0.413), pt(-0.036, 0.413));
            if off {
                line(pt(0.11, -0.182), pt(0.476, 0.182), 0.102);
                line(pt(0.11, 0.182), pt(0.476, -0.182), 0.102);
            } else {
                arc(0.226, -0.88, 0.88, 0.09);
                arc(0.439, -0.92, 0.92, 0.09);
            }
        }
        Icon::Music(off) => {
            dot(-0.325, 0.33, 0.152, c);
            dot(0.214, 0.233, 0.152, c);
            rect(-0.266, -0.308, 0.093, 0.631);
            rect(0.28, -0.412, 0.089, 0.65);
            quad(
                pt(-0.266, -0.332),
                pt(0.37, -0.468),
                pt(0.37, -0.27),
                pt(-0.266, -0.133),
                c,
            );
            if off {
                line(pt(-0.491, -0.453), pt(0.495, 0.482), 0.099);
            }
        }
        Icon::Arrow(dir) => {
            line(pt(-dir * 0.195, -0.4), pt(dir * 0.236, 0.045), 0.169);
            line(pt(-dir * 0.195, 0.4), pt(dir * 0.236, -0.045), 0.169);
        }
        Icon::Jump => {
            line(pt(-0.396, -0.022), pt(0.038, -0.439), 0.16);
            line(pt(0.396, -0.022), pt(-0.038, -0.439), 0.16);
            rect(-0.076, -0.33, 0.152, 0.72);
            rect(-0.34, 0.368, 0.68, 0.103);
        }
        Icon::Bottle => {
            rect(-0.089, -0.452, 0.178, 0.299);
            rect(-0.119, -0.52, 0.238, 0.095);
            quad(
                pt(-0.09, -0.263),
                pt(0.09, -0.263),
                pt(0.216, -0.093),
                pt(-0.216, -0.093),
                c,
            );
            rect(-0.216, -0.105, 0.432, 0.59);
            star(pt(0., 0.18), s * 0.325, rgb(SCARLET));
        }
        Icon::Crosshair => {
            draw_circle_lines(p.x, p.y, s * 0.358, s * 0.127, c);
            dot(0., 0., 0.061, c);
            for i in 0..4 {
                let d = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_2) * s;
                line(p + d * 0.175, p + d * 0.54, 0.095);
            }
        }
        Icon::Controller => {
            rect(-0.43, -0.304, 0.86, 0.515);
            for dir in [-1., 1.] {
                dot(dir * 0.369, -0.099, 0.214, c);
                line(pt(dir * 0.38, -0.099), pt(dir * 0.472, 0.255), 0.39);
                dot(dir * 0.461, 0.241, 0.193, c);
            }
            let d = rgb(INK);
            draw_rectangle(p.x - 0.455 * s, p.y - 0.081 * s, s * 0.31, s * 0.093, d);
            draw_rectangle(p.x - 0.349 * s, p.y - 0.187 * s, s * 0.095, s * 0.31, d);
            dot(0.359, -0.126, 0.066, d);
            dot(0.224, 0.032, 0.068, d);
        }
        Icon::Mountain => {
            tri(pt(-0.68, 0.36), pt(-0.089, -0.464), pt(0.435, 0.36));
            tri(pt(0.14, 0.36), pt(0.393, -0.17), pt(0.695, 0.36));
            draw_triangle(
                pt(-0.088, -0.218),
                pt(0.254, 0.28),
                pt(-0.017, 0.135),
                rgb(INK),
            );
        }
        Icon::Cup => {
            for dir in [-1., 1.] {
                line(pt(dir * 0.226, -0.339), pt(dir * 0.462, -0.339), 0.082);
                line(pt(dir * 0.441, -0.362), pt(dir * 0.427, -0.061), 0.073);
                line(pt(dir * 0.457, -0.092), pt(dir * 0.141, 0.109), 0.081);
            }
            rect(-0.279, -0.475, 0.558, 0.372);
            dot(0., -0.12, 0.278, c);
            rect(-0.064, 0.048, 0.128, 0.317);
            rect(-0.239, 0.311, 0.478, 0.094);
        }
    }
}
