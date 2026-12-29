use barcodes::{
    common::{traits::BarcodeEncoder, types::Encoded},
    twod::datamatrix::DataMatrix,
};
use maud::{Html, html};

pub fn data_matrix_svg(id: i64) -> Html {
    let mut buf = [false; 16 * 16]; // sufficient for any i64
    let Encoded::Matrix { width, height } =
        DataMatrix::encode_into(&id.to_string(), &mut buf).expect("i64 fits 16 * 16 buffer.")
    else {
        unreachable!()
    };

    let mut path = String::new();
    for y in 0..height {
        for x in 0..width {
            if buf[y * width + x] {
                path += &format!("M{x} {y}h1v1h-1z");
            }
        }
    }

    let view_box = format!("-1 -1 {} {}", width + 2, height + 2);
    html! {
        svg xmlns="http://www.w3.org/2000/svg" viewBox=(view_box) shape-rendering="crispEdges" {
            path d=(path) {}
        }
    }
}
