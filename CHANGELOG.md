# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2025-11-18

### Added
- Initial release
- Read VK6/VK7 files from Keyence confocal laser scanning microscopes
- Extract height maps as `ndarray::Array2<f64>` in micrometers
- Extract RGB optical images as `ndarray::Array3<u8>` (optional)
- Comprehensive metadata extraction (75+ fields):
  - Timestamp, lens information, optical zoom, magnification
  - Measurement settings (run mode, peak mode, speed, distance, pitch, etc.)
  - Camera settings (PMT gain, shutter speed, white balance, camera gain, etc.)
  - Resolution data (x/y/z length per pixel/digit in picometers)
  - Filter settings (ND filter, light filter type)
  - Image processing parameters (gamma correction, LUT settings)
  - Position data (upper/lower position)
  - Effective bit depth for height and light channels
- `Metadata::summary()` method for quick metadata overview
- Complete example (`examples/show_metadata.rs`) demonstrating all metadata fields
- Integration test with NumPy export and PNG image export
- Streamlit visualization app for viewing results
- Full documentation and README
- Dual licensing: MIT OR Apache-2.0

### Technical Details
- Follows the same VK4 file format as used by the Surfalize Python library
- Parses embedded `Vk4File` from ZIP archive
- Supports 16-bit and 32-bit height data
- Converts BGR to RGB color channel order
- Handles UTF-16 string encoding with fallback to UTF-8

[Unreleased]: https://github.com/beneficial01/read-vk6/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/beneficial01/read-vk6/releases/tag/v0.1.0
