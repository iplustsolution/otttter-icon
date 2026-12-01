#[derive(Clone)]
pub struct Color {
    raw: String,
    rgb: Option<[f64; 3]>,
    pub alpha: f64,
}

impl Color {
    pub fn parse(input: &str) -> Color {
        let raw = input.trim().to_string();
        let lowered = raw.to_ascii_lowercase();
        let value = match lowered.as_str() {
            "white" => "#ffffff",
            "black" => "#000000",
            "transparent" => "#00000000",
            other => other,
        };
        let (rgb, alpha) = rgb_function(value).or_else(|| hex(value)).map_or((None, 1.0), |(rgb, alpha)| (Some(rgb), alpha));
        Color { raw, rgb, alpha }
    }

    pub fn hex(&self) -> String {
        self.rgb.map_or_else(|| self.raw.clone(), |[r, g, b]| to_hex(r, g, b))
    }

    pub fn mix(&self, target: f64, amount: f64) -> String {
        self.rgb.map_or_else(|| self.raw.clone(), |[r, g, b]| to_hex(r + (target - r) * amount, g + (target - g) * amount, b + (target - b) * amount))
    }

    pub fn light(&self) -> bool {
        self.rgb.is_some_and(|[r, g, b]| (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0 > 0.72)
    }
}

fn rgb_function(value: &str) -> Option<([f64; 3], f64)> {
    let inner = value.strip_prefix("rgba(").or_else(|| value.strip_prefix("rgb(")).and_then(|rest| rest.strip_suffix(')'))?;
    let parts: Vec<f64> = inner.split(',').map(|part| part.trim().parse().unwrap_or(0.0)).collect();
    let part = |at: usize| parts.get(at).copied().unwrap_or(0.0);
    Some(([part(0), part(1), part(2)], parts.get(3).copied().unwrap_or(1.0)))
}

fn hex(value: &str) -> Option<([f64; 3], f64)> {
    let digits = value.strip_prefix('#')?;
    if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let full: String = if digits.len() <= 4 { digits.chars().flat_map(|c| [c, c]).collect() } else { digits.to_string() };
    if full.len() != 6 && full.len() != 8 {
        return None;
    }
    let channel = |from: usize| u8::from_str_radix(&full[from..from + 2], 16).map_or(0.0, f64::from);
    let alpha = if full.len() == 8 { channel(6) / 255.0 } else { 1.0 };
    Some(([channel(0), channel(2), channel(4)], alpha))
}

fn to_hex(r: f64, g: f64, b: f64) -> String {
    let channel = |v: f64| (v + 0.5).floor().clamp(0.0, 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", channel(r), channel(g), channel(b))
}
