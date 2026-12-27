// Utilities Module
// Helper functions and common utilities

use crate::core::Result;
use std::fs;
use std::path::Path;

/// File utilities
pub mod file {
    use super::*;

    /// Save data to JSON file
    pub fn save_json<T: serde::Serialize>(path: &Path, data: &T) -> Result<()> {
        let json = serde_json::to_string_pretty(data)?;
        fs::write(path, json)?;
        Ok(())
    }

    /// Load data from JSON file
    pub fn load_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
        let content = fs::read_to_string(path)?;
        let data = serde_json::from_str(&content)?;
        Ok(data)
    }

    /// Ensure directory exists
    pub fn ensure_dir(path: &Path) -> Result<()> {
        if !path.exists() {
            fs::create_dir_all(path)?;
        }
        Ok(())
    }
}

/// Math utilities
pub mod math {
    /// Clamp a value between min and max
    pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
        if value < min {
            min
        } else if value > max {
            max
        } else {
            value
        }
    }

    /// Linear interpolation
    pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
        a + (b - a) * t
    }

    /// Convert degrees to radians
    pub fn deg_to_rad(degrees: f64) -> f64 {
        degrees * std::f64::consts::PI / 180.0
    }

    /// Convert radians to degrees
    pub fn rad_to_deg(radians: f64) -> f64 {
        radians * 180.0 / std::f64::consts::PI
    }
}

/// Unit conversion utilities
pub mod units {
    /// Length units
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum LengthUnit {
        Millimeter,
        Centimeter,
        Meter,
        Inch,
        Foot,
        Yard,
    }

    impl LengthUnit {
        /// Convert to millimeters
        pub fn to_mm(&self, value: f64) -> f64 {
            match self {
                LengthUnit::Millimeter => value,
                LengthUnit::Centimeter => value * 10.0,
                LengthUnit::Meter => value * 1000.0,
                LengthUnit::Inch => value * 25.4,
                LengthUnit::Foot => value * 304.8,
                LengthUnit::Yard => value * 914.4,
            }
        }

        /// Convert from millimeters
        pub fn from_mm(&self, value_mm: f64) -> f64 {
            match self {
                LengthUnit::Millimeter => value_mm,
                LengthUnit::Centimeter => value_mm / 10.0,
                LengthUnit::Meter => value_mm / 1000.0,
                LengthUnit::Inch => value_mm / 25.4,
                LengthUnit::Foot => value_mm / 304.8,
                LengthUnit::Yard => value_mm / 914.4,
            }
        }

        /// Convert between units
        pub fn convert(&self, value: f64, to: LengthUnit) -> f64 {
            let mm = self.to_mm(value);
            to.from_mm(mm)
        }
    }

    /// Area units
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum AreaUnit {
        SquareMeter,
        SquareFoot,
        SquareYard,
        Acre,
    }

    impl AreaUnit {
        /// Convert to square meters
        pub fn to_sqm(&self, value: f64) -> f64 {
            match self {
                AreaUnit::SquareMeter => value,
                AreaUnit::SquareFoot => value * 0.092903,
                AreaUnit::SquareYard => value * 0.836127,
                AreaUnit::Acre => value * 4046.86,
            }
        }

        /// Convert from square meters
        pub fn from_sqm(&self, value_sqm: f64) -> f64 {
            match self {
                AreaUnit::SquareMeter => value_sqm,
                AreaUnit::SquareFoot => value_sqm / 0.092903,
                AreaUnit::SquareYard => value_sqm / 0.836127,
                AreaUnit::Acre => value_sqm / 4046.86,
            }
        }
    }
}

/// Validation utilities
pub mod validation {
    /// Validate email format (basic validation)
    /// Note: For production use, consider using a dedicated email validation library
    pub fn is_valid_email(email: &str) -> bool {
        // Basic check: must have @ and . with characters between them
        let parts: Vec<&str> = email.split('@').collect();
        if parts.len() != 2 {
            return false;
        }
        let domain = parts[1];
        domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
    }

    /// Validate phone number (basic validation)
    /// Note: For production use, consider using a dedicated phone number validation library
    /// for proper international format support
    pub fn is_valid_phone(phone: &str) -> bool {
        let digit_count = phone.chars().filter(|c| c.is_numeric()).count();
        (10..=15).contains(&digit_count)
    }

    /// Validate positive value
    pub fn is_positive(value: f64) -> bool {
        value > 0.0
    }

    /// Validate range
    pub fn is_in_range(value: f64, min: f64, max: f64) -> bool {
        value >= min && value <= max
    }
}

/// Format utilities
pub mod format {
    /// Format currency
    pub fn currency(value: f64, symbol: &str) -> String {
        format!("{}{:.2}", symbol, value)
    }

    /// Format percentage
    pub fn percentage(value: f64) -> String {
        format!("{:.1}%", value)
    }

    /// Format distance
    pub fn distance(value: f64, unit: &str) -> String {
        format!("{:.2} {}", value, unit)
    }

    /// Format area
    pub fn area(value: f64, unit: &str) -> String {
        format!("{:.2} {}", value, unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clamp() {
        assert_eq!(math::clamp(5.0, 0.0, 10.0), 5.0);
        assert_eq!(math::clamp(-5.0, 0.0, 10.0), 0.0);
        assert_eq!(math::clamp(15.0, 0.0, 10.0), 10.0);
    }

    #[test]
    fn test_lerp() {
        assert_eq!(math::lerp(0.0, 10.0, 0.5), 5.0);
        assert_eq!(math::lerp(0.0, 10.0, 0.0), 0.0);
        assert_eq!(math::lerp(0.0, 10.0, 1.0), 10.0);
    }

    #[test]
    fn test_angle_conversion() {
        let rad = math::deg_to_rad(180.0);
        assert!((rad - std::f64::consts::PI).abs() < 0.0001);

        let deg = math::rad_to_deg(std::f64::consts::PI);
        assert!((deg - 180.0).abs() < 0.0001);
    }

    #[test]
    fn test_length_conversion() {
        use units::LengthUnit;

        let meters = LengthUnit::Meter;
        let feet = LengthUnit::Foot;

        let result = meters.convert(1.0, feet);
        assert!((result - 3.28084).abs() < 0.001);
    }

    #[test]
    fn test_area_conversion() {
        use units::AreaUnit;

        let sqm = AreaUnit::SquareMeter;
        let sqft = AreaUnit::SquareFoot;

        let result = sqm.to_sqm(1.0);
        assert_eq!(result, 1.0);

        let converted = sqft.from_sqm(1.0);
        assert!((converted - 10.764).abs() < 0.01);
    }

    #[test]
    fn test_email_validation() {
        assert!(validation::is_valid_email("test@example.com"));
        assert!(!validation::is_valid_email("invalid"));
    }

    #[test]
    fn test_phone_validation() {
        assert!(validation::is_valid_phone("123-456-7890"));
        assert!(validation::is_valid_phone("1234567890"));
        assert!(!validation::is_valid_phone("123"));
    }

    #[test]
    fn test_format_currency() {
        assert_eq!(format::currency(1234.56, "$"), "$1234.56");
    }

    #[test]
    fn test_format_percentage() {
        assert_eq!(format::percentage(75.5), "75.5%");
    }
}
