//! The embedded instruction texts, one per agent role.

use clap::Command;

pub const AUTHOR: &str = include_str!("../instructions/author.md");
pub const CODER: &str = include_str!("../instructions/coder.md");
pub const REVIEWER: &str = include_str!("../instructions/reviewer.md");
pub const FIXER: &str = include_str!("../instructions/fixer.md");

/// The commands of `text` that `commands` does not have.
pub fn wrong_commands(text: &str, commands: &Command) -> Vec<String> {
    let _ = (text, commands);
    Vec::new()
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;
    use crate::cli::Cli;

    fn wrong(text: &str) -> Vec<String> {
        wrong_commands(text, &Cli::command())
    }

    #[test]
    fn flags_a_command_the_binary_lacks() {
        assert_eq!(wrong("run minifactory frobnicate now"), ["frobnicate"]);
    }

    #[test]
    fn flags_a_subcommand_the_binary_lacks() {
        assert_eq!(
            wrong("minifactory milestone finish MIL-0001"),
            ["milestone finish"]
        );
        assert_eq!(
            wrong("minifactory review invalid MIS-0001"),
            ["review invalid"]
        );
    }

    #[test]
    fn flags_a_command_with_subcommands_and_no_subcommand() {
        assert_eq!(wrong("run minifactory milestone\nthen stop"), ["milestone"]);
        assert_eq!(wrong("run minifactory milestone"), ["milestone"]);
    }

    #[test]
    fn accepts_the_commands_of_the_binary() {
        assert!(wrong("minifactory milestone tests-written MIL-0001 --files a").is_empty());
        assert!(wrong("`minifactory show MIS-0001`").is_empty());
        assert!(wrong("minifactory mission new --from plan.toml").is_empty());
        assert!(wrong("minifactory notebook --for MIS-0001").is_empty());
    }

    #[test]
    fn reads_a_path_or_the_product_name_as_no_command() {
        assert!(wrong(".minifactory/drives/DRV-0001/").is_empty());
        assert!(wrong("Minifactory runs the project").is_empty());
        assert!(wrong("minifactory <COMMAND>").is_empty());
    }

    #[test]
    fn the_embedded_texts_name_only_commands_of_the_binary() {
        for (role, text) in [
            ("author", AUTHOR),
            ("coder", CODER),
            ("reviewer", REVIEWER),
            ("fixer", FIXER),
        ] {
            assert_eq!(wrong(text), Vec::<String>::new(), "{role}");
        }
    }
}
