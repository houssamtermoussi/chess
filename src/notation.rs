/// Convertit une notation algébrique anglaise (SAN) en notation française.
pub fn french_san(san: &str) -> String {
    san.chars()
        .map(|ch| match ch {
            'K' => 'R',
            'Q' => 'D',
            'R' => 'T',
            'B' => 'F',
            'N' => 'C',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::french_san;

    #[test]
    fn converts_piece_letters() {
        assert_eq!(french_san("Nf3"), "Cf3");
        assert_eq!(french_san("Bb5+"), "Fb5+");
        assert_eq!(french_san("Qh4#"), "Dh4#");
        assert_eq!(french_san("Raxd1"), "Taxd1");
        assert_eq!(french_san("Ke2"), "Re2");
        assert_eq!(french_san("O-O"), "O-O");
        assert_eq!(french_san("e8=Q"), "e8=D");
        assert_eq!(french_san("exd5"), "exd5");
    }
}
