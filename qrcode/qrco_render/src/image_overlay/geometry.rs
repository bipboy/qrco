/// Overlay geometry.
#[derive(Debug, Clone, Copy)]
pub struct OverlayGeometry {
    pub center_x: f64,
    pub center_y: f64,
    pub size: f64,
    pub safe_margin: f64,
}

pub fn calculate_overlay_params(
    qr_size: i32,
    scale: f64,
    border: f64,
    size_percent: f32,
) -> Result<OverlayGeometry, String> {
    if size_percent < 15.0 || size_percent > 35.0 {
        return Err(format!(
            "Size percent must be 15-35%, got {}%",
            size_percent
        ));
    }

    if qr_size < 21 || qr_size > 177 {
        return Err(format!("QR size must be 21-177 modules, got {}", qr_size));
    }

    if scale <= 0.0 {
        return Err("Scale must be positive".to_string());
    }

    let qr_pixels = qr_size as f64 * scale;
    let total_pixels = qr_pixels + (2.0 * border);
    let overlay_size = total_pixels * (size_percent as f64 / 100.0);
    let center = border + qr_pixels / 2.0;
    let fp_size = 7.0 * scale;
    let safe_margin = fp_size + border;
    let half_overlay = overlay_size / 2.0;

    if (center - half_overlay) < safe_margin {
        return Err(format!(
            "Overlay too large: would overlap with finder patterns. \
             Max safe size: {:.1}%",
            ((center - safe_margin) * 2.0 / total_pixels) * 100.0
        ));
    }

    Ok(OverlayGeometry {
        center_x: center,
        center_y: center,
        size: overlay_size,
        safe_margin,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_overlay_params_qr_v7() {
        // QR version 7: 45x45 modules.
        let params = calculate_overlay_params(45, 22.76, 4.0, 25.0);
        assert!(params.is_ok());

        let geom = params.unwrap();
        assert!(geom.size > 0.0);
        assert!(geom.center_x > 0.0);
        assert!(geom.center_y > 0.0);
    }

    #[test]
    fn test_overlay_too_large() {
        let params = calculate_overlay_params(45, 22.76, 4.0, 40.0);
        assert!(params.is_err());
    }

    #[test]
    fn test_overlay_too_small() {
        let params = calculate_overlay_params(45, 22.76, 4.0, 10.0);
        assert!(params.is_err());
    }

    #[test]
    fn test_overlay_no_finder_overlap() {
        let params = calculate_overlay_params(45, 22.76, 4.0, 20.0);
        assert!(params.is_ok());

        let geom = params.unwrap();
        let half_overlay = geom.size / 2.0;
        assert!((geom.center_x - half_overlay) > geom.safe_margin);
    }

    #[test]
    fn test_overlay_invalid_qr_size() {
        let params = calculate_overlay_params(20, 22.76, 4.0, 25.0);
        assert!(params.is_err());
    }

    #[test]
    fn test_overlay_invalid_scale() {
        let params = calculate_overlay_params(45, 0.0, 4.0, 25.0);
        assert!(params.is_err());
    }
}
