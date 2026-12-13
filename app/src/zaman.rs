//! Bağımlılıksız küçük zaman yardımcıları (yayın süresi göstermek için).

/// "2026-12-01T18:04:05Z", "2026-12-01T18:04:05.123+00:00", "2026-12-01 18:04:05" -> Unix saniye (UTC).
pub fn iso_unix(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.len() < 19 || !s.is_ascii() {
        return None;
    }
    let b = s.as_bytes();
    let sayi = |a: usize, n: usize| -> Option<i64> { std::str::from_utf8(&b[a..a + n]).ok()?.parse().ok() };
    if b[4] != b'-' || b[7] != b'-' || !(b[10] == b'T' || b[10] == b' ') || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let (y, mo, d, h, mi, se) = (sayi(0, 4)?, sayi(5, 2)?, sayi(8, 2)?, sayi(11, 2)?, sayi(14, 2)?, sayi(17, 2)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 60 {
        return None;
    }
    // Saat dilimi farkı (+03:00 gibi) varsa uygula
    let mut fark = 0i64;
    if let Some(i) = s[19..].find(['+', '-']).map(|i| i + 19) {
        let k = &s[i + 1..];
        if k.len() >= 5 && k.as_bytes()[2] == b':' {
            let (fh, fm): (i64, i64) = (k[0..2].parse().ok()?, k[3..5].parse().ok()?);
            fark = (fh * 3600 + fm * 60) * if &s[i..i + 1] == "+" { 1 } else { -1 };
        }
    }
    // days_from_civil (Howard Hinnant)
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = if y2 >= 0 { y2 } else { y2 - 399 } / 400;
    let yoe = y2 - era * 400;
    let doy = (153 * (mo + if mo > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let gun = era * 146097 + doe - 719468;
    Some(gun * 86400 + h * 3600 + mi * 60 + se - fark)
}

pub fn simdi() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// 9015 -> "02:30:15"
pub fn sure_bicimle(sn: i64) -> String {
    let sn = sn.max(0);
    format!("{:02}:{:02}:{:02}", sn / 3600, (sn % 3600) / 60, sn % 60)
}

#[cfg(test)]
mod testler {
    use super::*;
    #[test]
    fn iso_cozumleme() {
        assert_eq!(iso_unix("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(iso_unix("2026-12-01T18:04:05Z"), Some(1796148245));
        assert_eq!(iso_unix("2026-12-01 18:04:05"), Some(1796148245));
        assert_eq!(iso_unix("2026-12-01T21:04:05.123456+03:00"), Some(1796148245));
        assert_eq!(iso_unix("bozuk"), None);
        // Harf sınırları bozuk yazı çökertmemeli
        assert_eq!(iso_unix("2026-12-01T18:04:0€5Z"), None);
        assert_eq!(iso_unix("2026-12-01T18:04:05+€:00"), None);
        assert_eq!(sure_bicimle(9015), "02:30:15");
    }
}
