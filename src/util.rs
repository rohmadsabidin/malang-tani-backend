use crate::error::{AppError, AppResult};
use axum::extract::{FromRequest, FromRequestParts};

/// Json/Path bawaan axum, tapi penolakannya lewat AppError agar tetap `{"message": ...}`.
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(AppError))]
pub struct ApiJson<T>(pub T);

#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Path), rejection(AppError))]
pub struct ApiPath<T>(pub T);

#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(AppError))]
pub struct ApiQuery<T>(pub T);

/// Sama dengan slugify di NestJS: huruf kecil, hanya a-z0-9 spasi dan '-', spasi jadi '-'.
pub fn slugify(text: &str) -> String {
    let kept: String = text
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c.is_whitespace() || *c == '-')
        .map(|c| if c.is_whitespace() { '-' } else { c })
        .collect();
    let mut out = String::new();
    for c in kept.chars() {
        if c == '-' && out.ends_with('-') {
            continue;
        }
        out.push(c);
    }
    out.trim_matches('-').to_string()
}

pub fn require_len(field: &str, value: &str, min: usize, max: usize) -> AppResult<String> {
    let v = value.trim();
    let n = v.chars().count();
    if n < min || n > max {
        return Err(AppError::BadRequest(format!("{field} harus {min}-{max} karakter.")));
    }
    Ok(v.to_string())
}

pub fn opt_len(field: &str, value: Option<String>, max: usize) -> AppResult<Option<String>> {
    match value {
        None => Ok(None),
        Some(v) => {
            let v = v.trim().to_string();
            if v.chars().count() > max {
                return Err(AppError::BadRequest(format!("{field} maksimal {max} karakter.")));
            }
            Ok(Some(v))
        }
    }
}

/// i64 -> i32 tanpa memotong diam-diam.
pub fn to_i32(field: &str, value: i64) -> AppResult<i32> {
    i32::try_from(value).map_err(|_| AppError::BadRequest(format!("{field} di luar batas.")))
}

pub fn non_negative(field: &str, value: i64) -> AppResult<i64> {
    if value < 0 {
        return Err(AppError::BadRequest(format!("{field} tidak boleh negatif.")));
    }
    Ok(value)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn slugify_sama_dengan_nest() {
        assert_eq!(slugify("  Benih Cabai Merah_Keriting!! "), "benih-cabai-merahkeriting");
        assert_eq!(slugify("Pupuk -- NPK  16-16-16"), "pupuk-npk-16-16-16");
        assert_eq!(slugify("!!!"), "");
    }

    #[test]
    fn opt_len_menolak_terlalu_panjang_dan_memangkas_spasi() {
        assert!(opt_len("Isian", Some("abcd".into()), 3).is_err());
        assert_eq!(opt_len("Isian", Some("  ab ".into()), 3).unwrap(), Some("ab".into()));
        assert_eq!(opt_len("Isian", None, 3).unwrap(), None);
    }

    #[test]
    fn panjang_dicek() {
        assert!(require_len("Nama", " a ", 2, 10).is_err());
        assert_eq!(require_len("Nama", " abc ", 2, 10).unwrap(), "abc");
    }
}
