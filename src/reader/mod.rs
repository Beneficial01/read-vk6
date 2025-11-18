//! Inspired from the awesome Surfalize Python library

use std::collections::HashMap;
use std::fs::File;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::Path;

use byteorder::{LittleEndian, ReadBytesExt};
use chrono::NaiveDate;
use ndarray::{Array2, Array3};
use zip::ZipArchive;

use crate::error::VkxError;
use crate::types::{Metadata, RawSurface};

const HEADER_SIZE: usize = 12;
const FIXED_UNIT_PM_TO_UM: f64 = 1e-6; // 1 pm = 1e-6 µm

/// Public entry point
pub fn read_vk6(path: &Path, read_image_layers: bool) -> Result<RawSurface, VkxError> {
    // Open zip file
    let f = File::open(path)?;
    let mut archive = ZipArchive::new(f)?;

    // The internal file is named "Vk4File" according to Surfalize
    let mut vk4_file = archive
        .by_name("Vk4File")
        .map_err(|_| VkxError::Format("Vk4File entry not found in archive".to_string()))?;

    // Read the entire embedded file into memory (typical vk files are modest in size)
    let mut vk4_bytes = Vec::with_capacity(vk4_file.size() as usize);
    vk4_file.read_to_end(&mut vk4_bytes)?;
    let mut cursor = Cursor::new(vk4_bytes);

    // Skip header (12 bytes). Kept to mirror the original code.
    {
        let mut header = [0u8; HEADER_SIZE];
        cursor.read_exact(&mut header)?;
    }

    // Read the offset table (surfalize uses Layout with many entries). We'll read 17 u32s
    let offset_table = read_u32_list(&mut cursor, 17)?;
    // Map the indices used downstream (matches Surfalize mapping)
    let meas_conds_offset = offset_table[0] as u64;
    let _color_peak_offset = offset_table[1] as u64;
    let color_light_offset = offset_table[2] as u64;
    let _light_offset = offset_table[3] as u64;
    let height_offset = offset_table[6] as u64;
    let string_data_offset = offset_table[16] as u64;

    // Read measurement conditions block (Surfalize reads 76 u32 entries)
    cursor.seek(SeekFrom::Start(meas_conds_offset))?;
    let meas = read_u32_list(&mut cursor, 76)?;
    
    // Extract all measurement conditions following Surfalize's LAYOUT_MEASUREMENT_CONDITIONS
    // Index 0: size (not used separately)
    let year = meas.get(1).copied().unwrap_or(1970);
    let month = meas.get(2).copied().unwrap_or(1);
    let day = meas.get(3).copied().unwrap_or(1);
    let hour = meas.get(4).copied().unwrap_or(0);
    let minute = meas.get(5).copied().unwrap_or(0);
    let second = meas.get(6).copied().unwrap_or(0);
    let diff_from_utc = meas.get(7).copied().map(|v| v as i32);
    
    let img_attributes = meas.get(8).copied();
    let user_interface_mode = meas.get(9).copied();
    let color_composite_mode = meas.get(10).copied();
    let img_layer_number = meas.get(11).copied();
    let run_mode = meas.get(12).copied();
    let peak_mode = meas.get(13).copied();
    let sharpening_level = meas.get(14).copied();
    let speed = meas.get(15).copied();
    let distance = meas.get(16).copied();
    let pitch = meas.get(17).copied();
    let optical_zoom_raw = meas.get(18).copied();
    let number_of_lines = meas.get(19).copied();
    let line0_position = meas.get(20).copied();
    // Indices 21-23 are reserved
    let lens_magnification_raw = meas.get(24).copied();
    let pmt_gain_mode = meas.get(25).copied();
    let pmt_gain = meas.get(26).copied();
    let pmt_offset = meas.get(27).copied();
    let nd_filter = meas.get(28).copied();
    // Index 29 is reserved
    let persist_count = meas.get(30).copied();
    let shutter_speed_mode = meas.get(31).copied();
    let shutter_speed = meas.get(32).copied();
    let white_balance_mode = meas.get(33).copied();
    let white_balance_red = meas.get(34).copied();
    let white_balance_blue = meas.get(35).copied();
    let camera_gain = meas.get(36).copied();
    let plane_compensation = meas.get(37).copied();
    let xy_length_unit = meas.get(38).copied();
    let z_length_unit = meas.get(39).copied();
    let xy_decimal_place = meas.get(40).copied();
    let z_decimal_place = meas.get(41).copied();
    let x_length_per_pixel = meas.get(42).copied();
    let y_length_per_pixel = meas.get(43).copied();
    let z_length_per_digit = meas.get(44).copied();
    // Indices 45-49 are reserved (20 bytes = 5 u32s)
    let light_filter_type = meas.get(50).copied();
    // Index 51 is reserved
    let gamma_reverse = meas.get(52).copied();
    let gamma = meas.get(53).copied();
    let gamma_correction_offset = meas.get(54).copied();
    let ccd_bw_offset = meas.get(55).copied();
    let num_aperture = meas.get(56).copied();
    let head_type = meas.get(57).copied();
    let pmt_gain_2 = meas.get(58).copied();
    let omit_color_img = meas.get(59).copied();
    let lens_id = meas.get(60).copied();
    let light_lut_mode = meas.get(61).copied();
    let light_lut_in0 = meas.get(62).copied();
    let light_lut_out0 = meas.get(63).copied();
    let light_lut_in1 = meas.get(64).copied();
    let light_lut_out1 = meas.get(65).copied();
    let light_lut_in2 = meas.get(66).copied();
    let light_lut_out2 = meas.get(67).copied();
    let light_lut_in3 = meas.get(68).copied();
    let light_lut_out3 = meas.get(69).copied();
    let light_lut_in4 = meas.get(70).copied();
    let light_lut_out4 = meas.get(71).copied();
    let upper_position = meas.get(72).copied();
    let lower_position = meas.get(73).copied();
    let light_effective_bit_depth = meas.get(74).copied();
    let height_effective_bit_depth = meas.get(75).copied();

    // Parse main height layer
    cursor.seek(SeekFrom::Start(height_offset))?;
    let (width, height, bit_depth, _data_size, _pal_min, _pal_max, raw_height) =
        parse_height_block(&mut cursor)?;

    // Convert raw_height bytes to numeric array depending on bit_depth
    let height_array = match bit_depth {
        16 => {
            let mut rdr = Cursor::new(raw_height);
            let mut values = Vec::with_capacity((width as usize) * (height as usize));
            for _ in 0..(width as usize * height as usize) {
                let v = rdr.read_u16::<LittleEndian>()?;
                values.push(v as f64);
            }
            Array2::from_shape_vec((height as usize, width as usize), values)
                .map_err(|e| VkxError::Format(format!("reshape height failed: {}", e)))?
        }
        32 => {
            let mut rdr = Cursor::new(raw_height);
            let mut values = Vec::with_capacity((width as usize) * (height as usize));
            for _ in 0..(width as usize * height as usize) {
                let v = rdr.read_u32::<LittleEndian>()?;
                values.push(v as f64);
            }
            Array2::from_shape_vec((height as usize, width as usize), values)
                .map_err(|e| VkxError::Format(format!("reshape height failed: {}", e)))?
        }
        other => return Err(VkxError::UnsupportedBitDepth(other)),
    };

    // Optionally parse RGB image (color light = Laser+RGB)
    // Try to read RGB even if omit_color_img flag is set, in case data is present
    let rgb_image = if read_image_layers {
        // We'll try reading color_light (Laser+RGB layer, which is what Surfalize uses)
        if color_light_offset != 0 {
            cursor.seek(SeekFrom::Start(color_light_offset))?;
            if let Ok((w2, h2, _bd_img, _size_img, raw_img)) = parse_image_block(&mut cursor) {
                // Expect 3 bytes per pixel; do bounds check
                let expected = (w2 as usize) * (h2 as usize) * 3;
                if raw_img.len() < expected {
                    // If not enough bytes, treat as missing
                    None
                } else {
                    // Fill ndarray Array3 (h, w, 3)
                    let mut arr = Array3::<u8>::zeros((h2 as usize, w2 as usize, 3));
                    // Surfalize flips the channel axis; data is stored as BGR, flip to get RGB
                    for y in 0..(h2 as usize) {
                        for x in 0..(w2 as usize) {
                            let idx = (y * (w2 as usize) + x) * 3;
                            let b = raw_img[idx];
                            let g = raw_img[idx + 1];
                            let r = raw_img[idx + 2];
                            // Flip BGR -> RGB
                            arr[[y, x, 0]] = r;
                            arr[[y, x, 1]] = g;
                            arr[[y, x, 2]] = b;
                        }
                    }
                    Some(arr)
                }
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    // Parse string data (title/lens) from string_data_offset
    cursor.seek(SeekFrom::Start(string_data_offset))?;
    let (title, lens_name) = parse_string_data(&mut cursor)?;

    // Build metadata with all available fields
    let timestamp = NaiveDate::from_ymd_opt(year as i32, month, day)
        .and_then(|d| d.and_hms_opt(hour, minute, second));

    let metadata = Metadata {
        title,
        lens_name,
        timestamp,
        diff_from_utc,
        img_attributes,
        user_interface_mode,
        color_composite_mode,
        img_layer_number,
        run_mode,
        peak_mode,
        sharpening_level,
        speed,
        distance,
        pitch,
        optical_zoom: optical_zoom_raw.map(|v| (v as f64) / 10.0),
        objective_magnification: lens_magnification_raw.map(|v| (v as f64) / 10.0),
        lens_id,
        num_aperture,
        head_type,
        number_of_lines,
        line0_position,
        pmt_gain_mode,
        pmt_gain,
        pmt_gain_2,
        pmt_offset,
        nd_filter,
        light_filter_type,
        persist_count,
        shutter_speed_mode,
        shutter_speed,
        white_balance_mode,
        white_balance_red,
        white_balance_blue,
        camera_gain,
        omit_color_img,
        plane_compensation,
        xy_length_unit,
        z_length_unit,
        xy_decimal_place,
        z_decimal_place,
        x_length_per_pixel,
        y_length_per_pixel,
        z_length_per_digit,
        gamma_reverse,
        gamma,
        gamma_correction_offset,
        ccd_bw_offset,
        light_lut_mode,
        light_lut_in0,
        light_lut_out0,
        light_lut_in1,
        light_lut_out1,
        light_lut_in2,
        light_lut_out2,
        light_lut_in3,
        light_lut_out3,
        light_lut_in4,
        light_lut_out4,
        upper_position,
        lower_position,
        light_effective_bit_depth,
        height_effective_bit_depth,
        extra: HashMap::new(),
    };

    // Convert heights to micrometers using the metadata values
    let scale_height = z_length_per_digit.unwrap_or(1) as f64 * FIXED_UNIT_PM_TO_UM;
    let height_um = height_array.mapv(|v| v * scale_height);

    let step_x = x_length_per_pixel.unwrap_or(0) as f64 * FIXED_UNIT_PM_TO_UM;
    let step_y = y_length_per_pixel.unwrap_or(0) as f64 * FIXED_UNIT_PM_TO_UM;

    Ok(RawSurface {
        height: height_um,
        step_x,
        step_y,
        metadata,
        rgb_image,
    })
}

/// Read `count` u32 little-endian values from reader
fn read_u32_list<R: Read>(r: &mut R, count: usize) -> Result<Vec<u32>, VkxError> {
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(r.read_u32::<LittleEndian>()?);
    }
    Ok(out)
}

/// Parse the height layout similar to LAYOUT_HEIGHT_DATA in Surfalize
/// Returns (width, height, bit_depth, data_byte_size, palette_min, palette_max, raw_bytes)
fn parse_height_block<R: Read + Seek>(
    r: &mut R,
) -> Result<(u32, u32, u32, u32, i32, i32, Vec<u8>), VkxError> {
    let width = r.read_u32::<LittleEndian>()?;
    let height = r.read_u32::<LittleEndian>()?;
    let bit_depth = r.read_u32::<LittleEndian>()?;
    let _compression = r.read_u32::<LittleEndian>()?;
    let data_byte_size = r.read_u32::<LittleEndian>()?;
    let palette_range_min = r.read_i32::<LittleEndian>()?;
    let palette_range_max = r.read_i32::<LittleEndian>()?;

    // reserved area (768 bytes in original layout)
    let mut reserved = vec![0u8; 768];
    r.read_exact(&mut reserved)?;

    // read raw bytes for the height map
    let mut raw = vec![0u8; data_byte_size as usize];
    r.read_exact(&mut raw)?;
    Ok((
        width,
        height,
        bit_depth,
        data_byte_size,
        palette_range_min,
        palette_range_max,
        raw,
    ))
}

/// Parse image block like LAYOUT_IMAGE_DATA
fn parse_image_block<R: Read + Seek>(r: &mut R) -> Result<(u32, u32, u32, u32, Vec<u8>), VkxError> {
    let width = r.read_u32::<LittleEndian>()?;
    let height = r.read_u32::<LittleEndian>()?;
    let bit_depth = r.read_u32::<LittleEndian>()?;
    let _compression = r.read_u32::<LittleEndian>()?;
    let data_byte_size = r.read_u32::<LittleEndian>()?;

    let mut raw = vec![0u8; data_byte_size as usize];
    r.read_exact(&mut raw)?;
    Ok((width, height, bit_depth, data_byte_size, raw))
}

/// Parse "string data" block: reads a u32 length then length*2 bytes for UTF-16-ish storage
fn parse_string_data<R: Read + Seek>(r: &mut R) -> Result<(Option<String>, Option<String>), VkxError> {
    // title
    let size_title_chars = r.read_u32::<LittleEndian>()?;
    let size_title_bytes = (size_title_chars as usize) * 2;
    let mut title_bytes = vec![0u8; size_title_bytes];
    r.read_exact(&mut title_bytes)?;
    let title = decode_utf16_like(&title_bytes);

    // lens_name
    let size_lens_chars = r.read_u32::<LittleEndian>()?;
    let size_lens_bytes = (size_lens_chars as usize) * 2;
    let mut lens_bytes = vec![0u8; size_lens_bytes];
    r.read_exact(&mut lens_bytes)?;
    let lens_name = decode_utf16_like(&lens_bytes);

    Ok((title, lens_name))
}

/// Try decode as UTF-16-LE, otherwise fallback to stripping every second byte and decoding as UTF-8
fn decode_utf16_like(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }
    // attempt utf16
    let u16s: Vec<u16> = bytes
        .chunks(2)
        .map(|c| {
            if c.len() == 2 {
                u16::from_le_bytes([c[0], c[1]])
            } else {
                0u16
            }
        })
        .collect();
    if let Ok(s) = String::from_utf16(&u16s) {
        let trimmed = s.trim_matches(char::from(0)).to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    // fallback: keep every other byte (remove null bytes)
    let filtered: Vec<u8> = bytes.iter().cloned().step_by(2).collect();
    if let Ok(s) = String::from_utf8(filtered) {
        let trimmed = s.trim_matches(char::from(0)).to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    None
}
