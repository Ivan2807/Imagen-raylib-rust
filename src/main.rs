use raylib::prelude::*;

fn main() {
    let image_width = 100;
    let image_height = 100;

    let mut new_image = Image::gen_image_color(
        image_width,
        image_height,
        Color::ORANGE,
    );

    let pixel_position_x = 50;
    let pixel_position_y = 50;

    new_image.draw_pixel(
        pixel_position_x,
        pixel_position_y,
        Color::BLUE,
    );

    let output_file_path = "output_image.png";
    new_image.export_image(output_file_path);

    println!("Image exported to {}", output_file_path);
}