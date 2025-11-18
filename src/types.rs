use chrono::NaiveDateTime;
use ndarray::{Array2, Array3};
use std::collections::HashMap;

/// Complete metadata extracted from VK6/VK7 files
/// Based on LAYOUT_MEASUREMENT_CONDITIONS from Surfalize
#[derive(Debug, Clone)]
pub struct Metadata {
    // String data
    pub title: Option<String>,
    pub lens_name: Option<String>,
    
    // Timestamp
    pub timestamp: Option<NaiveDateTime>,
    pub diff_from_utc: Option<i32>,
    
    // Image attributes
    pub img_attributes: Option<u32>,
    pub user_interface_mode: Option<u32>,
    pub color_composite_mode: Option<u32>,
    pub img_layer_number: Option<u32>,
    
    // Measurement modes
    pub run_mode: Option<u32>,
    pub peak_mode: Option<u32>,
    pub sharpening_level: Option<u32>,
    pub speed: Option<u32>,
    pub distance: Option<u32>,
    pub pitch: Option<u32>,
    
    // Optical settings
    pub optical_zoom: Option<f64>,
    pub objective_magnification: Option<f64>,
    pub lens_id: Option<u32>,
    pub num_aperture: Option<u32>,
    pub head_type: Option<u32>,
    
    // Line measurement
    pub number_of_lines: Option<u32>,
    pub line0_position: Option<u32>,
    
    // PMT (Photomultiplier Tube) settings
    pub pmt_gain_mode: Option<u32>,
    pub pmt_gain: Option<u32>,
    pub pmt_gain_2: Option<u32>,
    pub pmt_offset: Option<u32>,
    
    // Filter settings
    pub nd_filter: Option<u32>,
    pub light_filter_type: Option<u32>,
    
    // Shutter and exposure
    pub persist_count: Option<u32>,
    pub shutter_speed_mode: Option<u32>,
    pub shutter_speed: Option<u32>,
    
    // White balance and color
    pub white_balance_mode: Option<u32>,
    pub white_balance_red: Option<u32>,
    pub white_balance_blue: Option<u32>,
    pub camera_gain: Option<u32>,
    pub omit_color_img: Option<u32>,
    
    // Compensation
    pub plane_compensation: Option<u32>,
    
    // Units and decimal places
    pub xy_length_unit: Option<u32>,
    pub z_length_unit: Option<u32>,
    pub xy_decimal_place: Option<u32>,
    pub z_decimal_place: Option<u32>,
    
    // Length per pixel/digit (in picometers)
    pub x_length_per_pixel: Option<u32>,
    pub y_length_per_pixel: Option<u32>,
    pub z_length_per_digit: Option<u32>,
    
    // Gamma correction
    pub gamma_reverse: Option<u32>,
    pub gamma: Option<u32>,
    pub gamma_correction_offset: Option<u32>,
    
    // CCD settings
    pub ccd_bw_offset: Option<u32>,
    
    // Light LUT (Look-Up Table)
    pub light_lut_mode: Option<u32>,
    pub light_lut_in0: Option<u32>,
    pub light_lut_out0: Option<u32>,
    pub light_lut_in1: Option<u32>,
    pub light_lut_out1: Option<u32>,
    pub light_lut_in2: Option<u32>,
    pub light_lut_out2: Option<u32>,
    pub light_lut_in3: Option<u32>,
    pub light_lut_out3: Option<u32>,
    pub light_lut_in4: Option<u32>,
    pub light_lut_out4: Option<u32>,
    
    // Position
    pub upper_position: Option<u32>,
    pub lower_position: Option<u32>,
    
    // Effective bit depth
    pub light_effective_bit_depth: Option<u32>,
    pub height_effective_bit_depth: Option<u32>,
    
    // Additional raw data for future use
    pub extra: HashMap<String, String>,
}

impl Metadata {
    /// Get a summary of the most important metadata fields as a formatted string
    pub fn summary(&self) -> String {
        let mut s = String::new();
        s.push_str("=== VK6 File Metadata ===\n");
        
        if let Some(ref title) = self.title {
            s.push_str(&format!("Title: {}\n", title));
        }
        if let Some(ref lens) = self.lens_name {
            s.push_str(&format!("Lens: {}\n", lens));
        }
        if let Some(ref ts) = self.timestamp {
            s.push_str(&format!("Timestamp: {}\n", ts));
        }
        if let Some(zoom) = self.optical_zoom {
            s.push_str(&format!("Optical Zoom: {}x\n", zoom));
        }
        if let Some(mag) = self.objective_magnification {
            s.push_str(&format!("Objective Magnification: {}x\n", mag));
        }
        
        s.push_str("\nMeasurement Settings:\n");
        if let Some(mode) = self.run_mode {
            s.push_str(&format!("  Run Mode: {}\n", mode));
        }
        if let Some(speed) = self.speed {
            s.push_str(&format!("  Speed: {}\n", speed));
        }
        if let Some(sharpening) = self.sharpening_level {
            s.push_str(&format!("  Sharpening Level: {}\n", sharpening));
        }
        
        s.push_str("\nResolution:\n");
        if let Some(x_len) = self.x_length_per_pixel {
            s.push_str(&format!("  X: {} pm/pixel ({} µm/pixel)\n", x_len, x_len as f64 * 1e-6));
        }
        if let Some(y_len) = self.y_length_per_pixel {
            s.push_str(&format!("  Y: {} pm/pixel ({} µm/pixel)\n", y_len, y_len as f64 * 1e-6));
        }
        if let Some(z_len) = self.z_length_per_digit {
            s.push_str(&format!("  Z: {} pm/digit ({} µm/digit)\n", z_len, z_len as f64 * 1e-6));
        }
        
        s
    }
}

/// The main return struct: height map (µm), pixel steps (µm), metadata, optional RGB image
#[derive(Debug)]
pub struct RawSurface {
    pub height: Array2<f64>,          // shape (rows, cols), units: micrometers
    pub step_x: f64,                  // µm per pixel
    pub step_y: f64,
    pub metadata: Metadata,
    pub rgb_image: Option<Array3<u8>>, // shape (rows, cols, 3) if present
}
