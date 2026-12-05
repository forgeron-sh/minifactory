//! Moving refs to and from the authority remote. Transport calls the `git` binary,
//! because gix does not implement push; refs and objects are still read and written
//! with gix.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use minifactory_model::alert::Alert;
use minifactory_model::debt::Debt;
use minifactory_model::defect::Defect;
use minifactory_model::plain_note::Note;
use minifactory_model::risk::Risk;
use minifactory_model::trap::Trap;
use minifactory_model::{
    AlertId, DebtId, Decision, DecisionId, DefectId, Drive, DriveId, EntityId, EntityKind, FixId,
    FixSnapshot, Initiative, InitiativeId, MilestoneId, MilestoneSnapshot, MissionId,
    MissionSnapshot, NoteId, NumberedId, Question, QuestionId, RiskId, Session, SessionId, TrapId,
};
use minifactory_model::{Delivery, DeliveryId, StrategicInitiative, StrategicInitiativeId};

use crate::layout::{self, Named};
use crate::read::{Entry, Holds, Stray, StrayReason};
use crate::write::Move;
use crate::{Head, Store, StoreError};
use minifactory_model::stored::Stored;

/// What a fetch did to the local Minifactory refs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fetched {
    /// Refs moved forward, or created, to what the remote holds.
    pub forwarded: Vec<String>,
    /// Refs written here on a head the remote has since moved past. They are left as
    /// they are: a push of them is refused, and the work on them must be done again on
    /// the remote's head.
    pub diverged: Vec<String>,
    /// Refs of the remote that the layout would not name, so not created here.
    pub refused: Vec<Stray>,
    /// Refs moved here whose latest commit does not hold what their history makes: an
    /// entity whose snapshot differs from its replay, or a counter moved back. They are
    /// stored all the same, so the misuse stays visible.
    pub tampered: Vec<Flagged>,
    /// Missions whose refs moved here and whose board no longer reads back.
    pub boards: Vec<Flagged>,
    /// Content refs moved here that cannot be restored: a file outside the rules of
    /// DEC-0004, or no drive. They are stored, as a tampered ref is, and a restore
    /// refuses them.
    pub contents: Vec<Flagged>,
    /// Content refs deleted here because their drive was cleaned (DEC-0014): the human
    /// decided, so the clone follows instead of keeping or pushing them.
    pub dropped: Vec<String>,
}

/// What a sync did: the fetch, then the push.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Synced {
    pub fetched: Fetched,
    pub pushed: Pushed,
}

/// Whether the authority took the push.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pushed {
    /// Every local ref is now on the authority.
    Sent,
    /// The authority refused the push as a whole, and nothing moved there: a ref that
    /// diverged, or one the authority moved since the fetch.
    Refused { reason: String },
}

/// A ref a fetch reports, and why, on one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flagged {
    pub reference: String,
    pub reason: String,
}

/// Where a fetch records what `remote` holds, apart from the local refs, so that a
/// local ref ahead of the remote is neither refused nor moved back by the fetch.
fn tracking_root(remote: &str) -> String {
    format!("refs/remotes/{remote}/minifactory/")
}

/// Where the last fetch from `remote` recorded what it holds at `reference`, a ref
/// under [`layout::ROOT`].
fn tracking_ref(remote: &str, reference: &str) -> String {
    let suffix = reference.strip_prefix(layout::ROOT).unwrap_or(reference);
    format!("{}{suffix}", tracking_root(remote))
}

/// What a check found wrong in the refs, as a reason to report; an error that is not
/// about what the refs hold is returned as it is.
fn content(checked: Result<Option<String>, StoreError>) -> Result<Option<String>, StoreError> {
    match checked {
        Ok(reason) => Ok(reason),
        Err(err) if err.is_about_content() => Ok(Some(err.to_string())),
        Err(err) => Err(err),
    }
}

/// The lines of git's error output that say why, on one line.
fn reason(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let reasons: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| {
            line.starts_with("error:")
                || line.starts_with("fatal:")
                || line.starts_with('!')
                || line.contains("rejected")
        })
        .collect();
    if reasons.is_empty() {
        lines.last().copied().unwrap_or("no output").to_owned()
    } else {
        reasons.join("; ")
    }
}

/// Why a push was refused, on one line: the porcelain lines of stdout that start with
/// `!`, which name each ref and what the authority said about it, then every line of
/// stderr but git's advice, which holds the authority's own words (`remote: ...`) and
/// the failures that name no ref. The filter of [`reason`] drops both.
fn push_reason(stdout: &[u8], stderr: &[u8]) -> String {
    let stdout = String::from_utf8_lossy(stdout);
    let stderr = String::from_utf8_lossy(stderr);
    let refused = stdout.lines().map(str::trim).filter(|l| l.starts_with('!'));
    let said = stderr
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("hint:"));
    let lines: Vec<&str> = refused.chain(said).collect();
    if lines.is_empty() {
        "no output".to_owned()
    } else {
        lines.join("; ")
    }
}

/// What a push that succeeded put on the remote, from git's porcelain lines
/// (`<flag> TAB <from>:<to> TAB <summary>`): the refs it created or moved, or found up
/// to date, and the refs it deleted.
#[derive(Default)]
struct Landed {
    sent: BTreeSet<String>,
    deleted: Vec<String>,
}

fn landed(porcelain: &str) -> Landed {
    let mut landed = Landed::default();
    for line in porcelain.lines() {
        let mut fields = line.split('\t');
        let (Some(flag), Some(update)) = (fields.next(), fields.next()) else {
            continue;
        };
        let Some((from, to)) = update.split_once(':') else {
            continue;
        };
        // A rejected or failed ref (`!`) landed nowhere: the push was atomic, so a
        // success has none, and the flag is read all the same.
        match flag {
            " " | "*" | "=" if !from.is_empty() => {
                landed.sent.insert(to.to_owned());
            }
            "-" if from.is_empty() => landed.deleted.push(to.to_owned()),
            _ => {}
        }
    }
    landed
}

