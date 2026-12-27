use super::Page;

/// Any key goes on from here, so it has no rows.
pub fn page() -> Page {
    Page {
        title: "BACKUP",
        lines: vec!["Press any key".into()],
        rows: Vec::new(),
        ..Page::default()
    }
}
