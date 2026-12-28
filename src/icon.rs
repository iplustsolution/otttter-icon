use std::fmt;

use crate::color::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layer {
    Body(&'static str),
    Shade(&'static str, f64),
    Dark(&'static str),
    Emboss(&'static str, f64),
    Rim(&'static str, f64),
    Line(&'static str),
    Thin(&'static str),
    Dot(&'static str),
    Solid(&'static str),
    Contrast(&'static str, f64),
    Highlight(&'static str),
    Shadow(&'static str),
    Paint(&'static str, &'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    layers: &'static [Layer],
    width: f64,
    height: f64,
    size: u32,
    color: String,
    stroke: Option<String>,
    stroke_width: f64,
    fill: Option<String>,
    accent: Option<String>,
    highlight: Option<String>,
    shadow: Option<String>,
    background: Option<String>,
    radius: f64,
    padding: Option<f64>,
    flat: bool,
    class: Option<String>,
    motion: Option<&'static str>,
    title: Option<String>,
}

struct Fingerprint(u64);

impl fmt::Write for Fingerprint {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
        Ok(())
    }
}

impl Icon {
    pub fn new(layers: &'static [Layer]) -> Icon {
        Icon::framed(24.0, 24.0, layers)
    }

    pub fn framed(width: f64, height: f64, layers: &'static [Layer]) -> Icon {
        Icon {
            layers,
            width,
            height,
            size: 24,
            color: "currentColor".to_string(),
            stroke: None,
            stroke_width: 2.0,
            fill: None,
            accent: None,
            highlight: None,
            shadow: None,
            background: None,
            radius: 0.22,
            padding: None,
            flat: false,
            class: None,
            motion: None,
            title: None,
        }
    }

    pub fn size(mut self, size: u32) -> Icon {
        self.size = size;
        self
    }

    pub fn color(mut self, color: impl Into<String>) -> Icon {
        self.color = color.into();
        self
    }

    pub fn stroke(mut self, color: impl Into<String>) -> Icon {
        self.stroke = Some(color.into());
        self
    }

    pub fn stroke_width(mut self, width: f64) -> Icon {
        self.stroke_width = width;
        self
    }

    pub fn fill(mut self, color: impl Into<String>) -> Icon {
        self.fill = Some(color.into());
        self
    }

    pub fn accent(mut self, color: impl Into<String>) -> Icon {
        self.accent = Some(color.into());
        self
    }

    pub fn highlight(mut self, color: impl Into<String>) -> Icon {
        self.highlight = Some(color.into());
        self
    }

    pub fn shadow(mut self, color: impl Into<String>) -> Icon {
        self.shadow = Some(color.into());
        self
    }

    pub fn background(mut self, color: impl Into<String>) -> Icon {
        self.background = Some(color.into());
        self
    }

    pub fn radius(mut self, radius: f64) -> Icon {
        self.radius = radius;
        self
    }

    pub fn padding(mut self, padding: f64) -> Icon {
        self.padding = Some(padding);
        self
    }

    pub fn flat(mut self) -> Icon {
        self.flat = true;
        self
    }

    pub fn class(mut self, class: impl Into<String>) -> Icon {
        self.class = Some(class.into());
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Icon {
        self.title = Some(title.into());
        self
    }

    pub fn spin(mut self) -> Icon {
        self.motion = Some("motion-safe:animate-spin");
        self
    }

    pub fn pulse(mut self) -> Icon {
        self.motion = Some("motion-safe:animate-pulse");
        self
    }

    fn id(&self) -> String {
        let mut print = Fingerprint(0xcbf2_9ce4_8422_2325);
        match fmt::write(&mut print, format_args!("{self:?}")) {
            Ok(()) => format!("oi{:016x}", print.0),
            Err(_) => String::from("oi"),
        }
    }

    fn render(&self) -> String {
        let main = Color::parse(&self.color);
        let ink = Color::parse(self.stroke.as_deref().unwrap_or(&self.color));
        let body = Color::parse(self.fill.as_deref().unwrap_or(&self.color));
        let light = main.light();
        let small = self.size < 18;
        let depth = !small && !self.flat;
        let scale = if small { 0.7 } else { 1.0 };
        let accent = Color::parse(self.accent.as_deref().unwrap_or(if light { "#E3141C" } else { "#FFFFFF" }));
        let tint = self.highlight.clone().unwrap_or_else(|| if light { main.mix(0.0, 0.35) } else { "#ffffff".to_string() });
        let id = if self.flat { String::new() } else { self.id() };
        let title = self.title.as_ref().filter(|title| !title.trim().is_empty());
        let width = self.stroke_width;
        let mut made: Vec<String> = Vec::new();
        let mut gradients = String::new();
        let mut shapes = String::new();
        let mut gradient = |name: &str, radial: bool, stops: &[(f64, String, f64)]| {
            let key = format!("{id}{name}");
            if !made.contains(&key) {
                let stops: String = stops.iter().map(|(offset, color, opacity)| element("stop", &[("offset", num(*offset)), ("stop-color", color.clone()), ("stop-opacity", num(*opacity))], "")).collect();
                gradients.push_str(&if radial {
                    element("radialGradient", &[("id", key.clone())], &stops)
                } else {
                    element("linearGradient", &[("id", key.clone()), ("x1", "0".into()), ("y1", "0".into()), ("x2", "0".into()), ("y2", "1".into())], &stops)
                });
                made.push(key.clone());
            }
            format!("url(#{key})")
        };
        for layer in self.layers {
            let shape = match *layer {
                Layer::Body(d) if self.flat => self.fill.as_ref().map(|_| filled(d, body.hex(), body.alpha)),
                Layer::Body(d) => {
                    let top = if light { 0.42 } else { 0.34 } * scale * body.alpha;
                    let bottom = if light { 0.2 } else { 0.13 } * scale * body.alpha;
                    Some(filled(d, gradient("b", false, &[(0.0, body.hex(), top), (1.0, body.hex(), bottom)]), 1.0))
                }
                Layer::Shade(d, opacity) if !self.flat => Some(filled(d, body.hex(), opacity * scale * body.alpha)),
                Layer::Dark(d) if !self.flat => Some(filled(d, "#000000".to_string(), if light { 0.12 } else { 0.2 })),
                Layer::Line(d) => Some(stroked(d, ink.hex(), width, ink.alpha)),
                Layer::Emboss(d, opacity) if depth => Some(stroked(d, ink.hex(), width * 0.6, opacity * ink.alpha)),
                Layer::Thin(d) => Some(stroked(d, ink.hex(), width * 0.7, ink.alpha)),
                Layer::Dot(d) => Some(filled(d, ink.hex(), ink.alpha)),
                Layer::Solid(d) => {
                    let paint = if self.flat { main.hex() } else { gradient("s", false, &[(0.0, main.mix(255.0, if light { 0.0 } else { 0.1 }), main.alpha), (1.0, main.mix(0.0, if light { 0.1 } else { 0.18 }), main.alpha)]) };
                    let opacity = num(if self.flat { main.alpha } else { 1.0 });
                    Some(element("path", &[("d", d.into()), ("fill", paint.clone()), ("fill-opacity", opacity.clone()), ("stroke", paint), ("stroke-width", num(width)), ("stroke-opacity", opacity), ("stroke-linecap", "round".into()), ("stroke-linejoin", "round".into())], ""))
                }
                Layer::Contrast(d, factor) => Some(stroked(d, accent.hex(), width * factor, accent.alpha)),
                Layer::Rim(d, opacity) if depth => Some(stroked(d, accent.hex(), width * 0.6, opacity * accent.alpha)),
                Layer::Highlight(d) if depth => {
                    let peak = if light { 0.3 } else { 0.6 };
                    Some(filled(d, gradient("h", true, &[(0.0, tint.clone(), peak), (0.6, tint.clone(), peak * 0.55), (1.0, tint.clone(), 0.0)]), 1.0))
                }
                Layer::Shadow(d) if depth => {
                    let (color, opacity) = match self.shadow.as_deref().map(Color::parse) {
                        Some(shade) => (shade.hex(), 0.16 * shade.alpha),
                        None if light => ("#000000".to_string(), 0.16),
                        None => (main.hex(), 0.16 * main.alpha),
                    };
                    Some(filled(d, color, opacity))
                }
                Layer::Paint(d, color) => Some(element("path", &[("d", d.into()), ("fill", color.into())], "")),
                _ => None,
            };
            shapes.extend(shape);
        }
        let backdrop = self.background.as_deref().map(Color::parse);
        let pad = self.padding.unwrap_or(if backdrop.is_some() { 0.25 } else { 0.0 }) * self.width.max(self.height);
        let (left, top, wide, tall) = (-pad, -pad, self.width + pad * 2.0, self.height + pad * 2.0);
        let mut inner = String::new();
        if let Some(title) = title {
            inner.push_str(&format!("<title>{}</title>", escape(title)));
        }
        if !gradients.is_empty() {
            inner.push_str(&element("defs", &[], &gradients));
        }
        if let Some(color) = backdrop {
            let corner = self.radius.clamp(0.0, 0.5) * wide.min(tall);
            inner.push_str(&element("rect", &[("x", num(left)), ("y", num(top)), ("width", num(wide)), ("height", num(tall)), ("rx", num(corner)), ("fill", color.hex()), ("fill-opacity", num(color.alpha))], ""));
        }
        inner.push_str(&shapes);
        let mut attrs = vec![
            ("xmlns", "http://www.w3.org/2000/svg".to_string()),
            ("width", self.size.to_string()),
            ("height", self.size.to_string()),
            ("viewBox", format!("{} {} {} {}", num(left), num(top), num(wide), num(tall))),
            ("overflow", "visible".to_string()),
            ("focusable", "false".to_string()),
        ];
        match title {
            Some(title) => attrs.extend([("role", "img".to_string()), ("aria-label", title.clone())]),
            None => attrs.push(("aria-hidden", "true".to_string())),
        }
        let classes: Vec<&str> = self.class.as_deref().into_iter().chain(self.motion).collect();
        if !classes.is_empty() {
            attrs.push(("class", classes.join(" ")));
        }
        element("svg", &attrs, &inner)
    }
}

fn element(name: &str, attrs: &[(&str, String)], inner: &str) -> String {
    let attrs: String = attrs.iter().map(|(key, value)| format!(" {key}=\"{}\"", escape(value))).collect();
    if inner.is_empty() && name != "svg" {
        format!("<{name}{attrs}/>")
    } else {
        format!("<{name}{attrs}>{inner}</{name}>")
    }
}

fn filled(d: &str, fill: String, opacity: f64) -> String {
    element("path", &[("d", d.into()), ("fill", fill), ("fill-opacity", num(opacity))], "")
}

fn stroked(d: &str, stroke: String, width: f64, opacity: f64) -> String {
    element("path", &[("d", d.into()), ("fill", "none".into()), ("stroke", stroke), ("stroke-width", num(width)), ("stroke-opacity", num(opacity)), ("stroke-linecap", "round".into()), ("stroke-linejoin", "round".into())], "")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn num(value: f64) -> String {
    let rounded = (value * 1000.0).round() / 1000.0;
    if rounded == 0.0 { "0".to_string() } else { rounded.to_string() }
}

impl fmt::Display for Icon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}
