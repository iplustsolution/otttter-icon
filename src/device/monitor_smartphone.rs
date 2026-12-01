use crate::{Icon, Layer::*};

pub fn monitor_smartphone() -> Icon {
    Icon::new(&[
        Shadow("M15.5 22.3A3 0.6 0 1 1 21.5 22.3A3 0.6 0 1 1 15.5 22.3Z"),
        Body("M17 9h3a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-3a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
        Highlight(
            "M16.918 13.436A0.9 0.495 -40 1 1 18.297 12.279A0.9 0.495 -40 1 1 16.918 13.436Z",
        ),
        Line("M10 14v4"),
        Line("M18 5a2 2 0 00-2-2H4a2 2 0 00-2 2v7a2 2 0 002 2h7"),
        Line("M7 18h4"),
        Line("M17 9h3a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-3a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
    ])
}
