use read_vk6::read_vk6;
use ndarray_npy::write_npy;
use image::RgbImage;
use std::path::Path;
use std::fs;

#[test]
fn test_extract_and_write_outputs() {
    let vk6_path = Path::new("tests/data/sample.vk6");
    assert!(vk6_path.exists(), "Place a vk6 file at tests/data/sample.vk6");

    let surf = read_vk6(vk6_path, true).expect("read_vkx failed");

    // create output directory if it doesn't exist
    fs::create_dir_all("tests/out").expect("failed to create output directory");

    // write height .npy
    write_npy("tests/out/height.npy", &surf.height).expect("writing height.npy failed");

    println!("Height map shape: {:?}", surf.height.dim());
    println!("RGB image present: {}", surf.rgb_image.is_some());
    println!("\n=== Metadata ===");
    println!("Title: {:?}", surf.metadata.title);
    println!("Lens: {:?}", surf.metadata.lens_name);
    println!("Timestamp: {:?}", surf.metadata.timestamp);
    println!("Optical zoom: {:?}", surf.metadata.optical_zoom);
    println!("Objective magnification: {:?}", surf.metadata.objective_magnification);
    println!("\n=== Measurement Settings ===");
    println!("Run mode: {:?}", surf.metadata.run_mode);
    println!("Peak mode: {:?}", surf.metadata.peak_mode);
    println!("Speed: {:?}", surf.metadata.speed);
    println!("Sharpening level: {:?}", surf.metadata.sharpening_level);
    println!("\n=== Optical Settings ===");
    println!("Lens ID: {:?}", surf.metadata.lens_id);
    println!("Numerical aperture: {:?}", surf.metadata.num_aperture);
    println!("ND filter: {:?}", surf.metadata.nd_filter);
    println!("Light filter type: {:?}", surf.metadata.light_filter_type);
    println!("\n=== Camera Settings ===");
    println!("PMT gain mode: {:?}", surf.metadata.pmt_gain_mode);
    println!("PMT gain: {:?}", surf.metadata.pmt_gain);
    println!("PMT gain 2: {:?}", surf.metadata.pmt_gain_2);
    println!("Camera gain: {:?}", surf.metadata.camera_gain);
    println!("Shutter speed mode: {:?}", surf.metadata.shutter_speed_mode);
    println!("Shutter speed: {:?}", surf.metadata.shutter_speed);
    println!("White balance mode: {:?}", surf.metadata.white_balance_mode);
    println!("White balance R/B: {:?}/{:?}", surf.metadata.white_balance_red, surf.metadata.white_balance_blue);
    println!("\n=== Resolution ===");
    println!("X length per pixel: {:?} pm", surf.metadata.x_length_per_pixel);
    println!("Y length per pixel: {:?} pm", surf.metadata.y_length_per_pixel);
    println!("Z length per digit: {:?} pm", surf.metadata.z_length_per_digit);
    println!("Step X: {} µm/pixel", surf.step_x);
    println!("Step Y: {} µm/pixel", surf.step_y);
    println!("\n=== Bit Depth ===");
    println!("Height effective bit depth: {:?}", surf.metadata.height_effective_bit_depth);
    println!("Light effective bit depth: {:?}", surf.metadata.light_effective_bit_depth);

    // if rgb present, write png
    if let Some(rgb) = surf.rgb_image {
        let (h, w, _) = rgb.dim();
        let mut img: RgbImage = RgbImage::new(w as u32, h as u32);
        for y in 0..h {
            for x in 0..w {
                let px = image::Rgb([rgb[(y, x, 0)], rgb[(y, x, 1)], rgb[(y, x, 2)]]);
                img.put_pixel(x as u32, y as u32, px);
            }
        }
        img.save("tests/out/rgb.png").expect("saving rgb.png failed");
    }
}
