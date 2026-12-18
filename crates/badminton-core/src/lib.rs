//! Pure-Rust BWF 21-point rally scoreboard and community court tips engine.
//! Listing details are from Google Maps; court tips are SAMPLE community content.

pub const NAME: &str = "Badminton Court";
pub const CATEGORY: &str = "Badminton court";
pub const ADDRESS: &str = "H89M+GPM Kids play Area, MD Block Rd, West Bengal 713205";
pub const PLUS_CODE: &str = "H89M+GPM";
pub const RATING: &str = "5.0";

#[derive(Debug, Clone, PartialEq)]
pub struct CourtTip {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
}

pub const TIPS: &[CourtTip] = &[
    CourtTip {
        id: 1,
        name: "Non-Marking Court Shoes",
        category: "Gear",
        note: "Wear clean-sole court shoes to preserve surface grip.",
    },
    CourtTip {
        id: 2,
        name: "Nylon & Feather Shuttles",
        category: "Gear",
        note: "Nylon shuttles hold up well for outdoor evening rallies.",
    },
    CourtTip {
        id: 3,
        name: "Rotation During Peak Hours",
        category: "Court Etiquette",
        note: "Play single 21-point sets when other residents are waiting.",
    },
    CourtTip {
        id: 4,
        name: "Shared Kids Play Area Safety",
        category: "Court Etiquette",
        note: "Keep extra rackets and bags clear of the adjacent play zone.",
    },
    CourtTip {
        id: 5,
        name: "Evening & Early Morning Light",
        category: "Play Tips",
        note: "Calm morning breeze and cooler evening hours suit long rallies.",
    },
    CourtTip {
        id: 6,
        name: "Hydration & Warm-Up",
        category: "Play Tips",
        note: "Bring water and stretch ankles and shoulders before singles play.",
    },
];

/// Court tips filtered by category; "All" (or empty) returns everything.
pub fn by_category(category: &str) -> Vec<&'static CourtTip> {
    TIPS.iter()
        .filter(|t| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || t.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

/// BWF 21-point rally scoring status (win by 2 after 20-20, sudden-death cap at 30).
pub fn match_status(score_a: u32, score_b: u32) -> &'static str {
    let max_s = score_a.max(score_b);
    let diff = score_a.abs_diff(score_b);
    if (max_s >= 21 && diff >= 2) || max_s >= 30 {
        if score_a > score_b {
            "Team A Wins"
        } else {
            "Team B Wins"
        }
    } else if score_a >= 20 && score_a == score_b {
        "Deuce"
    } else if (score_a >= 20 && score_a > score_b) || (score_b >= 20 && score_b > score_a) {
        "Game Point"
    } else {
        "In Progress"
    }
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON array of court tips for a category.
pub fn tips_json(category: &str) -> String {
    let rows: Vec<String> = by_category(category)
        .iter()
        .map(|t| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\"}}",
                t.id,
                esc(t.name),
                esc(t.category),
                esc(t.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_tips() {
        assert_eq!(by_category("All").len(), TIPS.len());
        assert_eq!(by_category("").len(), TIPS.len());
    }

    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(by_category("gear").len(), 2);
        assert_eq!(by_category("COURT ETIQUETTE").len(), 2);
        assert!(by_category("unknown").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for t in TIPS {
            assert_eq!(TIPS.iter().filter(|u| u.id == t.id).count(), 1);
        }
    }

    #[test]
    fn bwf_match_status_rules() {
        assert_eq!(match_status(10, 8), "In Progress");
        assert_eq!(match_status(20, 20), "Deuce");
        assert_eq!(match_status(21, 20), "Game Point");
        assert_eq!(match_status(21, 15), "Team A Wins");
        assert_eq!(match_status(20, 22), "Team B Wins");
        assert_eq!(match_status(30, 29), "Team A Wins");
    }

    #[test]
    fn json_shape() {
        let j = tips_json("Gear");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"name\":\"Non-Marking Court Shoes\""));
        assert_eq!(tips_json("none"), "[]");
    }

    #[test]
    fn listing_details_from_maps() {
        assert_eq!(NAME, "Badminton Court");
        assert_eq!(CATEGORY, "Badminton court");
        assert_eq!(RATING, "5.0");
        assert!(ADDRESS.contains("Kids play Area") && ADDRESS.contains("713205"));
    }
}
