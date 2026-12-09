//! Pure calculations. File access and printing belong in main.rs.

pub mod list;

/// A missing score is different from a score of zero.
pub fn classify(score: Option<i32>) -> &'static str {
    match score {
        Some(mark) if mark >= 50 => "Pass",
        Some(_) => "Fail",
        None => "Missing",
    }
}

/// Keep every score >= pass_mark, preserving order and duplicates.
/// The input can be unsorted. Any i32 score/threshold is accepted.
pub fn passing_scores(scores: &[i32], pass_mark: i32) -> Vec<i32> {
    scores
        .iter()
        .copied()
        .filter(|score| *score >= pass_mark)
        .collect()
}

/// Parse whitespace-separated i32 values. Empty input is valid.
/// Any invalid token rejects the whole input; it is never silently skipped.
pub fn parse_scores(text: &str) -> Result<Vec<i32>, String> {
    text.split_whitespace()
        .map(|word| {
            word.parse::<i32>()
                .map_err(|_| format!("Invalid score: {word}"))
        })
        .collect()
}

pub fn passing_from_text(text: &str, pass_mark: i32) -> Result<Vec<i32>, String> {
    let scores = parse_scores(text)?;
    Ok(passing_scores(&scores, pass_mark))
}

pub fn format_scores(scores: &[i32]) -> String {
    scores
        .iter()
        .map(|score| score.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_boundary_and_missing_scores() {
        assert_eq!(classify(Some(49)), "Fail");
        assert_eq!(classify(Some(50)), "Pass");
        assert_eq!(classify(Some(0)), "Fail");
        assert_eq!(classify(None), "Missing");
    }

    #[test]
    fn includes_the_pass_mark_itself() {
        let result = passing_scores(&[40, 50, 60], 50);
        assert_eq!(result, vec![50, 60]);
    }

    #[test]
    fn preserves_order_duplicates_and_original_input() {
        let scores = vec![80, 40, 60, 80];
        let result = passing_scores(&scores, 50);
        assert_eq!(result, vec![80, 60, 80]);
        assert_eq!(scores, vec![80, 40, 60, 80]);
    }

    #[test]
    fn handles_empty_and_no_matching_scores() {
        assert_eq!(passing_scores(&[], 50), Vec::<i32>::new());
        assert_eq!(passing_scores(&[10, 20, 40], 50), Vec::<i32>::new());
    }

    #[test]
    fn handles_all_matching_and_negative_scores() {
        assert_eq!(passing_scores(&[50, 70], 50), vec![50, 70]);
        assert_eq!(passing_scores(&[-3, -1, 0], -1), vec![-1, 0]);
    }

    #[test]
    fn parses_whitespace_separated_numbers() {
        assert_eq!(parse_scores("80\n40\t60 80"), Ok(vec![80, 40, 60, 80]));
        assert_eq!(parse_scores(" \n\t"), Ok(Vec::<i32>::new()));
    }

    #[test]
    fn rejects_invalid_input_instead_of_skipping_it() {
        assert_eq!(parse_scores("80 nope 60"), Err("Invalid score: nope".into()));
        assert!(parse_scores("2147483648").is_err());
    }

    #[test]
    fn parsing_and_filtering_work_together() {
        assert_eq!(passing_from_text("80 40 60 80", 50), Ok(vec![80, 60, 80]));
        assert_eq!(passing_from_text("bad", 50), Err("Invalid score: bad".into()));
    }

    #[test]
    fn formats_output_without_a_trailing_space() {
        assert_eq!(format_scores(&[80, 60, 80]), "80 60 80");
        assert_eq!(format_scores(&[]), "");
    }
}