/// The push's own error, which is the one a caller is told about, with the reason the
/// deletion of cleaned content failed too.
fn both_failed(pushed: StoreError, deleted: &StoreError) -> StoreError {
    let deleted = match deleted {
        StoreError::Rejected { reason, .. } => reason.clone(),
        other => other.to_string(),
    };
    let (command, reason) = match pushed {
        StoreError::Rejected { command, reason } => (command, reason),
        other => ("push", other.to_string()),
    };
    StoreError::Rejected {
        command,
        reason: format!(
            "{reason}; the deletion of cleaned content on the authority also failed: {deleted}"
        ),
    }
}

impl Store {
    pub(crate) fn run_git(&self, command: &'static str, args: &[&str]) -> Result<(), StoreError> {
        self.git_output(command, args).map(|_| ())
    }

    /// What git printed on stdout, when it succeeded.
    pub(crate) fn git_output(
        &self,
        command: &'static str,
        args: &[&str],
    ) -> Result<String, StoreError> {
        self.git_in(None, &[], command, args)
    }

    /// [`Self::git_output`] run in the worktree `dir`, which may be another worktree than
    /// the one this store was opened in: git is told the directory instead of this
    /// store's git directory, and finds that worktree's own. `config` is `-c` pairs
    /// (`key=value`) added to the store's own.
    pub(crate) fn git_output_in(
        &self,
        dir: &Path,
        config: &[&str],
        command: &'static str,
        args: &[&str],
    ) -> Result<String, StoreError> {
        self.git_in(Some(dir), config, command, args)
    }

