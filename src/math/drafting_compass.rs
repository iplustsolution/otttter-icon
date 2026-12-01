use crate::{Icon, Layer::*};

pub fn drafting_compass() -> Icon {
    Icon::new(&[
        Shadow("M9 22.3A3 0.6 0 1 1 15 22.3A3 0.6 0 1 1 9 22.3Z"),
        Body("M10 5a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("m12.99 6.74 1.93 3.44"),
        Line("M19.136 12a10 10 0 0 1-14.271 0"),
        Line("m21 21-2.16-3.84"),
        Line("m3 21 8.02-14.26"),
        Line("M10 5a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
