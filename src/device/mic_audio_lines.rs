use crate::{Icon, Layer::*};

pub fn mic_audio_lines() -> Icon {
    Icon::new(&[
        Shadow("M9 22.3A3 0.6 0 1 1 15 22.3A3 0.6 0 1 1 9 22.3Z"),
        Body("M12 9h0a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h0a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2Z"),
        Highlight(
            "M11.319 12.166A0.702 0.386 -40 1 1 12.395 11.263A0.702 0.386 -40 1 1 11.319 12.166Z",
        ),
        Line("M10 3v2.341"),
        Line("M12 17v4"),
        Line("M14 5v.341"),
        Line("M18 5v13"),
        Line("M2 10v3"),
        Line("M22 10v3"),
        Line("M6 6v11"),
        Line("M9 21h6"),
        Line("M12 9h0a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h0a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2Z"),
    ])
}
