//! Offline repository templates. See licenses/README.md for provenance.
pub const TEMPLATES: &[(&str, &str)] = &[
    ("copyright", include_str!("licenses/copyright.txt")),
    ("Apache-2.0", include_str!("licenses/apache-2.0.txt")),
    ("Artistic-2.0", include_str!("licenses/artistic-2.0.txt")),
    ("BSD-2-Clause", include_str!("licenses/bsd-2-clause.txt")),
    ("BSD-3-Clause", include_str!("licenses/bsd-3-clause.txt")),
    ("CC0-1.0", include_str!("licenses/cc0-1.0.txt")),
    ("EPL-1.0", include_str!("licenses/epl-1.0.txt")),
    ("EPL-2.0", include_str!("licenses/epl-2.0.txt")),
    ("AGPL-3.0", include_str!("licenses/agpl-3.0.txt")),
    ("GPL-2.0", include_str!("licenses/gpl-2.0.txt")),
    ("GPL-3.0", include_str!("licenses/gpl-3.0.txt")),
    ("LGPL-2.1", include_str!("licenses/lgpl-2.1.txt")),
    ("LGPL-3.0", include_str!("licenses/lgpl-3.0.txt")),
    ("ISC", include_str!("licenses/isc.txt")),
    ("MIT", include_str!("licenses/mit.txt")),
    ("MPL-2.0", include_str!("licenses/mpl-2.0.txt")),
    ("OSL-3.0", include_str!("licenses/osl-3.0.txt")),
    ("OFL-1.1", include_str!("licenses/ofl-1.1.txt")),
    ("Unlicense", include_str!("licenses/unlicense.txt")),
];

pub fn render(id: &str, year: i32, name: &str, email: &str) -> Option<String> {
    let (_, text) = TEMPLATES.iter().find(|(key, _)| *key == id)?;
    // Only scan the original template. Git identity fields may themselves
    // contain text resembling a placeholder.
    let fields = regex::Regex::new(r"\[year\]|\[fullname\]| \(\[email\]\)").unwrap();
    Some(
        fields
            .replace_all(text, |field: &regex::Captures<'_>| match &field[0] {
                "[year]" => year.to_string(),
                "[fullname]" => name.to_owned(),
                _ if email.is_empty() => String::new(),
                _ => format!(" ({email})"),
            })
            .into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn license_fields_are_literal() {
        let text = render("OFL-1.1", 2031, "A [year]", "[fullname]@example.org").unwrap();
        assert!(text.starts_with("Copyright (c) 2031 A [year] ([fullname]@example.org)\n"));
    }

    #[test]
    fn invalid_license_leaves_no_repository() {
        let root = tempfile::tempdir().unwrap();
        let options = crate::manage::InitOptions {
            license: "invalid".into(),
            ..Default::default()
        };
        let engine = crate::actions::Engine::default();
        assert!(
            crate::session::init_repo(
                &engine,
                root.path().to_str().unwrap(),
                "project",
                Some(options)
            )
            .is_err()
        );
        assert!(!root.path().join("project").exists());
    }

    #[test]
    fn license_catalog_is_complete_and_renders_personal_fields() {
        assert_eq!(TEMPLATES.len(), 19);
        let mut ids = std::collections::HashSet::new();
        for &(key, source) in TEMPLATES {
            assert!(ids.insert(key));
            let text = render(key, 2031, "A. Author", "test@example.org").unwrap();
            assert!(
                text.ends_with('\n')
                    && !text.contains("[year]")
                    && !text.contains("[fullname]")
                    && !text.contains("[email]")
            );
            if source.contains("[fullname]") {
                assert!(text.contains("2031") && text.contains("A. Author"));
            } else {
                assert_eq!(text, source);
            }
        }
        assert!(
            render("OFL-1.1", 2031, "Name", "")
                .unwrap()
                .starts_with("Copyright (c) 2031 Name\n")
        );
        assert!(
            render("OFL-1.1", 2031, "Name", "test@example.org")
                .unwrap()
                .contains("(test@example.org)")
        );
        assert!(render("unknown", 2031, "Name", "").is_none());
    }

    #[test]
    fn selected_license_is_in_the_initial_commit() {
        use crate::{git, manage};
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let run = |args: &[&str]| git::run(dir, args);
        for args in [
            &["init", "-q"][..],
            &["config", "user.name", "Example"],
            &["config", "user.email", "test@example.org"],
            &["config", "commit.gpgsign", "false"],
        ] {
            assert!(run(args).ok);
        }
        let mut options = manage::InitOptions {
            license: "invalid".into(),
            readme: true,
            ..Default::default()
        };
        assert!(!manage::init_files(dir, "example", &options, &run).ok);
        assert!(!dir.join("README.md").exists());
        options.license = "Apache-2.0".into();
        assert!(manage::init_files(dir, "example", &options, &run).ok);
        assert_eq!(
            run(&["show", "HEAD:LICENSE"]).stdout,
            include_str!("licenses/apache-2.0.txt")
        );
    }
}
