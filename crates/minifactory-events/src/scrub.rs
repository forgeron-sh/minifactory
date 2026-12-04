//! The scrubber: what is masked before an event reaches a file (DEC-0090).
//!
//! - a string under a key that looks like a credential;
//! - a value matching one of the secret patterns, after gitleaks' rules
//!   (<https://github.com/gitleaks/gitleaks>, MIT, `config/gitleaks.toml`);
//! - any value of the environment longer than 8 characters.
//!
//! An identifier that must stay joinable is replaced by an HMAC of it, not dropped. Each
//! replacement counts once in the event's `scrubbed`.

use std::fs;
use std::path::Path;

use hmac::{Hmac, KeyInit, Mac};
use regex::Regex;
use serde_json::Value;
use sha2::Sha256;

use crate::EventsError;

/// The text a masked value becomes.
pub const MASK: &str = "[masked]";

/// Environment values this long or shorter are left: too many words would be masked.
pub const ENV_MIN_EXCLUSIVE: usize = 8;

/// A key whose string values are credentials. A segment of the key between `_`, `-` or
/// `.` must be the word, so `input_tokens` or `author` are not.
const CREDENTIAL_KEY: &str = r"(?i)(^|[_.-])(password|passwd|pwd|secret|token|apikey|api[_-]key|private[_-]key|credentials?|authorization|access[_-]key|secret[_-]key|client[_-]secret|cookie|passphrase)($|[_.-])";

/// The patterns, each with the group to mask (0 for the whole match).
const RULES: &[(&str, &str, usize)] = &[
    (
        "aws-access-token",
        r"\b((?:A3T[A-Z0-9]|AKIA|ASIA|ABIA|ACCA)[A-Z2-7]{16})\b",
        1,
    ),
    ("github-pat", r"ghp_[0-9a-zA-Z]{36}", 0),
    ("github-oauth", r"gho_[0-9a-zA-Z]{36}", 0),
    ("github-app-token", r"(?:ghu|ghs)_[0-9a-zA-Z]{36}", 0),
    ("github-refresh-token", r"ghr_[0-9a-zA-Z]{36}", 0),
    ("github-fine-grained-pat", r"github_pat_\w{82}", 0),
    ("gitlab-pat", r"glpat-[\w-]{20}", 0),
    ("slack-token", r"xox[baprs]-[0-9a-zA-Z-]{10,}", 0),
    (
        "stripe-access-token",
        r"(?:sk|rk)_(?:test|live|prod)_[a-zA-Z0-9]{10,99}",
        0,
    ),
    ("anthropic-api-key", r"sk-ant-[a-zA-Z0-9_-]{20,}", 0),
    (
        "openai-api-key",
        r"sk-(?:proj|svcacct|admin)-[A-Za-z0-9_-]{20,}",
        0,
    ),
    ("gcp-api-key", r"AIza[\w-]{35}", 0),
    (
        "private-key",
        r"-----BEGIN[ A-Z0-9_-]{0,100}PRIVATE KEY(?: BLOCK)?-----[\s\S]*?-----END[ A-Z0-9_-]{0,100}PRIVATE KEY(?: BLOCK)?-----",
        0,
    ),
    (
        "jwt",
        r"\bey[a-zA-Z0-9]{17,}\.ey[a-zA-Z0-9/_-]{17,}\.(?:[a-zA-Z0-9/_-]{10,}={0,2})?",
        0,
    ),
    // gitleaks' generic-api-key, narrowed to an assignment: `NAME_SECRET=value`.
    (
        "generic-assignment",
        r#"(?i)\b[a-z0-9_.-]*(?:secret|passw(?:or)?d|token|api_?key|access_?key|private_?key)[a-z0-9_.-]*\s*[=:]\s*["']?([^\s"',;]{8,})"#,
        1,
    ),
];

/// The keys whose values are joinable identifiers, replaced by an HMAC.
pub const JOINABLE: &[&str] = &[
    "email",
    "user_email",
    "author_email",
    "committer_email",
    "user_id",
    "account_id",
    "account_uuid",
    "organization_id",
];

