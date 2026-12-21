//! Pure-Rust medical bookstore catalog, reading-list builder, and listing metadata
//! for Mondal Book House.
//! Listing details are from Google Maps; catalog items are SAMPLE categories.

pub const NAME: &str = "Mondal Book House";
pub const CATEGORY: &str = "Medical Book Store";
pub const ADDRESS: &str = "Mohunbagan Ave, B-Zone, Durgapur, West Bengal 713205";
pub const PLUS_CODE: &str = "H8FM+V5 Durgapur, West Bengal";
pub const PHONE: &str = "094746 40205";
pub const MAPS_URL: &str = "https://maps.app.goo.gl/xEsZJGU9Mqa4c4Bx5?g_st=ac";
pub const HERO_IMAGE: &str = "assets/bookstore-hero.jpg";

pub const CATEGORIES: &[&str] = &[
    "All",
    "MBBS & Clinical",
    "Nursing & Allied",
    "Pharmacy & Lab",
    "Competitive Exams",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookItem {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
}

pub const BOOKS: &[BookItem] = &[
    BookItem {
        id: 1,
        name: "Anatomy, Physiology & Biochemistry",
        category: "MBBS & Clinical",
        note: "First-year MBBS core textbooks, human anatomy atlases, and dissection manuals.",
    },
    BookItem {
        id: 2,
        name: "General Medicine & Surgery",
        category: "MBBS & Clinical",
        note: "Clinical medicine references, surgical manuals, and ward round pocket guides.",
    },
    BookItem {
        id: 3,
        name: "B.Sc. & GNM Nursing Textbooks",
        category: "Nursing & Allied",
        note: "Foundations of nursing, community health, and medical-surgical nursing volumes.",
    },
    BookItem {
        id: 4,
        name: "Physiotherapy & Allied Health",
        category: "Nursing & Allied",
        note: "Kinesiology, rehabilitation, optometry, and paramedical course texts.",
    },
    BookItem {
        id: 5,
        name: "Pharmacology & Pharmaceutics",
        category: "Pharmacy & Lab",
        note: "B.Pharm and D.Pharm formularies, medicinal chemistry, and drug compendiums.",
    },
    BookItem {
        id: 6,
        name: "Clinical Pathology & Diagnostics",
        category: "Pharmacy & Lab",
        note: "Hematology, microbiology, and medical laboratory technology handbooks.",
    },
    BookItem {
        id: 7,
        name: "NEET-PG, INI-CET & FMGE Guides",
        category: "Competitive Exams",
        note: "High-yield MCQ banks, previous-year solved papers, and rapid revision notes.",
    },
    BookItem {
        id: 8,
        name: "Medical Atlases & Pocket Manuals",
        category: "Competitive Exams",
        note: "Illustrated clinical charts, ECG pocket references, and exam flashcards.",
    },
];

/// Filters medical book categories by tab ("All" or empty returns all) and search query.
pub fn filter_books(category: &str, query: &str) -> Vec<&'static BookItem> {
    let q = query.trim().to_ascii_lowercase();
    BOOKS
        .iter()
        .filter(|b| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || b.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            b.name.to_ascii_lowercase().contains(&q)
                || b.category.to_ascii_lowercase().contains(&q)
                || b.note.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching book catalog categories.
pub fn books_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_books(category, query)
        .iter()
        .map(|b| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\"}}",
                b.id,
                esc(b.name),
                esc(b.category),
                esc(b.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Counts unique valid book IDs in a comma-separated reading list.
pub fn checklist_count(ids_csv: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if BOOKS.iter().any(|b| b.id == id) && !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    seen.len()
}

/// Returns `{"count":N}` for the given comma-separated reading-list IDs.
pub fn checklist_summary_json(ids_csv: &str) -> String {
    format!("{{\"count\":{}}}", checklist_count(ids_csv))
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns verified Google Maps listing metadata as JSON.
pub fn listing_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"category\":\"{}\",\"address\":\"{}\",\"plus_code\":\"{}\",\"phone\":\"{}\",\"maps_url\":\"{}\",\"hero_image\":\"{}\"}}",
        esc(NAME),
        esc(CATEGORY),
        esc(ADDRESS),
        esc(PLUS_CODE),
        esc(PHONE),
        esc(MAPS_URL),
        esc(HERO_IMAGE)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_list() {
        assert_eq!(filter_books("All", "").len(), BOOKS.len());
        assert_eq!(filter_books("", "").len(), BOOKS.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_books("mbbs & clinical", "").len(), 2);
        assert_eq!(filter_books("NURSING & ALLIED", "").len(), 2);
        assert_eq!(filter_books("Pharmacy & Lab", "").len(), 2);
        assert_eq!(filter_books("Competitive Exams", "").len(), 2);
        assert_eq!(filter_books("All", "anatomy").len(), 1);
        assert!(filter_books("Pharmacy & Lab", "anatomy").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for b in BOOKS {
            assert_eq!(BOOKS.iter().filter(|x| x.id == b.id).count(), 1);
        }
    }

    #[test]
    fn checklist_counts_valid_unique_ids() {
        assert_eq!(checklist_count("1,4,4,8"), 3);
        assert_eq!(checklist_count("99,bad,,2"), 1);
        assert_eq!(checklist_count(""), 0);
        assert_eq!(checklist_summary_json("3,7"), "{\"count\":2}");
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("MBBS & Clinical"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }

    #[test]
    fn listing_details_from_maps() {
        let meta = listing_meta_json();
        assert!(meta.contains("Mondal Book House"));
        assert!(meta.contains("094746 40205"));
        assert!(meta.contains("H8FM+V5"));
        assert!(meta.contains("assets/bookstore-hero.jpg"));
        assert!(ADDRESS.contains("Mohunbagan Ave") && ADDRESS.contains("713205"));
        assert!(MAPS_URL.starts_with("https://maps.app.goo.gl/"));
    }
}
