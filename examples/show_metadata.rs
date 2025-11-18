// Example: Display all extracted metadata from a VK6 file
// This demonstrates the comprehensive metadata extraction capabilities

use read_vk6::read_vk6;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new("tests/data/sample.vk6");
    
    if !path.exists() {
        eprintln!("Error: Please place a VK6 file at {:?}", path);
        eprintln!("You can obtain VK6 files from Keyence VK-X series microscopes");
        return Ok(());
    }

    // Read the VK6 file with RGB image
    println!("Reading VK6 file...");
    let surface = read_vk6(path, true)?;

    // Display quick summary
    println!("\n{}", surface.metadata.summary());

    // Display comprehensive metadata
    println!("\n=== COMPREHENSIVE METADATA ===\n");

    println!("Basic Information:");
    println!("  Title: {:?}", surface.metadata.title);
    println!("  Lens Name: {:?}", surface.metadata.lens_name);
    println!("  Timestamp: {:?}", surface.metadata.timestamp);
    println!("  UTC Offset: {:?}", surface.metadata.diff_from_utc);

    println!("\nImage Attributes:");
    println!("  Image Attributes: {:?}", surface.metadata.img_attributes);
    println!("  User Interface Mode: {:?}", surface.metadata.user_interface_mode);
    println!("  Color Composite Mode: {:?}", surface.metadata.color_composite_mode);
    println!("  Image Layer Number: {:?}", surface.metadata.img_layer_number);
    println!("  Omit Color Image: {:?}", surface.metadata.omit_color_img);

    println!("\nMeasurement Modes:");
    println!("  Run Mode: {:?}", surface.metadata.run_mode);
    println!("  Peak Mode: {:?}", surface.metadata.peak_mode);
    println!("  Sharpening Level: {:?}", surface.metadata.sharpening_level);
    println!("  Speed: {:?}", surface.metadata.speed);
    println!("  Distance: {:?}", surface.metadata.distance);
    println!("  Pitch: {:?}", surface.metadata.pitch);

    println!("\nOptical Settings:");
    println!("  Optical Zoom: {:?}", surface.metadata.optical_zoom);
    println!("  Objective Magnification: {:?}", surface.metadata.objective_magnification);
    println!("  Lens ID: {:?}", surface.metadata.lens_id);
    println!("  Numerical Aperture: {:?}", surface.metadata.num_aperture);
    println!("  Head Type: {:?}", surface.metadata.head_type);

    println!("\nLine Measurement:");
    println!("  Number of Lines: {:?}", surface.metadata.number_of_lines);
    println!("  Line 0 Position: {:?}", surface.metadata.line0_position);

    println!("\nPMT Settings:");
    println!("  PMT Gain Mode: {:?}", surface.metadata.pmt_gain_mode);
    println!("  PMT Gain: {:?}", surface.metadata.pmt_gain);
    println!("  PMT Gain 2: {:?}", surface.metadata.pmt_gain_2);
    println!("  PMT Offset: {:?}", surface.metadata.pmt_offset);

    println!("\nFilter Settings:");
    println!("  ND Filter: {:?}", surface.metadata.nd_filter);
    println!("  Light Filter Type: {:?}", surface.metadata.light_filter_type);

    println!("\nShutter & Exposure:");
    println!("  Persist Count: {:?}", surface.metadata.persist_count);
    println!("  Shutter Speed Mode: {:?}", surface.metadata.shutter_speed_mode);
    println!("  Shutter Speed: {:?}", surface.metadata.shutter_speed);

    println!("\nWhite Balance & Color:");
    println!("  White Balance Mode: {:?}", surface.metadata.white_balance_mode);
    println!("  White Balance Red: {:?}", surface.metadata.white_balance_red);
    println!("  White Balance Blue: {:?}", surface.metadata.white_balance_blue);
    println!("  Camera Gain: {:?}", surface.metadata.camera_gain);

    println!("\nCompensation:");
    println!("  Plane Compensation: {:?}", surface.metadata.plane_compensation);

    println!("\nUnits & Decimal Places:");
    println!("  XY Length Unit: {:?}", surface.metadata.xy_length_unit);
    println!("  Z Length Unit: {:?}", surface.metadata.z_length_unit);
    println!("  XY Decimal Place: {:?}", surface.metadata.xy_decimal_place);
    println!("  Z Decimal Place: {:?}", surface.metadata.z_decimal_place);

    println!("\nResolution (raw values in picometers):");
    println!("  X Length per Pixel: {:?} pm", surface.metadata.x_length_per_pixel);
    println!("  Y Length per Pixel: {:?} pm", surface.metadata.y_length_per_pixel);
    println!("  Z Length per Digit: {:?} pm", surface.metadata.z_length_per_digit);

    println!("\nResolution (calculated in micrometers):");
    println!("  Step X: {:.6} µm/pixel", surface.step_x);
    println!("  Step Y: {:.6} µm/pixel", surface.step_y);
    if let Some(z_len) = surface.metadata.z_length_per_digit {
        println!("  Step Z: {:.6} µm/digit", z_len as f64 * 1e-6);
    }

    println!("\nGamma Correction:");
    println!("  Gamma Reverse: {:?}", surface.metadata.gamma_reverse);
    println!("  Gamma: {:?}", surface.metadata.gamma);
    println!("  Gamma Correction Offset: {:?}", surface.metadata.gamma_correction_offset);

    println!("\nCCD Settings:");
    println!("  CCD BW Offset: {:?}", surface.metadata.ccd_bw_offset);

    println!("\nLight LUT (Look-Up Table):");
    println!("  Light LUT Mode: {:?}", surface.metadata.light_lut_mode);
    println!("  LUT Point 0: In={:?}, Out={:?}", surface.metadata.light_lut_in0, surface.metadata.light_lut_out0);
    println!("  LUT Point 1: In={:?}, Out={:?}", surface.metadata.light_lut_in1, surface.metadata.light_lut_out1);
    println!("  LUT Point 2: In={:?}, Out={:?}", surface.metadata.light_lut_in2, surface.metadata.light_lut_out2);
    println!("  LUT Point 3: In={:?}, Out={:?}", surface.metadata.light_lut_in3, surface.metadata.light_lut_out3);
    println!("  LUT Point 4: In={:?}, Out={:?}", surface.metadata.light_lut_in4, surface.metadata.light_lut_out4);

    println!("\nPosition:");
    println!("  Upper Position: {:?}", surface.metadata.upper_position);
    println!("  Lower Position: {:?}", surface.metadata.lower_position);

    println!("\nEffective Bit Depth:");
    println!("  Light Effective Bit Depth: {:?}", surface.metadata.light_effective_bit_depth);
    println!("  Height Effective Bit Depth: {:?}", surface.metadata.height_effective_bit_depth);

    println!("\n=== DATA SUMMARY ===");
    println!("Height map shape: {:?}", surface.height.dim());
    println!("Height map min: {:.6} µm", surface.height.iter().fold(f64::INFINITY, |a, &b| a.min(b)));
    println!("Height map max: {:.6} µm", surface.height.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b)));
    println!("RGB image present: {}", surface.rgb_image.is_some());
    if let Some(ref rgb) = surface.rgb_image {
        println!("RGB image shape: {:?}", rgb.dim());
    }

    Ok(())
}