pub struct Scrubber {
    credential_key: Regex,
    rules: Vec<(&'static str, Regex, usize)>,
    env: Vec<String>,
    key: Vec<u8>,
}

impl Scrubber {
    /// A scrubber that masks the values of `env` longer than 8 characters and keys its
    /// HMAC with `key`.
    pub fn new<I, K, V>(env: I, key: &[u8]) -> Result<Self, EventsError>
    where
        I: IntoIterator<Item = (K, V)>,
        V: AsRef<str>,
    {
        let compile = |pattern: &str| {
            Regex::new(pattern).map_err(|err| EventsError::Query(format!("a scrubber rule: {err}")))
        };
        let mut rules = Vec::with_capacity(RULES.len());
        for (name, pattern, group) in RULES {
            rules.push((*name, compile(pattern)?, *group));
        }
        let mut env: Vec<String> = env
            .into_iter()
            .map(|(_, value)| value.as_ref().to_owned())
            .filter(|value| value.chars().count() > ENV_MIN_EXCLUSIVE)
            .collect();
        // Longest first, so a value that holds another is masked whole.
        env.sort_by_key(|value| std::cmp::Reverse(value.len()));
        env.dedup();
        Ok(Self {
            credential_key: compile(CREDENTIAL_KEY)?,
            rules,
            env,
            key: key.to_vec(),
        })
    }

    /// Masks what must not be written in `value`, in place, and returns how many values
    /// it replaced.
    pub fn scrub(&self, value: &mut Value) -> u32 {
        self.walk(None, value)
    }

    /// Masks a free text, as [`Scrubber::scrub`] does a string with no key.
    pub fn scrub_text(&self, text: &mut String) -> u32 {
        let (masked, count) = self.mask_text(text);
        *text = masked;
        count
    }

    fn walk(&self, key: Option<&str>, value: &mut Value) -> u32 {
        match value {
            Value::Object(map) => map
                .iter_mut()
                .map(|(key, value)| self.walk(Some(key), value))
                .sum(),
            Value::Array(items) => items.iter_mut().map(|item| self.walk(key, item)).sum(),
            Value::String(text) => {
                if key.is_some_and(|key| self.credential_key.is_match(key)) {
                    *text = MASK.to_owned();
                    return 1;
                }
                if key.is_some_and(|key| JOINABLE.contains(&key.to_ascii_lowercase().as_str())) {
                    *text = self.hmac(text);
                    return 1;
                }
                self.scrub_text(text)
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => 0,
        }
    }

    fn mask_text(&self, text: &str) -> (String, u32) {
        let mut count = 0;
        let mut current = text.to_owned();
        for (name, rule, group) in &self.rules {
            let mut out = String::with_capacity(current.len());
            let mut last = 0;
            for captures in rule.captures_iter(&current) {
                let Some(found) = captures.get(*group) else {
                    continue;
                };
                out.push_str(current.get(last..found.start()).unwrap_or_default());
                out.push_str(&format!("[masked:{name}]"));
                last = found.end();
                count += 1;
            }
            if last > 0 {
                out.push_str(current.get(last..).unwrap_or_default());
                current = out;
            }
        }
        for value in &self.env {
            let found = current.matches(value.as_str()).count();
            if found > 0 {
                current = current.replace(value.as_str(), "[masked:env]");
                count += u32::try_from(found).unwrap_or(u32::MAX);
            }
        }
        (current, count)
    }

    /// `hmac:` and the first 16 bytes of the HMAC-SHA256 of `text`, in hex.
    pub fn hmac(&self, text: &str) -> String {
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(&self.key) else {
            // An HMAC takes a key of any length; this is never reached.
            return MASK.to_owned();
        };
        mac.update(text.as_bytes());
        let bytes = mac.finalize().into_bytes();
        let hex: String = bytes
            .iter()
            .take(16)
            .map(|byte| format!("{byte:02x}"))
            .collect();
        format!("hmac:{hex}")
    }
}

/// The warehouse's HMAC key in `path`, made of 32 random bytes the first time.
pub fn load_key(path: &Path) -> Result<Vec<u8>, EventsError> {
    match fs::read(path) {
        Ok(bytes) if bytes.len() >= 32 => return Ok(bytes),
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(EventsError::io("read", path)(err)),
    }
    let mut key = [0_u8; 32];
    getrandom::fill(&mut key).map_err(|err| EventsError::Random(err.to_string()))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(EventsError::io("create", dir))?;
    }
    // Written aside, then linked into place: `hard_link` fails when the key exists, so
    // when two processes make it at once the second reads the first's whole key.
    let aside = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&aside, key).map_err(EventsError::io("write", &aside))?;
    let linked = fs::hard_link(&aside, path);
    fs::remove_file(&aside).map_err(EventsError::io("remove", &aside))?;
    match linked {
        Ok(()) => Ok(key.to_vec()),
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
            fs::read(path).map_err(EventsError::io("read", path))
        }
        Err(err) => Err(EventsError::io("create", path)(err)),
    }
}
