use crate::{Icon, Layer::*};

pub fn table_columns_split() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A3 0.6 0 1 1 10.5 23.1A3 0.6 0 1 1 4.5 23.1Z"),
        Body("M9.25 3.875L10 4.625L10 8L9 9L6 9L5.5 8.375L5 8L5 4L6 3L8.375 3Z"),
        Body("M5 13.875L5 10L6 9L9 9L10 10.125L10 14L9 15L6 15Z"),
        Body("M5 18.875L5 16L6 15L9 15L10 16L10 17.125L10 19.375L8.375 21L6 21L5 20Z"),
        Highlight("M6.382 11.721A0.9 0.495 -40 1 1 7.761 10.564A0.9 0.495 -40 1 1 6.382 11.721Z"),
        Highlight("M6.382 5.721A0.9 0.495 -40 1 1 7.761 4.564A0.9 0.495 -40 1 1 6.382 5.721Z"),
        Line("M14 14v2"),
        Line("M14 20v2"),
        Line("M14 2v2"),
        Line("M14 8v2"),
        Line("M2 15h8"),
        Line("M2 3h6a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H2"),
        Line("M2 9h8"),
        Line("M22 15h-4"),
        Line("M22 3h-2a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h2"),
        Line("M22 9h-4"),
        Line("M5 3v18"),
    ])
}
