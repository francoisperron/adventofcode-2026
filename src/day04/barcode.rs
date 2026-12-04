pub struct Barcodes(Vec<Barcode>);

impl From<&str> for Barcodes {
    fn from(input: &str) -> Self {
        let barcodes = input.lines().map(Barcode::from).collect();
        Barcodes(barcodes)
    }
}

impl Barcodes {
    pub fn required_instructions(&self) -> usize {
        self.0.iter().map(|barcode| barcode.required_instructions()).sum()
    }
}

pub struct Barcode(String);

impl From<&str> for Barcode {
    fn from(input: &str) -> Self {
        Barcode(input.to_string())
    }
}

impl Barcode {
    pub fn required_instructions(&self) -> usize {
        let bytes = self.0.as_bytes();
        (1..bytes.len())
            .find(|&len| {
                (0..len).all(|offset| {
                    let mut known = bytes.iter().skip(offset).step_by(len).filter(|&&b| b != b'?');
                    known.next().is_none_or(|first| known.all(|b| b == first))
                })
            })
            .unwrap_or(bytes.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_required_instructions() {
        assert_eq!(Barcode::from("rgbrgbrgbr").required_instructions(), 3);
        assert_eq!(Barcode::from("?rv").required_instructions(), 2);
        assert_eq!(Barcode::from("o??v???y").required_instructions(), 5);
        assert_eq!(Barcode::from("??bg?v??").required_instructions(), 4);
        assert_eq!(Barcode::from("??b?????").required_instructions(), 1);
        assert_eq!(Barcode::from("???").required_instructions(), 1);
        assert_eq!(Barcode::from("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r").required_instructions(), 16);
    }
}
