//! Where a spooled event goes: the project the environment names (DEC-0106).

/// The project of the environment, as the three variables name it together. The spool is
/// sent by the server's own runner, not by this command.
#[derive(Debug, Clone)]
pub struct Target {
    pub slug: String,
}

impl Target {
    /// The target the environment names, if it names one. The three variables go
    /// together: a partial one is an error that names the missing variable.
    pub fn from_env() -> Result<Option<Self>, String> {
        let url = std::env::var("MINIFACTORY_SERVER").ok();
        let slug = std::env::var("MINIFACTORY_PROJECT").ok();
        let token = std::env::var("MINIFACTORY_TOKEN").ok();
        match (url, slug, token) {
            (None, None, None) => Ok(None),
            (Some(_), Some(slug), Some(_)) => Ok(Some(Self { slug })),
            (url, slug, token) => {
                let missing: Vec<&str> = [
                    ("MINIFACTORY_SERVER", url.is_none()),
                    ("MINIFACTORY_PROJECT", slug.is_none()),
                    ("MINIFACTORY_TOKEN", token.is_none()),
                ]
                .into_iter()
                .filter_map(|(name, absent)| absent.then_some(name))
                .collect();
                Err(format!("{} is not set", missing.join(", ")))
            }
        }
    }
}
