use crate::{Icon, Layer::*};

pub fn circle_speed_lines() -> Icon {
    Icon::new(&[
        Shadow("M10.96 19.3A5.04 0.6 0 1 1 21.04 19.3A5.04 0.6 0 1 1 10.96 19.3Z"),
        Body("M10 12a6 6 0 1 0 12 0a6 6 0 1 0 -12 0Z"),
        Highlight("M12.912 10.95A1.7 0.935 -40 1 1 15.517 8.764A1.7 0.935 -40 1 1 12.912 10.95Z"),
        Line("M6 12H2"),
        Line("M7.338 17 L4 17"),
        Line("M7.338 7 L3.5 7"),
        Line("M10 12a6 6 0 1 0 12 0a6 6 0 1 0 -12 0Z"),
    ])
}
