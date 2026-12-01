use crate::{Icon, Layer::*};

pub fn list_clock() -> Icon {
    Icon::new(&[
        Shadow("M12.8 21.3A4.2 0.6 0 1 1 21.2 21.3A4.2 0.6 0 1 1 12.8 21.3Z"),
        Body("M12 15a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
        Highlight(
            "M13.958 13.588A1.36 0.748 -40 1 1 16.042 11.84A1.36 0.748 -40 1 1 13.958 13.588Z",
        ),
        Line("M17 13.5v1.7l1 .625"),
        Line("M3 12h5.341"),
        Line("M3 19h5.462"),
        Line("M3 5h18"),
        Line("M12 15a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
    ])
}
