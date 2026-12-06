use serde::{Deserialize, Serialize};

use crate::error::{SinError, SinResult};

pub const ALLOWED_FEEDBACK_VERDICTS: &[&str] = &[
    "layak_pakai",
    "revisi_angka",
    "revisi_bahasa",
    "tambah_konteks",
    "belum_relevan",
];

pub const ALLOWED_FEEDBACK_STATUSES: &[&str] = &["open", "in_progress", "resolved"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsightFeedbackInput {
    pub article_slug: String,
    pub verdict: String,
    pub reviewer_role: String,
    #[serde(default)]
    pub reviewer_org: Option<String>,
    pub comment: String,
    #[serde(default)]
    pub surface: Option<String>,
    /// Optional hidden anti-bot honeypot field; must remain empty on genuine human submissions.
    #[serde(default)]
    pub website_hp: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsightFeedbackRecord {
    pub feedback_id: String,
    pub article_slug: String,
    pub verdict: String,
    pub reviewer_role: String,
    pub reviewer_org: Option<String>,
    pub comment: String,
    pub surface: String,
    pub status: String,
    pub resolution_note: Option<String>,
    pub resolved_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InsightFeedbackFilter {
    pub slug: Option<String>,
    pub status: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InsightFeedbackResolveInput {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub resolution_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsightFeedbackListResponse {
    pub count: usize,
    pub open_count: usize,
    pub resolved_count: usize,
    pub items: Vec<InsightFeedbackRecord>,
}

/// Normalizes and deterministically validates public/CLI feedback against EA-02 privacy (UU 27/2022 PDP)
/// and input hygiene rules before persisting to PostgreSQL.
pub fn validate_and_normalize_feedback(
    input: &InsightFeedbackInput,
) -> SinResult<InsightFeedbackInput> {
    if input
        .website_hp
        .as_deref()
        .is_some_and(|v| !v.trim().is_empty())
    {
        return Err(SinError::Validation(
            "permintaan masukan ditolak oleh verifikasi anti-spam".into(),
        ));
    }

    let slug = input.article_slug.trim().to_ascii_lowercase();
    if slug.len() < 2
        || slug.len() > 120
        || !slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(SinError::Validation(
            "slug artikel tidak valid (hanya huruf kecil, angka, '-', dan '_')".into(),
        ));
    }

    let verdict = input.verdict.trim().to_ascii_lowercase();
    if !ALLOWED_FEEDBACK_VERDICTS.contains(&verdict.as_str()) {
        return Err(SinError::Validation(format!(
            "verdict `{verdict}` tidak dikenal; gunakan salah satu: {}",
            ALLOWED_FEEDBACK_VERDICTS.join(", ")
        )));
    }

    let reviewer_role = input.reviewer_role.trim();
    if reviewer_role.is_empty() || reviewer_role.chars().count() > 80 {
        return Err(SinError::Validation(
            "peran peninjau wajib diisi (maksimal 80 karakter)".into(),
        ));
    }

    let reviewer_org = input
        .reviewer_org
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(120).collect::<String>());

    let comment = input.comment.trim();
    let comment_len = comment.chars().count();
    if comment_len < 3 || comment_len > 4000 {
        return Err(SinError::Validation(
            "masukan tulisan bebas harus berisi 3 sampai 4.000 karakter".into(),
        ));
    }

    // EA-02 Privacy Guard: deterministically block 16-digit NIK/KK or Indonesian mobile phone numbers.
    if let Some(reason) = detect_pii_pattern(comment)
        .or_else(|| reviewer_org.as_deref().and_then(detect_pii_pattern))
    {
        return Err(SinError::PolicyBlocked(format!(
            "masukan ditolak oleh pagar privasi EA-02 (UU 27/2022 PDP): terdeteksi pola {reason}. Hapus NIK, nomor HP, atau identitas pribadi warga lalu kirim ulang."
        )));
    }

    let surface = match input.surface.as_deref().map(str::trim) {
        Some("deck") => "deck".to_string(),
        Some("cli") => "cli".to_string(),
        Some("calendar") => "calendar".to_string(),
        Some("roadmap") => "roadmap".to_string(),
        _ => "article".to_string(),
    };

    Ok(InsightFeedbackInput {
        article_slug: slug,
        verdict,
        reviewer_role: reviewer_role.to_string(),
        reviewer_org,
        comment: comment.to_string(),
        surface: Some(surface),
        website_hp: None,
    })
}

pub fn validate_feedback_status(status: &str) -> SinResult<String> {
    let normalized = status.trim().to_ascii_lowercase();
    if ALLOWED_FEEDBACK_STATUSES.contains(&normalized.as_str()) {
        Ok(normalized)
    } else {
        Err(SinError::Validation(format!(
            "status `{normalized}` tidak valid; gunakan: {}",
            ALLOWED_FEEDBACK_STATUSES.join(", ")
        )))
    }
}

fn detect_pii_pattern(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("nik:") || lower.contains("no. kk") || lower.contains("nomor kk") {
        return Some("label NIK/KK");
    }

    let mut consecutive_digits = 0usize;
    let mut run_start_idx = 0usize;
    let bytes = text.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if b.is_ascii_digit() {
            if consecutive_digits == 0 {
                run_start_idx = idx;
            }
            consecutive_digits += 1;
        } else {
            if let Some(reason) = check_digit_run(&text[run_start_idx..idx], consecutive_digits) {
                return Some(reason);
            }
            consecutive_digits = 0;
        }
    }
    if consecutive_digits > 0 {
        if let Some(reason) = check_digit_run(&text[run_start_idx..], consecutive_digits) {
            return Some(reason);
        }
    }
    None
}

fn check_digit_run(run: &str, len: usize) -> Option<&'static str> {
    if len == 16 {
        return Some("16 digit menyerupai NIK/KK");
    }
    if (10..=13).contains(&len) && (run.starts_with("08") || run.starts_with("628")) {
        return Some("nomor telepon seluler pribadi");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_input(comment: &str) -> InsightFeedbackInput {
        InsightFeedbackInput {
            article_slug: "simulasi-t1-pdrb-q1-2026".into(),
            verdict: "tambah_konteks".into(),
            reviewer_role: "BPS Mempawah".into(),
            reviewer_org: Some("Tim Neraca Wilayah".into()),
            comment: comment.into(),
            surface: Some("article".into()),
            website_hp: None,
        }
    }

    #[test]
    fn accepts_clean_policy_feedback() {
        let ok = validate_and_normalize_feedback(&sample_input(
            "Untuk sektor Industri Pengolahan (+41,08%), mohon tambahkan catatan pabrik pengolahan bauksit/smelter.",
        ))
        .expect("clean feedback must pass");
        assert_eq!(ok.verdict, "tambah_konteks");
        assert_eq!(ok.surface.as_deref(), Some("article"));
    }

    #[test]
    fn blocks_nik_16_digits_and_phone_numbers_per_ea02() {
        let nik_err = validate_and_normalize_feedback(&sample_input(
            "Tolong cek warga dengan nomor 6102011203900001 di Desa Sejegi",
        ))
        .expect_err("16-digit NIK must be blocked");
        assert!(nik_err.to_string().contains("EA-02"));

        let phone_err = validate_and_normalize_feedback(&sample_input(
            "Hubungi pak kades di 081234567890 untuk verifikasi data",
        ))
        .expect_err("mobile phone must be blocked");
        assert!(phone_err.to_string().contains("EA-02"));
    }

    #[test]
    fn rejects_honeypot_and_invalid_verdict() {
        let mut hp = sample_input("Masukan yang normal");
        hp.website_hp = Some("https://spam.example".into());
        assert!(validate_and_normalize_feedback(&hp).is_err());

        let mut bad = sample_input("Masukan yang normal");
        bad.verdict = "asal_saja".into();
        assert!(validate_and_normalize_feedback(&bad).is_err());
    }
}
