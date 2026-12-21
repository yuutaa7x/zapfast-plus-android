//! QR code matrix generation for Android pairing screens.

/// Returns the dark-module matrix for `text`, including no quiet zone.
pub fn modules(text: &str) -> Option<Vec<Vec<bool>>> {
    let code = qrcode::QrCode::new(text.as_bytes()).ok()?;
    let width = code.width();
    let dark = code
        .to_colors()
        .into_iter()
        .map(|color| color == qrcode::Color::Dark)
        .collect::<Vec<_>>();
    Some(
        (0..width)
            .map(|y| (0..width).map(|x| dark[y * width + x]).collect())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_pairing_text() {
        let matrix = modules("pairing-payload").expect("qr");
        assert!(!matrix.is_empty());
        assert_eq!(matrix.len(), matrix[0].len());
        assert!(matrix[0][0]);
    }
}
