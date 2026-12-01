use crate::{Icon, Layer::*};

pub fn circle_pound_sterling() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M5.738 8.978A2.3 1.265 -40 1 1 9.262 6.022A2.3 1.265 -40 1 1 5.738 8.978Z"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Line("M10 16V9.5a1 1 0 0 1 5 0"),
        Line("M8 12h4"),
        Line("M8 16h7"),
    ])
}
