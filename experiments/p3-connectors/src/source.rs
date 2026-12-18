//! Offline connector boundary. Only the host issues bindings and grant generations.
use crate::{Failure, identifier};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

// Tickets never leave this process. Separate grant stores cannot reuse a generation.
static NEXT: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    TaskCollection,
    Repository,
    Workflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Binding<'a> {
    pub principal: &'a str,
    pub galaxy: &'a str,
    pub source: Source,
    pub connection: &'a str,
    pub resource: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ticket<'a> {
    binding: Binding<'a>,
    generation: u64,
}

#[derive(Default)]
pub struct Grants<'a> {
    active: BTreeMap<Binding<'a>, u64>,
}
impl<'a> Grants<'a> {
    pub fn grant(&mut self, binding: Binding<'a>) -> Result<(), Failure> {
        if ![
            binding.principal,
            binding.galaxy,
            binding.connection,
            binding.resource,
        ]
        .into_iter()
        .all(identifier)
        {
            return Err(Failure::Invalid);
        }
        let issued = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| Failure::Limit)?;
        self.active.insert(binding, issued);
        Ok(())
    }
    pub fn revoke(&mut self, binding: Binding<'a>) {
        self.active.remove(&binding);
    }
    pub fn plan(&self, binding: Binding<'a>) -> Result<Ticket<'a>, Failure> {
        let generation = *self.active.get(&binding).ok_or(Failure::Denied)?;
        Ok(Ticket {
            binding,
            generation,
        })
    }
    pub fn check(&self, ticket: Ticket<'a>) -> Result<Binding<'a>, Failure> {
        if self.plan(ticket.binding)? != ticket {
            return Err(Failure::Denied);
        }
        Ok(ticket.binding)
    }
    pub fn read<T>(
        &self,
        ticket: Ticket<'a>,
        fetch: impl FnOnce(Binding<'a>) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let binding = self.check(ticket)?;
        fetch(binding)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TASKS: Binding = Binding {
        principal: "fixture",
        galaxy: "personal",
        source: Source::TaskCollection,
        connection: "sandbox",
        resource: "tasks",
    };
    #[test]
    fn replacement_grant_never_revives_a_queued_read() {
        let mut grants = Grants::default();
        assert_eq!(grants.plan(TASKS), Err(Failure::Denied));
        grants.grant(TASKS).unwrap();
        let pending = grants.plan(TASKS).unwrap();
        assert_eq!(grants.read(pending, |b| Ok(b.resource)), Ok("tasks"));
        grants.revoke(TASKS);
        assert_eq!(
            grants.read::<()>(pending, |_| panic!("dispatched revoked request")),
            Err(Failure::Denied)
        );
        grants.grant(TASKS).unwrap();
        assert_eq!(grants.check(pending), Err(Failure::Denied));
        let mut other = Grants::default();
        other.grant(TASKS).unwrap();
        assert_eq!(
            other.check(grants.plan(TASKS).unwrap()),
            Err(Failure::Denied)
        );
    }

    #[test]
    fn a_collection_grant_cannot_cross_a_binding_boundary() {
        let mut grants = Grants::default();
        grants.grant(TASKS).unwrap();
        for foreign in [
            Binding {
                principal: "other",
                ..TASKS
            },
            Binding {
                galaxy: "studio",
                ..TASKS
            },
            Binding {
                source: Source::Repository,
                ..TASKS
            },
            Binding {
                connection: "other",
                ..TASKS
            },
            Binding {
                resource: "tasks-copy",
                ..TASKS
            },
        ] {
            assert_eq!(grants.plan(foreign), Err(Failure::Denied));
        }
        assert_eq!(
            grants.grant(Binding {
                resource: "../tasks",
                ..TASKS
            }),
            Err(Failure::Invalid)
        );
    }
}