    fn git_in(
        &self,
        dir: Option<&Path>,
        config: &[&str],
        command: &'static str,
        args: &[&str],
    ) -> Result<String, StoreError> {
        let mut git = Command::new("git");
        // A relative URL of a remote is read against the process's directory, which is
        // wherever the human or a mission's worktree put it. Git itself reads it
        // against the main worktree when run there, so the store runs there too. A
        // store with no working tree keeps the process's directory.
        if dir.is_none() && self.workdir().is_some() {
            git.current_dir(self.main_root()?);
        }
        match dir {
            // Read-only commands of a worktree would otherwise refresh its index.
            Some(dir) => git.arg("-C").arg(dir).arg("--no-optional-locks"),
            None => git.arg("--git-dir").arg(self.repo.git_dir()),
        };
        let output = git
            // A fetch runs `git maintenance run --auto`, which can pack refs and objects
            // in this repository while another writer of the store reads or writes
            // them: loose refs vanish mid-listing and objects move. The store's own
            // transport never starts that work; a human runs it when no writer does.
            .args(["-c", "maintenance.auto=false", "-c", "gc.auto=0"])
            // What else of the user's configuration would change or break a push of
            // refs/minifactory/: push negotiation runs a fetch of its own before the
            // push, a signed push fails on an authority that does not take one, and a
            // pre-push hook is written for code, so it may refuse refs it does not know.
            // Credentials and URL rewrites stay the user's: they say how to reach the
            // authority, which the store does not decide.
            .args([
                "-c",
                "push.negotiate=false",
                "-c",
                "push.gpgSign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(config.iter().flat_map(|pair| ["-c", pair]))
            .arg(command)
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("LC_ALL", "C")
            .output()
            .map_err(|source| StoreError::Transport { command, source })?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            let reason = if command == "push" {
                push_reason(&output.stdout, &output.stderr)
            } else {
                reason(&output.stderr)
            };
            Err(StoreError::Rejected { command, reason })
        }
    }

    /// Whether `ancestor` is `head` or one of its ancestors, through every parent. The
    /// store writes linear histories, but a ref written by another hand can hold a
    /// merge, and following first parents alone would then take a ref that is behind
    /// or ahead for one that diverged.
    fn leads_to(&self, ancestor: Head, head: Head) -> Result<bool, StoreError> {
        let mut seen = BTreeSet::new();
        let mut next = vec![head];
        while let Some(current) = next.pop() {
            if current == ancestor {
                return Ok(true);
            }
            if !seen.insert(current) {
                continue;
            }
            let commit = self
                .repo
                .find_commit(current.0)
                .map_err(StoreError::git("cannot read a commit"))?;
            next.extend(commit.parent_ids().map(|id| Head(id.detach())));
        }
        Ok(false)
    }

    /// The snapshot that the last fetch from `remote` recorded for `id`, validated as
    /// [`Self::read`] validates, or `None` when that fetch recorded nothing for it. The
    /// local ref is not consulted: this is what the authority held, which a ref that
    /// diverged does not show.
    pub fn read_tracked<S: Stored>(
        &self,
        remote: &str,
        id: S::Id,
    ) -> Result<Option<Entry<S>>, StoreError> {
        let reference = tracking_ref(remote, &layout::ref_of(id));
        let Some(head) = self.head_of(&reference)? else {
            return Ok(None);
        };
        let snapshot = self.snapshot_at(&reference, id, head)?;
        Ok(Some(Entry { head, snapshot }))
    }

    /// The refs under `refs/minifactory/` here whose object differs from what the
    /// tracking ref of `remote` holds, or that have none, in name order: what this clone
    /// knows, from its last fetch or push, the authority has not been sent. The content
    /// of a cleaned drive is left out, as a push leaves it out (DEC-0014), and so is a
    /// ref that cannot be read. It reads only: no lock, no git command, no network.
    pub fn unsent(&self, remote: &str) -> Result<Vec<String>, StoreError> {
        let cleaned: BTreeSet<String> = self
            .cleaned_drives()?
            .into_iter()
            .map(layout::content_ref)
            .collect();
        let platform = self
            .repo
            .references()
            .map_err(StoreError::git("cannot list refs"))?;
        let refs = platform
            .prefixed(layout::ROOT)
            .map_err(StoreError::git("cannot list refs"))?;
        let mut unsent = Vec::new();
        for found in refs {
            // The listing of what is unsent is for display: a ref that cannot be read
            // is neither listed nor an error (`push` names it when it is sent).
            let Ok(mut found) = found else { continue };
            let name = found.name().as_bstr().to_string();
            if cleaned.contains(&name) {
                continue;
            }
            let Ok(id) = found.follow_to_object() else {
                continue;
            };
            let sent = matches!(
                self.head_of(&tracking_ref(remote, &name)),
                Ok(Some(Head(tracked))) if tracked == id.detach()
            );
            if !sent {
                unsent.push(name);
            }
        }
        unsent.sort();
        Ok(unsent)
    }

    /// Sets the tracking ref of `remote` of each of `sent`, the refs a push that git
    /// reported done has put there, to the object sent, so [`Self::unsent`] stays exact
    /// between fetches. The push is done whatever this does: a tracking ref that a
    /// fetch moved meanwhile, or one that cannot be written, is left, and reads as
    /// unsent until the next fetch or push.
    fn record_sent(&self, remote: &str, sent: &[(String, gix::ObjectId)]) {
        let mut moves = Vec::new();
        for (reference, id) in sent {
            let tracking = tracking_ref(remote, reference);
            let Ok(expected) = self.head_of(&tracking) else {
                continue;
            };
            if expected == Some(Head(*id)) {
                continue;
            }
            moves.push(Move {
                reference: tracking,
                expected,
                new: Head(*id),
            });
        }
        if moves.is_empty() {
            return;
        }
        // Exception to the rule on discarded results, as CLAUDE.md allows once, here: the
        // push has landed, so reporting its success as a failure would be false, and a
        // record that missed only reads as unsent until the next fetch or push.
        match self.transact(&moves) {
            Ok(()) | Err(_) => {}
        }
    }

    /// Deletes the tracking ref of `remote` of each of `deleted`, the refs a push that
    /// git reported done has deleted there, under the rules of [`Self::record_sent`].
    fn record_deleted(&self, remote: &str, deleted: &[String]) {
        let mut deletions = Vec::new();
        for reference in deleted {
            let tracking = tracking_ref(remote, reference);
            if let Ok(Some(head)) = self.head_of(&tracking) {
                deletions.push((tracking, head));
            }
        }
        if deletions.is_empty() {
            return;
        }
        // Exception to the rule on discarded results, as at `record_sent`: the
        // push has landed, so reporting its success as a failure would be false, and a
        // deletion that missed only reads as unsent until the next fetch or push.
        match self.delete_refs(&deletions) {
            Ok(()) | Err(_) => {}
        }
    }

    /// Fetches what `remote` holds under `refs/minifactory/`, then moves each local ref
    /// that is behind it forward, or creates it, in one transaction like any other
    /// write. A local ref ahead of the remote is left for the push; one that diverged is
    /// left as it is and reported. A ref of the remote whose name the layout would not
    /// produce, that is symbolic, or whose commit holds another entity, is not created or
    /// moved here, and is reported. Every
    /// ref moved is then verified against its history, and the board of every mission
    /// one belongs to is read: what does not hold is reported, not refused, so a ref
    /// tampered with, or half a transition, carried from another clone shows at once. It holds the store-wide lock, as every write of
    /// several refs does.
    pub fn fetch(&self, remote: &str) -> Result<Fetched, StoreError> {
        let _held = self.lock()?;
        self.fetch_locked(remote)
    }

    pub(crate) fn fetch_locked(&self, remote: &str) -> Result<Fetched, StoreError> {
        let tracking = tracking_root(remote);
        // Forced and pruned: these refs only mirror the remote, nothing is written on them.
        let refspec = format!("+{root}*:{tracking}*", root = layout::ROOT);
        self.run_git(
            "fetch",
            &[
                "--no-write-fetch-head",
                "--no-tags",
                "--prune",
                // The remote is the caller's string: never an option, whatever it starts with.
                "--end-of-options",
                remote,
                &refspec,
            ],
        )?;

        let platform = self
            .repo
            .references()
            .map_err(StoreError::git("cannot list refs"))?;
        let mut fetched = Fetched::default();
        let mut moves = Vec::new();
        for found in platform
            .prefixed(tracking.as_str())
            .map_err(StoreError::git("cannot list refs"))?
        {
            let found = found.map_err(|err| StoreError::corrupt(&tracking, err.to_string()))?;
            let name = found.name().as_bstr().to_string();
            let Some(suffix) = name.strip_prefix(&tracking) else {
                continue;
            };
            let reference = format!("{}{suffix}", layout::ROOT);
            // A log is no entity, counter or content, so `named` does not know it.
            let named = layout::named(&reference);
            if named.is_none() && layout::log_session(&reference).is_none() {
                fetched.refused.push(Stray {
                    reference,
                    reason: StrayReason::Misnamed,
                });
                continue;
            }
            let Some(theirs) = found.target().try_id().map(|id| Head(id.to_owned())) else {
                fetched.refused.push(Stray {
                    reference,
                    reason: StrayReason::Symbolic,
                });
                continue;
            };
            // Git sends a symbolic ref as a direct one, so the remote's symbolic ref
            // arrives here as a good name holding whatever its target held. Another
            // entity, or an object that is no commit, is kept out. A commit that holds no
            // snapshot is stored and reported as tampered, as any other bad commit of an
            // entity's ref is.
            let reason = match named {
                Some(Named::Entity(id)) => match self.holds(&reference, id, theirs)? {
                    Holds::Other => Some(StrayReason::OtherEntity),
                    Holds::NotACommit => Some(StrayReason::Unreadable),
                    Holds::Own | Holds::NoSnapshot => None,
                },
                // A content commit holds any folder, so only what is no commit is kept
                // out; a tree that breaks its drive's rules is stored and reported.
                // A log is the other ref that is no entity: only what is no commit is
                // kept out, and a commit that is no log is read as none when asked for.
                Some(Named::Content(_)) | None => {
                    (!self.is_commit(theirs)?).then_some(StrayReason::Unreadable)
                }
                Some(Named::Counter(_)) => None,
            };
            if let Some(reason) = reason {
                fetched.refused.push(Stray { reference, reason });
                continue;
            }
            // A local ref that is symbolic, as in the clone that pushed one, is left as
            // it is and reported: the fetch goes on with the others.
            let ours = match self.head_of(&reference) {
                Ok(ours) => ours,
                Err(err) if err.is_about_content() => {
                    fetched.refused.push(Stray {
                        reference,
                        reason: StrayReason::Symbolic,
                    });
                    continue;
                }
                Err(err) => return Err(err),
            };
            // A local ref at an object that is no commit has no history to compare: it is
            // left as it is and reported, and the fetch goes on with the others.
            if let Some(ours) = ours
                && !self.is_commit(ours)?
            {
                fetched.refused.push(Stray {
                    reference,
                    reason: StrayReason::Unreadable,
                });
                continue;
            }
            let forward = match ours {
                None => true,
                Some(ours) if ours == theirs => false,
                Some(ours) if self.leads_to(ours, theirs)? => true,
                Some(ours) if self.leads_to(theirs, ours)? => false,
                Some(_) => {
                    fetched.diverged.push(reference);
                    continue;
                }
            };
            if forward {
                fetched.forwarded.push(reference.clone());
                moves.push(Move {
                    reference,
                    expected: ours,
                    new: theirs,
                });
            }
        }
        if !moves.is_empty() {
            self.transact(&moves)?;
        }
        self.drop_cleaned(&mut fetched)?;
        self.report(&mut fetched)?;
        Ok(fetched)
    }

    /// Every drive whose content was cleaned (DEC-0014). A drive that cannot be read is
    /// left out: nothing of it is deleted or held back on a guess.
    fn cleaned_drives(&self) -> Result<Vec<DriveId>, StoreError> {
        let mut cleaned = Vec::new();
        for id in self.list::<DriveId>()?.ids {
            match self.read::<Drive>(id) {
                Ok(Some(entry)) if entry.snapshot.cleaned.is_some() => cleaned.push(id),
                Ok(_) => {}
                Err(err) if err.is_about_content() => {}
                Err(err) => return Err(err),
            }
        }
        Ok(cleaned)
    }

    /// Deletes here, in one transaction, the content ref of every cleaned drive, and
    /// reports each as dropped rather than fetched: the human cleaned it, so this clone
    /// follows (DEC-0014).
    fn drop_cleaned(&self, fetched: &mut Fetched) -> Result<(), StoreError> {
        let mut deletions = Vec::new();
        for id in self.cleaned_drives()? {
            let reference = layout::content_ref(id);
            // A ref that cannot be read has no head to delete by: it is left as it is,
            // and blocks nothing (DEC-0053).
            if let Ok(Some(head)) = self.head_of(&reference) {
                deletions.push((reference, head));
            }
        }
        if deletions.is_empty() {
            return Ok(());
        }
        self.delete_refs(&deletions)?;
        for (reference, _) in deletions {
            fetched.forwarded.retain(|moved| *moved != reference);
            fetched.dropped.push(reference);
        }
        Ok(())
    }

    /// Pushes the drive ref of `id`, then deletes on `remote` the content of `id` alone:
    /// two pushes, so the authority never holds the content gone without the event that
    /// says why. A failure of either is the clean's. The content of the other cleaned
    /// drives is then deleted in a push of its own, whose failure is not the clean's. The
    /// caller holds the store lock.
    pub(crate) fn push_clean(&self, remote: &str, id: DriveId) -> Result<(), StoreError> {
        let not_pushed = |sent: bool| {
            move |err: StoreError| StoreError::CleanNotPushed {
                drive: id,
                remote: remote.to_owned(),
                sent,
                reason: match err {
                    StoreError::Rejected { reason, .. } => reason,
                    other => other.to_string(),
                },
            }
        };
        let drive_ref = layout::ref_of(id);
        self.run_git(
            "push",
            &[
                "--atomic",
                "--porcelain",
                "--end-of-options",
                remote,
                &format!("{drive_ref}:{drive_ref}"),
            ],
        )
        .map_err(not_pushed(false))?;
        // The caller holds the store lock, and the event is recorded here. This drive's
        // content goes alone, including what another clone pushed after the fetch: the
        // authority's refusal about another drive is not this clean's failure (NB-0113).
        self.delete_content_locked(remote, vec![id])
            .map_err(not_pushed(true))?;
        // The content of the other cleaned drives, in a push of its own. The next push or
        // sync deletes what stays, so a refusal is not reported here.
        // Both pushes succeeded, so a drive that cannot be listed here is no failure of
        // this clean: the next push or sync deletes what stays (NB-0153).
        let Ok(cleaned) = self.cleaned_drives() else {
            return Ok(());
        };
        let others: Vec<DriveId> = cleaned
            .into_iter()
            .filter(|cleaned| *cleaned != id)
            .collect();
        match self.delete_content_locked(remote, others) {
            Ok(()) | Err(_) => Ok(()),
        }
    }

    /// Whether `head` is a commit, rather than a blob, a tree or a tag.
    fn is_commit(&self, head: Head) -> Result<bool, StoreError> {
        Ok(self
            .repo
            .find_object(head.0)
            .map_err(StoreError::git("cannot read an object"))?
            .kind
            == gix::object::Kind::Commit)
    }

    /// Checks what a fetch moved, after storing it: each ref against its own history,
    /// then the board of every mission one of them belongs to, and each content ref
    /// against its drive's rules.
    fn report(&self, fetched: &mut Fetched) -> Result<(), StoreError> {
        let mut missions = BTreeSet::new();
        for reference in &fetched.forwarded {
            let Some(named) = layout::named(reference) else {
                continue;
            };
            if let Named::Content(id) = named {
                let problem = match self.head_of(reference) {
                    Ok(Some(head)) => self.content_problem(id, head),
                    Ok(None) => Ok(None),
                    Err(err) => Err(err),
                };
                if let Some(reason) = content(problem)? {
                    fetched.contents.push(Flagged {
                        reference: reference.clone(),
                        reason,
                    });
                }
                continue;
            }
            if let Some(reason) = content(self.tampering(named))? {
                fetched.tampered.push(Flagged {
                    reference: reference.clone(),
                    reason,
                });
            }
            if let Named::Entity(id) = named
                && let Ok(Some(mission)) = self.mission_of(id)
            {
                missions.insert(mission);
            }
        }
        for mission in missions {
            if let Some(reason) = content(self.read_board(mission).map(|_| None))? {
                fetched.boards.push(Flagged {
                    reference: layout::ref_of(mission),
                    reason,
                });
            }
        }
        Ok(())
    }

    /// Why a ref does not hold what its history makes, if it does not.
    fn tampering(&self, named: Named) -> Result<Option<String>, StoreError> {
        match named {
            Named::Entity(EntityId::Mission(id)) => self.mismatch::<MissionSnapshot>(id),
            Named::Entity(EntityId::Milestone(id)) => self.mismatch::<MilestoneSnapshot>(id),
            Named::Entity(EntityId::Fix(id)) => self.mismatch::<FixSnapshot>(id),
            Named::Entity(EntityId::Decision(id)) => self.mismatch::<Decision>(id),
            Named::Entity(EntityId::Drive(id)) => self.mismatch::<Drive>(id),
            Named::Entity(EntityId::Session(id)) => self.mismatch::<Session>(id),
            Named::Entity(EntityId::Question(id)) => self.mismatch::<Question>(id),
            Named::Entity(EntityId::Debt(id)) => self.mismatch::<Debt>(id),
            Named::Entity(EntityId::Defect(id)) => self.mismatch::<Defect>(id),
            Named::Entity(EntityId::Risk(id)) => self.mismatch::<Risk>(id),
            Named::Entity(EntityId::Note(id)) => self.mismatch::<Note>(id),
            Named::Entity(EntityId::Trap(id)) => self.mismatch::<Trap>(id),
            Named::Entity(EntityId::Alert(id)) => self.mismatch::<Alert>(id),
            Named::Entity(EntityId::Initiative(id)) => self.mismatch::<Initiative>(id),
            Named::Entity(EntityId::Delivery(id)) => self.mismatch::<Delivery>(id),
            Named::Entity(EntityId::StrategicInitiative(id)) => {
                self.mismatch::<StrategicInitiative>(id)
            }
            Named::Entity(EntityId::Ticket(id)) => self.mismatch::<minifactory_model::Ticket>(id),
            Named::Counter(EntityKind::Ticket) => {
                self.counter_moved_back::<minifactory_model::TicketId>()
            }
            Named::Counter(EntityKind::Mission) => self.counter_moved_back::<MissionId>(),
            Named::Counter(EntityKind::Milestone) => self.counter_moved_back::<MilestoneId>(),
            Named::Counter(EntityKind::Fix) => self.counter_moved_back::<FixId>(),
            Named::Counter(EntityKind::Decision) => self.counter_moved_back::<DecisionId>(),
            Named::Counter(EntityKind::Drive) => self.counter_moved_back::<DriveId>(),
            Named::Counter(EntityKind::Session) => self.counter_moved_back::<SessionId>(),
            Named::Counter(EntityKind::Question) => self.counter_moved_back::<QuestionId>(),
            Named::Counter(EntityKind::Debt) => self.counter_moved_back::<DebtId>(),
            Named::Counter(EntityKind::Defect) => self.counter_moved_back::<DefectId>(),
            Named::Counter(EntityKind::Risk) => self.counter_moved_back::<RiskId>(),
            Named::Counter(EntityKind::Note) => self.counter_moved_back::<NoteId>(),
            Named::Counter(EntityKind::Trap) => self.counter_moved_back::<TrapId>(),
            Named::Counter(EntityKind::Alert) => self.counter_moved_back::<AlertId>(),
            Named::Counter(EntityKind::Initiative) => self.counter_moved_back::<InitiativeId>(),
            Named::Counter(EntityKind::Delivery) => self.counter_moved_back::<DeliveryId>(),
            Named::Counter(EntityKind::StrategicInitiative) => {
                self.counter_moved_back::<StrategicInitiativeId>()
            }
            Named::Content(_) => Ok(None),
        }
    }

    fn mismatch<S: Stored + PartialEq>(&self, id: S::Id) -> Result<Option<String>, StoreError> {
        Ok(self.verify::<S>(id)?.map(|mismatch| {
            format!(
                "state.json of {} is not what its history replays to",
                mismatch.head
            )
        }))
    }

    fn counter_moved_back<I: NumberedId>(&self) -> Result<Option<String>, StoreError> {
        let reference = layout::counter_ref(I::KIND);
        match self.head_of(&reference)? {
            Some(head) => self.counter_last::<I>(&reference, head).map(|_| None),
            None => Ok(None),
        }
    }

    /// The mission whose board an entity belongs to, if any.
    fn mission_of(&self, id: EntityId) -> Result<Option<MissionId>, StoreError> {
        Ok(match id {
            EntityId::Mission(id) => Some(id),
            EntityId::Milestone(id) => self
                .read::<MilestoneSnapshot>(id)?
                .map(|entry| entry.snapshot.milestone.mission),
            EntityId::Fix(id) => self
                .read::<FixSnapshot>(id)?
                .map(|entry| entry.snapshot.item.mission),
            // A session or a question names its mission but is no part of its board.
            EntityId::Decision(_)
            | EntityId::Drive(_)
            | EntityId::Session(_)
            | EntityId::Question(_)
            | EntityId::Debt(_)
            | EntityId::Defect(_)
            | EntityId::Risk(_)
            | EntityId::Note(_)
            | EntityId::Trap(_)
            | EntityId::Alert(_)
            | EntityId::Initiative(_)
            | EntityId::Delivery(_)
            | EntityId::StrategicInitiative(_)
            | EntityId::Ticket(_) => None,
        })
    }

    /// Pushes the ref of `id` alone, as it is now, without `+`: a ref that does not move
    /// forward on `remote` is refused. It sends no other ref, deletes nothing on the
    /// remote and runs no `ls-remote`, so a ref diverged elsewhere does not stop it. The
    /// ref's value is read under the store lock (DEC-0034), released before git runs.
    /// A ref absent here is [`StoreError::Missing`]; one that cannot be read is an error
    /// naming it, and nothing is sent: git would turn a broken loose ref into a deletion
    /// on the remote.
    pub fn push_one<I: NumberedId>(&self, remote: &str, id: I) -> Result<(), StoreError> {
        let reference = layout::ref_of(id);
        let head = {
            let _held = self.lock()?;
            self.head_of(&reference)
                .map_err(|err| match err {
                    // The message of a ref gix cannot parse may not name it.
                    StoreError::Git { .. } => StoreError::corrupt(&reference, err.to_string()),
                    other => other,
                })?
                .ok_or_else(|| StoreError::Missing {
                    reference: reference.clone(),
                })?
        };
        self.run_git(
            "push",
            &[
                "--atomic",
                "--porcelain",
                "--end-of-options",
                remote,
                &format!("{head}:{reference}"),
            ],
        )?;
        self.record_sent(remote, &[(reference, head.0)]);
        Ok(())
    }

    /// Pushes the ref of session `id` and, when it has one here, its log ref (DEC-0039),
    /// in one atomic push, under the rules of [`Self::push_one`]: no other ref is sent,
    /// so a ref diverged elsewhere stops neither.
    pub fn push_session(&self, remote: &str, id: SessionId) -> Result<(), StoreError> {
        let reference = layout::ref_of(id);
        let log = layout::log_ref(id);
        let (head, log_head) = {
            let _held = self.lock()?;
            let head = self
                .head_of(&reference)
                .map_err(|err| match err {
                    StoreError::Git { .. } => StoreError::corrupt(&reference, err.to_string()),
                    other => other,
                })?
                .ok_or_else(|| StoreError::Missing {
                    reference: reference.clone(),
                })?;
            let log_head = self.head_of(&log).map_err(|err| match err {
                StoreError::Git { .. } => StoreError::corrupt(&log, err.to_string()),
                other => other,
            })?;
            (head, log_head)
        };
        let mut sent = vec![(reference, head.0)];
        sent.extend(log_head.map(|head| (log, head.0)));
        let refspecs: Vec<String> = sent
            .iter()
            .map(|(name, id)| format!("{id}:{name}"))
            .collect();
        let mut args = vec!["--atomic", "--porcelain", "--end-of-options", remote];
        args.extend(refspecs.iter().map(String::as_str));
        self.run_git("push", &args)?;
        self.record_sent(remote, &sent);
        Ok(())
    }

    /// Pushes the ref of drive `id` and the drive counter ref, in one atomic push, under
    /// the rules of [`Self::push_one`]: nothing else is sent, so a ref diverged elsewhere
    /// stops nothing, and a counter another clone moved makes the push fail whole, the
    /// authority's refs unchanged. The drive's content ref is not sent: a drive created
    /// here has none.
    pub fn push_drive(&self, remote: &str, id: DriveId) -> Result<(), StoreError> {
        let reference = layout::ref_of(id);
        let counter = layout::counter_ref(EntityKind::Drive);
        let sent = {
            let _held = self.lock()?;
            let mut sent = Vec::new();
            for name in [&reference, &counter] {
                let head = self
                    .head_of(name)
                    .map_err(|err| match err {
                        StoreError::Git { .. } => StoreError::corrupt(name, err.to_string()),
                        other => other,
                    })?
                    .ok_or_else(|| StoreError::Missing {
                        reference: name.clone(),
                    })?;
                sent.push((name.clone(), head.0));
            }
            sent
        };
        let refspecs: Vec<String> = sent
            .iter()
            .map(|(name, id)| format!("{id}:{name}"))
            .collect();
        let mut args = vec!["--atomic", "--porcelain", "--end-of-options", remote];
        args.extend(refspecs.iter().map(String::as_str));
        self.run_git("push", &args)?;
        self.record_sent(remote, &sent);
        Ok(())
    }

    /// Pushes every local Minifactory ref to `remote` in one atomic push: the remote
    /// moves all of them or none, and refuses any that does not move forward, so a push
    /// over a stale head fails as a whole. Each ref is moved by compare-and-swap on the
    /// remote, against the value it advertised when the push began. It holds the
    /// store-wide lock only while it reads each ref's value, so it never reads a group
    /// that is being written, and sends those values: a writer never waits for the
    /// authority, and a ref moved meanwhile is sent by the next push. Whatever
    /// the push did, it then deletes on the authority the content of every drive cleaned
    /// here, however it got there: a push in flight when a clean ran, a push abandoned
    /// by an earlier process, another clone, or a deletion that failed before
    /// (DEC-0014). When both fail, the push's error is returned with the deletion's
    /// reason added.
    pub fn push(&self, remote: &str) -> Result<(), StoreError> {
        let (sent, nothing_to_do) = {
            let _held = self.lock()?;
            let sent = self.snapshot_refs()?;
            // With no cleaned drive either, nothing below runs git.
            let nothing_to_do = sent.is_empty() && self.cleaned_drives()?.is_empty();
            (sent, nothing_to_do)
        };
        // Since git 2.49 a push with nothing to send fails; there is nothing to send. A
        // remote git cannot reach is still said, so that a push to a mistyped name does
        // not look done (NB-0040): one listing, when no other command reaches it.
        let pushed = if nothing_to_do {
            self.run_git("ls-remote", &["--refs", "--end-of-options", remote])
        } else if sent.is_empty() {
            Ok(())
        } else {
            let refspecs: Vec<String> = sent
                .iter()
                .map(|(name, id)| format!("{id}:{name}"))
                .collect();
            let mut args = vec!["--atomic", "--porcelain", "--end-of-options", remote];
            args.extend(refspecs.iter().map(String::as_str));
            let pushed = self.run_git("push", &args);
            if pushed.is_ok() {
                self.record_sent(remote, &sent);
            }
            pushed
        };
        // Whatever git said: a push that failed may still have landed, and content that
        // landed by another path, or whose deletion failed earlier, goes too.
        let deleted = self.delete_cleaned(remote);
        match (pushed, deleted) {
            (Err(pushed), Err(deleted)) => Err(both_failed(pushed, &deleted)),
            (Err(pushed), Ok(())) => Err(pushed),
            (Ok(()), deleted) => deleted,
        }
    }

    /// [`Self::delete_cleaned_locked`] under the store lock, so a clean in progress ends
    /// first, and its own deletion is seen rather than repeated.
    fn delete_cleaned(&self, remote: &str) -> Result<(), StoreError> {
        let _held = self.lock()?;
        self.delete_cleaned_locked(remote)
    }

    /// Deletes on `remote` the content ref of every drive cleaned here that the remote
    /// holds. The caller holds the store lock.
    fn delete_cleaned_locked(&self, remote: &str) -> Result<(), StoreError> {
        let cleaned = self.cleaned_drives()?;
        self.delete_content_locked(remote, cleaned)
    }

    /// Deletes on `remote` the content ref of each of `drives` that the remote holds, in
    /// one atomic push after one `ls-remote`; nothing runs for no drive. The caller holds
    /// the store lock.
    fn delete_content_locked(&self, remote: &str, drives: Vec<DriveId>) -> Result<(), StoreError> {
        let cleaned: Vec<String> = drives.into_iter().map(layout::content_ref).collect();
        if cleaned.is_empty() {
            return Ok(());
        }
        let mut args = vec!["--refs", "--end-of-options", remote];
        args.extend(cleaned.iter().map(String::as_str));
        let listed = self.git_output("ls-remote", &args)?;
        // A pattern of ls-remote matches the end of a name, so each line is checked
        // against the exact names asked.
        let held: Vec<String> = listed
            .lines()
            .filter_map(|line| line.split_once('\t').map(|(_, name)| name))
            .filter(|name| cleaned.iter().any(|reference| reference == name))
            .map(str::to_owned)
            .collect();
        if held.is_empty() {
            return Ok(());
        }
        let deletions: Vec<String> = held.iter().map(|name| format!(":{name}")).collect();
        let mut args = vec!["--atomic", "--porcelain", "--end-of-options", remote];
        args.extend(deletions.iter().map(String::as_str));
        self.run_git("push", &args)?;
        self.record_deleted(remote, &held);
        Ok(())
    }

    /// Each local Minifactory ref as it is now with its object, leaving out the content
    /// of every cleaned drive (DEC-0014): what a push sends.
    fn snapshot_refs(&self) -> Result<Vec<(String, gix::ObjectId)>, StoreError> {
        let cleaned: BTreeSet<String> = self
            .cleaned_drives()?
            .into_iter()
            .map(layout::content_ref)
            .collect();
        self.readable_refs(&cleaned)
    }

    /// Every ref under `refs/minifactory/` here with the object it leads to, or the
    /// error of the first that cannot be read; the error names it. A symbolic ref is
    /// followed, as git's own push of a pattern sends it as the object it leads to; an
    /// annotated tag is not peeled. The refs named in `skip`, the content of the cleaned
    /// drives, are neither read nor listed: they are never sent (DEC-0014), so one that
    /// cannot be read blocks nothing (DEC-0053).
    fn readable_refs(
        &self,
        skip: &BTreeSet<String>,
    ) -> Result<Vec<(String, gix::ObjectId)>, StoreError> {
        let platform = self
            .repo
            .references()
            .map_err(StoreError::git("cannot list refs"))?;
        let refs = platform
            .prefixed(layout::ROOT)
            .map_err(StoreError::git("cannot list refs"))?;
        let mut readable = Vec::new();
        for found in refs {
            let mut found = match found {
                Ok(found) => found,
                // A ref that cannot be parsed is reported with its path, which is how a
                // skipped one is recognised.
                Err(err) if skip.iter().any(|name| err.to_string().contains(name)) => continue,
                Err(err) => return Err(StoreError::git("cannot read a ref")(err)),
            };
            let name = found.name().as_bstr().to_string();
            if skip.contains(&name) {
                continue;
            }
            let id = found
                .follow_to_object()
                .map_err(StoreError::git("cannot read a ref"))?;
            readable.push((name, id.detach()));
        }
        Ok(readable)
    }

    /// With `after_fetch`, the fetch just run says which content refs the authority
    /// holds, so the push also deletes there those of every cleaned drive.
    fn push_locked(&self, remote: &str, after_fetch: bool) -> Result<(), StoreError> {
        // Since git 2.49 a push whose refspec matches no local ref fails ("No refs in
        // common", then the connection hangs up), so a push that races ahead of the
        // first write would fail with nothing to send. It sends nothing instead.
        if !self.has_local_refs()? {
            return Ok(());
        }
        // The pattern below is sent as git reads it, and git turns a loose ref whose
        // file is no object id into a deletion on the authority: nothing is sent while
        // a ref cannot be read.
        let cleaned: BTreeSet<String> = self
            .cleaned_drives()?
            .into_iter()
            .map(layout::content_ref)
            .collect();
        let local = self.readable_refs(&cleaned)?;
        // No `+`: a ref that does not move forward is refused.
        let mut refspecs = vec![format!("{root}*:{root}*", root = layout::ROOT)];
        // The content of a cleaned drive is never sent (DEC-0014). A deletion rides in
        // the same atomic push as the drive refs, so the authority never holds the
        // content gone without the event that says why.
        for id in self.cleaned_drives()? {
            let content = layout::content_ref(id);
            // A content ref that cannot be read is left out like one that can: it is not
            // read, so it blocks nothing.
            if !matches!(self.head_of(&content), Ok(None)) {
                refspecs.push(format!("^{content}"));
            } else if after_fetch && self.head_of(&tracking_ref(remote, &content))?.is_some() {
                refspecs.push(format!(":{content}"));
            }
        }
        let mut args = vec!["--atomic", "--porcelain", "--end-of-options", remote];
        args.extend(refspecs.iter().map(String::as_str));
        let reported = self.git_output("push", &args)?;
        // The store lock is held, so each ref still holds what `local` read. The pattern
        // does not name the refs it sent: git's porcelain lines do.
        let landed = landed(&reported);
        let sent: Vec<(String, gix::ObjectId)> = local
            .into_iter()
            .filter(|(name, _)| landed.sent.contains(name))
            .collect();
        self.record_sent(remote, &sent);
        self.record_deleted(remote, &landed.deleted);
        Ok(())
    }

    /// Whether any ref exists under `refs/minifactory/` here. An entry that cannot be
    /// read still counts: [`Self::readable_refs`] then reports it by name.
    fn has_local_refs(&self) -> Result<bool, StoreError> {
        let platform = self
            .repo
            .references()
            .map_err(StoreError::git("cannot list refs"))?;
        let mut refs = platform
            .prefixed(layout::ROOT)
            .map_err(StoreError::git("cannot list refs"))?;
        Ok(refs.next().is_some())
    }

    /// Fetches from the authority, then pushes to it. When a ref diverged, the push is
    /// refused as a whole and nothing moves on the authority. The store-wide lock is held
    /// from the fetch to the end of the push.
    pub fn sync(&self, remote: &str) -> Result<Fetched, StoreError> {
        let synced = self.exchange(remote)?;
        match synced.pushed {
            Pushed::Sent => Ok(synced.fetched),
            Pushed::Refused { reason } => Err(StoreError::Rejected {
                command: "push",
                reason,
            }),
        }
    }

    /// A sync that keeps what the fetch found when the authority refuses the push, so a
    /// caller can name the refs that diverged. Only a refused push is reported this way;
    /// any other failure is an error, as for `sync`.
    pub fn exchange(&self, remote: &str) -> Result<Synced, StoreError> {
        let _held = self.lock()?;
        let fetched = self.fetch_locked(remote)?;
        let pushed = match self.push_locked(remote, true) {
            Ok(()) => Pushed::Sent,
            Err(StoreError::Rejected { reason, .. }) => Pushed::Refused { reason },
            Err(err) => return Err(err),
        };
        Ok(Synced { fetched, pushed })
    }
}

impl Store {
    /// Pushes the local branch `branch` to the remote's branch of the same name, never
    /// forced: a branch that does not move forward on the remote is refused and left.
    pub fn push_branch(&self, remote: &str, branch: &str) -> Result<(), StoreError> {
        let refspec = format!("refs/heads/{branch}:refs/heads/{branch}");
        self.run_git(
            "push",
            &["--porcelain", "--end-of-options", remote, &refspec],
        )
    }

    /// The branch the remote's HEAD names, `None` when it names nothing: a HEAD that
    /// names a branch the remote does not have yet is not listed by git.
    pub fn remote_default_branch(&self, remote: &str) -> Result<Option<String>, StoreError> {
        let listed = self.git_output(
            "ls-remote",
            &["--symref", "--end-of-options", remote, "HEAD"],
        )?;
        Ok(listed.lines().find_map(|line| {
            let (target, name) = line.split_once('\t')?;
            let branch = target.strip_prefix("ref: refs/heads/")?;
            (name == "HEAD").then(|| branch.to_owned())
        }))
    }
}
