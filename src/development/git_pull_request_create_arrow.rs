use crate::{Icon, Layer::*};

pub fn git_pull_request_create_arrow() -> Icon {
    Icon::new(&[
        Shadow("M2 22.3A3 0.6 0 1 1 8 22.3A3 0.6 0 1 1 2 22.3Z"),
        Body("M2 6a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight("M3.596 5.721A0.9 0.495 -40 1 1 4.975 4.564A0.9 0.495 -40 1 1 3.596 5.721Z"),
        Line("M2 6a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Line("M5 9v12"),
        Line("m15 9-3-3 3-3"),
        Line("M12 6h5a2 2 0 0 1 2 2v3"),
        Line("M19 15v6"),
        Line("M22 18h-6"),
    ])
}
