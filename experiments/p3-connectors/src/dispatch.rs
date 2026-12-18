//! Disposable source projections and Inbox. No host clock or delivery transport.
use crate::{
    Failure, identifier,
    source::{Grants, Source, Ticket},
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Update {
    Task { title: String, due_day: u32 },
    Build { commit: String, passed: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Notice<'a> {
    ticket: Ticket<'a>,
    pub external_id: &'a str,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Waiting,
    Recorded,
    Superseded,
}

#[derive(Default)]
pub struct Inbox<'a> {
    latest: BTreeMap<(Ticket<'a>, &'a str), Notice<'a>>,
    events: BTreeMap<Notice<'a>, (Update, Delivery)>,
}

impl<'a> Inbox<'a> {
    pub fn observe(
        &mut self,
        grants: &Grants<'a>,
        ticket: Ticket<'a>,
        id: &'a str,
        revision: u64,
        update: Update,
    ) -> Result<Notice<'a>, Failure> {
        let binding = grants.check(ticket)?;
        let valid = match (&update, binding.source) {
            (Update::Task { title, .. }, Source::TaskCollection) => {
                !title.trim().is_empty()
                    && title.len() <= 256
                    && !title.chars().any(char::is_control)
            }
            (Update::Build { commit, .. }, Source::Repository) => identifier(commit),
            _ => false,
        };
        if !valid || !identifier(id) {
            return Err(Failure::Invalid);
        }
        let event = Notice {
            ticket,
            external_id: id,
            revision,
        };
        if let Some((known, _)) = self.events.get(&event) {
            return if known == &update {
                Ok(event)
            } else {
                Err(Failure::Conflict)
            };
        }
        if let Some(previous) = self.latest.get(&(ticket, id)) {
            if previous.revision >= revision {
                return Err(Failure::Conflict);
            }
            if let Some((_, state @ Delivery::Waiting)) = self.events.get_mut(previous) {
                *state = Delivery::Superseded;
            }
        }
        self.latest.insert((ticket, id), event);
        self.events.insert(event, (update, Delivery::Waiting));
        Ok(event)
    }

    pub fn search(
        &self,
        grants: &Grants<'a>,
        ticket: Ticket<'a>,
        query: &str,
    ) -> Result<Vec<(Notice<'a>, &Update)>, Failure> {
        grants.check(ticket)?;
        if query.len() > 256 {
            return Err(Failure::Limit);
        }
        let query = query.to_lowercase();
        let mut hits = Vec::new();
        for event in self.latest.values().filter(|e| e.ticket == ticket) {
            let (update, _) = &self.events[event];
            let text = match update {
                Update::Task { title, .. } => title,
                Update::Build { commit, .. } => commit,
            };
            if text.to_lowercase().contains(&query) {
                hits.push((*event, update))
            }
        }
        Ok(hits)
    }

    // The caller supplies simulated quiet hours and a trusted exception for one revision.
    // Only opaque receipt references leave the Inbox. No task contents go to a channel.
    pub fn collect(
        &mut self,
        grants: &Grants<'a>,
        ticket: Ticket<'a>,
        quiet: bool,
        approved: Option<Notice<'a>>,
    ) -> Result<Vec<Notice<'a>>, Failure> {
        grants.check(ticket)?;
        let mut batch = Vec::new();
        for (event, (_, state)) in &mut self.events {
            if event.ticket != ticket || *state != Delivery::Waiting {
                continue;
            }
            if quiet && approved != Some(*event) {
                continue;
            }
            grants.check(ticket)?;
            *state = Delivery::Recorded;
            batch.push(*event);
        }
        Ok(batch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::Binding;
    const NOTION: Binding = Binding {
        principal: "reader",
        galaxy: "personal",
        source: Source::TaskCollection,
        connection: "notion-fixture",
        resource: "study",
    };
    const GIT: Binding = Binding {
        principal: "reader",
        galaxy: "studio",
        source: Source::Repository,
        connection: "git-fixture",
        resource: "project-a",
    };
    fn task(day: u32) -> Update {
        Update::Task {
            title: "Review draft".into(),
            due_day: day,
        }
    }
    fn build() -> Update {
        Update::Build {
            commit: "fixture-commit".into(),
            passed: false,
        }
    }

    #[test]
    fn notion_reschedule_retains_one_authoritative_briefing_item() {
        let mut grants = Grants::default();
        grants.grant(NOTION).unwrap();
        let t = grants.plan(NOTION).unwrap();
        let mut inbox = Inbox::default();
        let old = inbox.observe(&grants, t, "task-1", 2, task(4)).unwrap();
        let new = inbox.observe(&grants, t, "task-1", 3, task(7)).unwrap();
        assert_eq!(inbox.observe(&grants, t, "task-1", 3, task(7)), Ok(new));
        assert_eq!(
            inbox.observe(&grants, t, "task-1", 3, task(8)),
            Err(Failure::Conflict)
        );
        assert_eq!(
            inbox.observe(&grants, t, "task-1", 1, task(2)),
            Err(Failure::Conflict)
        );
        assert_eq!(inbox.observe(&grants, t, "task-1", 2, task(4)), Ok(old));
        assert_eq!(
            inbox.search(&grants, t, "REVIEW").unwrap(),
            vec![(new, &task(7))]
        );
        assert!(
            inbox
                .collect(&grants, t, true, Some(old))
                .unwrap()
                .is_empty()
        );
        assert_eq!(inbox.collect(&grants, t, false, None).unwrap(), vec![new]);
        let other = Binding {
            galaxy: "studio",
            ..NOTION
        };
        grants.grant(other).unwrap();
        assert!(
            inbox
                .search(&grants, grants.plan(other).unwrap(), "")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn git_exact_repository_only_and_no_dispatch_after_revocation() {
        let mut grants = Grants::default();
        grants.grant(GIT).unwrap();
        let repo = grants.plan(GIT).unwrap();
        let mut calls = vec![];
        for resource in ["project-a", "project-a-fork", "project-b"] {
            let result = grants.plan(Binding { resource, ..GIT }).and_then(|t| {
                grants.read(t, |source| {
                    calls.push(source.resource);
                    Ok(build())
                })
            });
            if resource == "project-a" {
                assert_eq!(result, Ok(build()))
            } else {
                assert_eq!(result, Err(Failure::Denied))
            }
        }
        assert_eq!(calls, ["project-a"]);
        let mut inbox = Inbox::default();
        assert_eq!(
            inbox.observe(&grants, repo, "run", 1, task(3)),
            Err(Failure::Invalid)
        );
        inbox.observe(&grants, repo, "run", 1, build()).unwrap();
        grants.revoke(GIT);
        assert_eq!(grants.read(repo, |_| Ok(build())), Err(Failure::Denied));
        assert_eq!(
            inbox.collect(&grants, repo, false, None),
            Err(Failure::Denied)
        );
        assert_eq!(inbox.search(&grants, repo, ""), Err(Failure::Denied));
        grants.grant(GIT).unwrap();
        assert!(
            inbox
                .search(&grants, grants.plan(GIT).unwrap(), "")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn quiet_hours_hold_normal_batch_and_record_exact_exception_once() {
        let mut grants = Grants::default();
        grants.grant(NOTION).unwrap();
        grants.grant(GIT).unwrap();
        let t = grants.plan(NOTION).unwrap();
        let r = grants.plan(GIT).unwrap();
        let mut inbox = Inbox::default();
        let a = inbox.observe(&grants, t, "a", 1, task(1)).unwrap();
        let b = inbox.observe(&grants, t, "b", 1, task(2)).unwrap();
        let critical = inbox.observe(&grants, r, "a", 1, build()).unwrap();
        assert!(
            inbox
                .collect(&grants, t, true, Some(critical))
                .unwrap()
                .is_empty()
        );
        assert!(inbox.collect(&grants, r, true, None).unwrap().is_empty());
        assert_eq!(
            inbox.collect(&grants, r, true, Some(critical)).unwrap(),
            vec![critical]
        );
        inbox.observe(&grants, r, "a", 1, build()).unwrap();
        assert!(
            inbox
                .collect(&grants, r, true, Some(critical))
                .unwrap()
                .is_empty()
        );
        assert_eq!(inbox.collect(&grants, t, false, None).unwrap(), vec![a, b]);
        assert!(inbox.collect(&grants, t, false, None).unwrap().is_empty());
        assert_eq!(
            inbox.search(&grants, r, "commit").unwrap(),
            vec![(critical, &build())]
        );
    }
}
