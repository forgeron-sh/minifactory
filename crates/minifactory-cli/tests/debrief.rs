//! Every skill and every instructions file ends with the five-field debrief (DEC-0091).

#[cfg(test)]
mod debrief {
    use std::fs;
    use std::path::{Path, PathBuf};

    const FIELDS: [&str; 5] = [
        "- Observed:",
        "- Workaround:",
        "- Cost:",
        "- Evidence:",
        "- Suspected cause:",
    ];

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn files() -> Vec<PathBuf> {
        let mut found = Vec::new();
        for entry in fs::read_dir(root().join(".claude/skills")).unwrap() {
            let skill = entry.unwrap().path().join("SKILL.md");
            if skill.is_file() {
                found.push(skill);
            }
        }
        for entry in
            fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("instructions")).unwrap()
        {
            found.push(entry.unwrap().path());
        }
        found
    }

    #[test]
    fn there_are_skills_and_instructions_to_check() {
        assert!(files().len() >= 11, "{:?}", files());
    }

    #[test]
    fn each_ends_with_the_debrief_in_its_five_fields() {
        for file in files() {
            let text = fs::read_to_string(&file).unwrap();
            let (_, debrief) = text
                .rsplit_once("\n## Debrief\n")
                .unwrap_or_else(|| panic!("{} has no Debrief section", file.display()));
            let mut at = 0;
            for field in FIELDS {
                let found = debrief[at..].find(field).unwrap_or_else(|| {
                    panic!("{}: {field} is missing or out of order", file.display())
                });
                at += found + field.len();
            }
            assert!(
                debrief.contains("minifactory report"),
                "{} does not name the command",
                file.display()
            );
            assert!(
                !debrief.contains("\n## "),
                "{}: the debrief is not the last section",
                file.display()
            );
        }
    }
}
