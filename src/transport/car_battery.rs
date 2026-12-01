use crate::{Icon, Layer::*};

pub fn car_battery() -> Icon {
    Icon::new(&[
        Shadow("M4.5 20.3A7.5 0.6 0 1 1 19.5 20.3A7.5 0.6 0 1 1 4.5 20.3Z"),
        Body("M4 7h16a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
        Highlight("M7.483 11.236A1.7 0.935 -40 1 1 10.088 9.05A1.7 0.935 -40 1 1 7.483 11.236Z"),
        Line("M14 13h4"),
        Line("M16 15v-4"),
        Line("M18 5v2"),
        Line("M6 13h4"),
        Line("M6 5v2"),
        Line("M4 7h16a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
    ])
}
