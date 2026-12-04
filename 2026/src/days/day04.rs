pub fn part1(contents: &str) -> i64 {
    let barcodes = contents.lines().collect::<Vec<_>>();
    let mut count = 0;
    for barcode in barcodes {
        count += score_barcode(barcode);
    }
    count
}

pub fn part2(contents: &str) -> i64 {
    let barcode = contents.lines().collect::<Vec<_>>().join("");
    score_barcode(&barcode)
}

fn score_barcode(barcode: &str) -> i64 {
    let chars = barcode.chars().collect::<Vec<_>>();
    for length in 1..=barcode.len() {
        let segments = chars.chunks(length).collect::<Vec<_>>();
        if compare_segments(&segments) {
            return length as i64;
        }
    }
    0
}

fn compare_segments(segments: &[&[char]]) -> bool {
    for i in 0..segments[0].len() {
        let mut c = None;
        for segment in segments {
            if i >= segment.len() {
                continue;
            }

            let ch = segment[i];
            if ch == '?' {
                continue;
            }

            if let Some(prev) = c
                && prev != ch
            {
                return false;
            }

            c = Some(ch);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let lines = vec![
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ];

        assert_eq!(part1(&lines.join("\n")), 16);
    }

    #[test]
    fn test_part2() {
        let lines = vec![
            "rro??", "?g", "?g???", "??r?????", "??g?", "??", "yy?v?o", "???v", "b?g??",
            "?y??v?or", "????r?o", "??", "?????", "?r??v?r",
        ];

        assert_eq!(part2(&lines.join("\n")), 16);
    }
}
