use crate::{Icon, Layer::*};

pub fn person_sitting() -> Icon {
    Icon::new(&[
        Line("M13 18h-2.959a3 3 0 01-2.959-2.507L6 9"),
        Line("M17 21v-6a1 1 0 00-1-1h-4.153a1 1 0 01-.986-.836L10 8"),
        Line("M9 4a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
