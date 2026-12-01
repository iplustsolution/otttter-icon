use crate::{Icon, Layer::*};

pub fn venus_and_mars() -> Icon {
    Icon::new(&[
        Shadow("M7.8 23.1A4.2 0.6 0 1 1 16.2 23.1A4.2 0.6 0 1 1 7.8 23.1Z"),
        Body("M7 11a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
        Highlight("M9.53 10.16A1.36 0.748 -40 1 1 11.613 8.412A1.36 0.748 -40 1 1 9.53 10.16Z"),
        Line("M10 20h4"),
        Line("M12 16v6"),
        Line("M17 2h4v4"),
        Line("m21 2-5.46 5.46"),
        Line("M7 11a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
    ])
}
