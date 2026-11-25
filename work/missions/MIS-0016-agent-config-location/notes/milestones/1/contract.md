# Milestone 1 contract

Pure function `run::config_location(platform, &ConfigVars) -> Result<PathBuf, String>` in `run.rs`; tests in `run/tests.rs`. All guard new code (the function does not exist before).

| Requirement | Variant | Test (src/run/tests.rs) |
| --- | --- | --- |
| Unix: XDG_CONFIG_HOME absolute gives `<it>/minifactory/agent.toml` | XDG set (HOME also set, XDG wins) | `unix_xdg_config_home_set_is_used` |
| An empty value counts as unset | XDG empty, HOME set | `unix_empty_xdg_config_home_falls_back_to_home` |
| otherwise HOME absolute gives `<it>/.config/minifactory/agent.toml` | XDG relative, HOME set | `unix_relative_xdg_config_home_falls_back_to_home` |
| otherwise a refusal naming both variables | both unset | `unix_both_unset_is_refused_naming_both` |
| | HOME relative, XDG unset | `unix_relative_home_is_refused_naming_both` |
| Windows: APPDATA absolute gives `<it>\minifactory\agent.toml` | set | `windows_appdata_set_is_used` |
| otherwise a refusal naming APPDATA | unset (and empty) | `windows_appdata_unset_is_refused` |
| | relative | `windows_relative_appdata_is_refused` |

Rulings:
- Absoluteness is judged on the bytes, not with `Path::is_absolute`, so the Windows rules can be tested on Linux: Unix absolute is a leading `/`; Windows absolute is `X:\`, `X:/` or a UNC `\\`. Cost if wrong: a Windows path form such as `\\?\` verbatim is still accepted (it starts with `\\`), a rooted `\foo` without a drive is refused.
- The refusal is the `why` text only; `config_path` adds the fix. Cost if wrong: none at run time.
