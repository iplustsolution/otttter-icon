use crate::{Icon, Layer::*};

pub fn file_text_sparkles() -> Icon {
    Icon::new(&[
        Shadow("M13.75 23.1A3 0.6 0 1 1 19.75 23.1A3 0.6 0 1 1 13.75 23.1Z"),
        Body("M14.25 7.125L14 7L14 3.5L15 2.5L17.625 5L19.5 6.875L18.5 8L15 8Z"),
        Line("M10 9H8"),
        Line("M12.536 22H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8"),
        Line("M13.5 17H8"),
        Line("M15 8a1 1 0 0 1-1-1V2a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8z"),
        Line("M16 13H8"),
        Line("M18 22v-4"),
        Line("M20 20h-4"),
        Line("M20 8v1.127"),
        Line("M21 13v2"),
        Line("M22 14h-2"),
    ])
}
